// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! التحقق من صحة أسماء المواضيع الهرمية ومطابقة الأنماط (`*` و`#`) (`0 unsafe`).

use tamra_proto::dsd::MAX_DSD_TOPIC;

/// تجزئة `FNV-1a` 64-بت لأسماء المواضيع والواجهات.
pub const fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
}

fn is_valid_topic_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b == b'*' || b == b'#'
}

/// هل الصيغة صالحة كنمط اشتراك (`allow_wildcards = true`) أو كموضوع نشر ملموس (`false`)؟
pub fn is_valid_topic(topic: &[u8], allow_wildcards: bool) -> bool {
    if topic.is_empty() || topic.len() > MAX_DSD_TOPIC {
        return false;
    }
    let mut seg_start = 0usize;
    let mut i = 0usize;
    while i <= topic.len() {
        let is_end = i == topic.len();
        let is_dot = !is_end && topic[i] == b'.';
        if is_end || is_dot {
            let seg = &topic[seg_start..i];
            if seg.is_empty() {
                return false;
            }
            let has_star = seg.contains(&b'*');
            let has_hash = seg.contains(&b'#');
            if (has_star || has_hash) && !allow_wildcards {
                return false;
            }
            if has_star && seg != b"*" {
                return false;
            }
            if has_hash && (seg != b"#" || !is_end) {
                // الرمز `#` يجب أن يشغل مقطعاً كاملاً وأن يكون في آخر النمط فقط.
                return false;
            }
            seg_start = i + 1;
        } else if !is_valid_topic_char(topic[i]) {
            return false;
        }
        i += 1;
    }
    true
}

/// استخراج البادئة الأولى قبل أول نقطة (مثل `"power"` من `"power.state"`).
pub fn topic_prefix(topic: &[u8]) -> &[u8] {
    match topic.iter().position(|&b| b == b'.') {
        Some(pos) => &topic[..pos],
        None => topic,
    }
}

/// مطابقة نمط اشتراك (قد يحوي `*` لمقطع واحد أو `#` لبقية المقاطع) مع موضوع ملموس.
pub fn topic_matches(pattern: &[u8], topic: &[u8]) -> bool {
    if !is_valid_topic(pattern, true) || !is_valid_topic(topic, false) {
        return false;
    }

    let mut pat_iter = pattern.split(|&b| b == b'.');
    let mut top_iter = topic.split(|&b| b == b'.');

    loop {
        match pat_iter.next() {
            Some(b"#") => return true,
            Some(b"*") => {
                if top_iter.next().is_none() {
                    return false;
                }
            }
            Some(p_seg) => match top_iter.next() {
                Some(t_seg) if t_seg == p_seg => {}
                _ => return false,
            },
            None => return top_iter.next().is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_and_match_wildcards() {
        assert!(is_valid_topic(b"power.state", false));
        assert!(!is_valid_topic(b"power.*", false));
        assert!(!is_valid_topic(b"", true));
        assert!(!is_valid_topic(b".power", true));
        assert!(!is_valid_topic(b"power..state", true));
        assert!(!is_valid_topic(b"power.#.sub", true));
        assert!(is_valid_topic(b"power.#", true));

        assert!(topic_matches(b"power.*", b"power.state"));
        assert!(!topic_matches(b"power.*", b"power.state.deep"));
        assert!(topic_matches(b"power.#", b"power.state.deep"));
        assert!(topic_matches(b"svc.*.ready", b"svc.vfs.ready"));
        assert!(!topic_matches(b"svc.*.ready", b"svc.vfs.down"));
        assert!(topic_matches(b"#", b"anything.at.all"));
    }
}
