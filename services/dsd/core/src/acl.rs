// SPDX-License-Identifier: LicenseRef-Custom
// Copyright (c) 2026 Qtoom & Ameen. All rights reserved.

//! بوابة الأمان بالشارة (`Badge ACL`) لعمليات النشر والاشتراك وتسجيل العقد في `dsd` (`0 unsafe`).

use tamra_proto::is_admin_badge;

use crate::topic::topic_prefix;

const PROTECTED_SYSTEM_NODES: &[&[u8]] = &[
    b"init", b"dsd", b"display", b"input", b"vfs", b"storage", b"net", b"updater", b"sysmgr",
];

const PRIVILEGED_PREFIXES: &[&[u8]] = &[
    b"svc", b"power", b"sys", b"update", b"security", b"dsd",
];

/// هل تملك هذه الجلسة (شارتها `badge` والعقدة المملوكة لها `owned_node`) حق النشر على `topic`؟
pub fn can_publish(badge: u64, owned_node: Option<&[u8]>, topic: &[u8]) -> bool {
    if is_admin_badge(badge) {
        return true;
    }

    let prefix = topic_prefix(topic);
    if PRIVILEGED_PREFIXES.contains(&prefix) {
        return false;
    }

    // يُسمح لأي خدمة غير إدارية بالنشر ضمن نطاق اسم عقدتها المسجلة حصراً (مثل `display.mode` لمالك `display`).
    if let Some(node_name) = owned_node {
        if prefix == node_name {
            return true;
        }
    }

    // البادئات العامة المسموحة لأي تطبيق/عميل موثوق الجلسة.
    matches!(prefix, b"app" | b"probe" | b"user")
}

/// هل يحق للجلسة الاشتراك بالنمط المحدد؟
pub fn can_subscribe(badge: u64, pattern: &[u8]) -> bool {
    if is_admin_badge(badge) {
        return true;
    }
    // يُمنع غير الإداريين من التنصت المباشر على قناة الأمن الداخلية.
    topic_prefix(pattern) != b"security"
}

/// هل يُسمح للجلسة بتسجيل اسم العقدة؟ (يمنع انتحال أسماء النظام إن كانت محجوزة أو بحوزة آخر).
pub fn is_protected_system_name(name: &[u8]) -> bool {
    PROTECTED_SYSTEM_NODES.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tamra_proto::{BADGE_ADMIN_PREFIX, BADGE_CLIENT_PREFIX};

    #[test]
    fn enforce_badge_publish_acls() {
        let cli = BADGE_CLIENT_PREFIX | 103;
        let adm = BADGE_ADMIN_PREFIX | 100;

        assert!(!can_publish(cli, None, b"power.sleep"));
        assert!(!can_publish(cli, None, b"svc.vfs.down"));
        assert!(!can_publish(cli, None, b"vfs.mount"));
        assert!(can_publish(cli, Some(b"vfs"), b"vfs.mount"));
        assert!(can_publish(cli, None, b"app.notify"));
        assert!(can_publish(cli, None, b"probe.ping"));

        assert!(can_publish(adm, None, b"power.sleep"));
        assert!(can_publish(adm, None, b"svc.vfs.ready"));
        assert!(can_subscribe(cli, b"power.*"));
        assert!(!can_subscribe(cli, b"security.audit"));
        assert!(can_subscribe(adm, b"security.audit"));
    }
}
