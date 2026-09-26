//! سجل خدمات نظام دجلة — يربط أسماء الخدمات بمنافذ IPC

const MAX_SERVICES: usize = 16;

#[derive(Clone, Copy)]
pub struct ServiceEntry {
    pub name:   [u8; 16],
    pub port:   usize,
    pub active: bool,
}

impl ServiceEntry {
    // const fn ضرورية لتهيئة المصفوفة الثابتة في no_std بدون heap
    pub const fn empty() -> Self {
        Self { name: [0u8; 16], port: 0, active: false }
    }
}

pub struct ServiceRegistry {
    entries: [ServiceEntry; MAX_SERVICES],
    count:   usize,
}

impl ServiceRegistry {
    pub const fn new() -> Self {
        const E: ServiceEntry = ServiceEntry::empty();
        Self { entries: [E; MAX_SERVICES], count: 0 }
    }

    /// تسجيل خدمة جديدة — يُرجع false إذا امتلأ السجل
    pub fn register(&mut self, name: &[u8], port: usize) -> bool {
        if self.count >= MAX_SERVICES { return false; }
        let mut entry_name = [0u8; 16];
        let len = name.len().min(16);
        entry_name[..len].copy_from_slice(&name[..len]);
        self.entries[self.count] = ServiceEntry { name: entry_name, port, active: true };
        self.count += 1;
        true
    }

    /// البحث بالاسم — مطابقة كاملة (exact match) لا جزئية (prefix).
    ///
    /// كلا الاسمين (المخزّن والمطلوب) يُقصّان عند أول \0 قبل المقارنة.
    /// يمنع تطابق "log" مع "logger" أو "log_server" غلطاً.
    pub fn lookup(&self, name: &[u8]) -> Option<usize> {
        // قصّ الاسم المطلوب عند أول \0
        let query_end = name.iter().position(|&b| b == 0).unwrap_or(name.len());
        let query = &name[..query_end.min(16)];

        self.entries[..self.count].iter()
            .find(|e| {
                if !e.active { return false; }
                // قصّ الاسم المخزّن عند أول \0
                let stored_end = e.name.iter().position(|&b| b == 0).unwrap_or(16);
                let stored = &e.name[..stored_end];
                // مطابقة كاملة بين الاسمين المقصوصين
                stored == query
            })
            .map(|e| e.port)
    }

    pub fn count(&self) -> usize { self.count }
}
