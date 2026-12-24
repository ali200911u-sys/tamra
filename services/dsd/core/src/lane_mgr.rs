// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! آلة حالة إدارة أنفاق الذاكرة المشتركة المباشرة (`DirectLane` State Machine) (`0 unsafe`).

use alloc::vec::Vec;
use qet4_abi::errno;

pub const MAX_ACTIVE_LANES: usize = 32;
pub const MAX_LANES_PER_SESSION: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneState {
    /// عرضُ النفق معلّق بانتظار سحب الخادم المستهدف (`DSD_OP_LANE_POLL`)
    Offered = 0,
    /// سُحب العرض وبانتظار قرار الخادم (`DSD_OP_LANE_ACCEPT`)
    Polled = 1,
    /// تم القبول والنفق جاهز (وإذا كان Async، بانتظار `CLAIM` إن لم يُسلّم بعد)
    Active = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct LaneOpenReq {
    pub client_session: u64,
    pub server_session: u64,
    pub client_badge: u64,
    pub server_badge: u64,
    pub pages_per_dir: u8,
    pub bidir: bool,
    pub async_mode: bool,
    pub open_reply_token: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LaneSpec {
    pub lane_id: u64,
    pub client_session: u64,
    pub server_session: u64,
    pub client_badge: u64,
    pub server_badge: u64,
    pub pages_per_dir: u8,
    pub bidir: bool,
    pub async_mode: bool,
    pub client_claimed: bool,
    pub open_reply_token: u64,
    pub state: LaneState,
}

impl LaneSpec {
    pub fn total_pages(&self) -> usize {
        let dirs = if self.bidir { 2 } else { 1 };
        (self.pages_per_dir as usize) * dirs
    }
}

pub struct LaneMgr {
    next_lane_id: u64,
    lanes: Vec<LaneSpec>,
}

impl LaneMgr {
    pub const fn new() -> Self {
        Self {
            next_lane_id: 1,
            lanes: Vec::new(),
        }
    }

    pub fn active_count(&self) -> usize {
        self.lanes.len()
    }

    pub fn session_lane_count(&self, session_id: u64) -> usize {
        self.lanes
            .iter()
            .filter(|l| l.client_session == session_id || l.server_session == session_id)
            .count()
    }

    pub fn create_offer(&mut self, req: LaneOpenReq) -> Result<LaneSpec, i64> {
        if self.lanes.len() >= MAX_ACTIVE_LANES {
            return Err(errno::ENOSPC);
        }
        if self.session_lane_count(req.client_session) >= MAX_LANES_PER_SESSION {
            return Err(errno::ENOMEM);
        }
        if req.pages_per_dir == 0 || req.pages_per_dir > 4 {
            return Err(errno::EINVAL);
        }
        let id = self.next_lane_id;
        self.next_lane_id = id.wrapping_add(1).max(1);
        let spec = LaneSpec {
            lane_id: id,
            client_session: req.client_session,
            server_session: req.server_session,
            client_badge: req.client_badge,
            server_badge: req.server_badge,
            pages_per_dir: req.pages_per_dir,
            bidir: req.bidir,
            async_mode: req.async_mode,
            client_claimed: false,
            open_reply_token: req.open_reply_token,
            state: LaneState::Offered,
        };
        self.lanes.push(spec);
        Ok(spec)
    }

    pub fn poll_next_offer(&mut self, server_session: u64) -> Option<LaneSpec> {
        let l = self
            .lanes
            .iter_mut()
            .find(|l| l.server_session == server_session && l.state == LaneState::Offered)?;
        l.state = LaneState::Polled;
        Some(*l)
    }

    pub fn accept_offer(
        &mut self,
        server_session: u64,
        lane_id: u64,
        accepted: bool,
    ) -> Result<LaneSpec, i64> {
        let pos = self
            .lanes
            .iter()
            .position(|l| l.lane_id == lane_id)
            .ok_or(errno::ENOENT)?;
        if self.lanes[pos].server_session != server_session {
            return Err(errno::EACCES);
        }
        if self.lanes[pos].state != LaneState::Polled && self.lanes[pos].state != LaneState::Offered
        {
            return Err(errno::EINVAL);
        }
        if !accepted {
            return Ok(self.lanes.swap_remove(pos));
        }
        self.lanes[pos].state = LaneState::Active;
        if !self.lanes[pos].async_mode {
            self.lanes[pos].client_claimed = true;
        }
        Ok(self.lanes[pos])
    }

    pub fn claim_async(&mut self, client_session: u64, lane_id: u64) -> Result<LaneSpec, i64> {
        let l = self
            .lanes
            .iter_mut()
            .find(|l| l.lane_id == lane_id)
            .ok_or(errno::ENOENT)?;
        if l.client_session != client_session {
            return Err(errno::EACCES);
        }
        if l.state != LaneState::Active {
            return Err(errno::EAGAIN);
        }
        if l.client_claimed {
            return Err(errno::EEXIST);
        }
        l.client_claimed = true;
        Ok(*l)
    }

    pub fn close_lane(&mut self, session_id: u64, lane_id: u64) -> Result<LaneSpec, i64> {
        let pos = self
            .lanes
            .iter()
            .position(|l| l.lane_id == lane_id)
            .ok_or(errno::ENOENT)?;
        let l = self.lanes[pos];
        if l.client_session != session_id && l.server_session != session_id {
            return Err(errno::EACCES);
        }
        Ok(self.lanes.swap_remove(pos))
    }

    pub fn cleanup_session(&mut self, session_id: u64) -> Vec<LaneSpec> {
        let mut removed = Vec::new();
        let mut idx = 0usize;
        while idx < self.lanes.len() {
            let l = self.lanes[idx];
            if l.client_session == session_id || l.server_session == session_id {
                removed.push(self.lanes.swap_remove(idx));
            } else {
                idx += 1;
            }
        }
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lane_offer_accept_claim_and_cleanup() {
        let mut mgr = LaneMgr::new();
        let offer = mgr
            .create_offer(LaneOpenReq {
                client_session: 1,
                server_session: 2,
                client_badge: 10,
                server_badge: 20,
                pages_per_dir: 1,
                bidir: true,
                async_mode: true,
                open_reply_token: 99,
            })
            .unwrap();
        assert_eq!(offer.total_pages(), 2);
        assert_eq!(mgr.claim_async(1, offer.lane_id), Err(errno::EAGAIN));

        let polled = mgr.poll_next_offer(2).unwrap();
        assert_eq!(polled.state, LaneState::Polled);
        let acc = mgr.accept_offer(2, offer.lane_id, true).unwrap();
        assert_eq!(acc.state, LaneState::Active);
        assert_eq!(mgr.claim_async(2, offer.lane_id), Err(errno::EACCES));
        assert!(mgr.claim_async(1, offer.lane_id).unwrap().client_claimed);
        assert_eq!(mgr.cleanup_session(2).len(), 1);
        assert_eq!(mgr.active_count(), 0);
    }
}
