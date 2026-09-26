//! نظام الملفات في الذاكرة (RamFS)
//!
//! شجرة ملفات ثابتة مدمجة وقت الترجمة — لا تخصيص ذاكرة ديناميكي.
//! الهدف: توفير بيانات قابلة للقراءة فور إقلاع النظام.
//!
//! ## الشجرة الافتراضية
//! ```text
//! /
//! ├── bin/      (مجلد فارغ — لا ملفات تنفيذية حتى الآن)
//! └── etc/
//!     ├── hostname    → "dijlah\n"
//!     └── os-release  → "NAME=Dijlah OS\nVERSION=0.1-phase2\n"
//! ```

// ══════════════════════════════════════════════════════════════
//  هياكل البيانات الثابتة
// ══════════════════════════════════════════════════════════════

pub struct RamFile {
    pub name: &'static [u8],
    pub data: &'static [u8],
}

pub struct RamDir {
    pub name:    &'static [u8],
    pub files:   &'static [RamFile],
    pub subdirs: &'static [RamDir],
}

// ══════════════════════════════════════════════════════════════
//  شجرة الملفات — مدمجة في الثنائي (rodata)
// ══════════════════════════════════════════════════════════════

static FILES_ETC: [RamFile; 2] = [
    RamFile { name: b"hostname",   data: b"dijlah\n" },
    RamFile { name: b"os-release", data: b"NAME=Dijlah OS\nVERSION=0.1-phase2\nID=dijlah\n" },
];

static ROOT_SUBDIRS: [RamDir; 2] = [
    RamDir { name: b"bin", files: &[], subdirs: &[] },
    RamDir { name: b"etc", files: &FILES_ETC, subdirs: &[] },
];

pub static ROOT: RamDir = RamDir {
    name:    b"/",
    files:   &[],
    subdirs: &ROOT_SUBDIRS,
};

// ══════════════════════════════════════════════════════════════
//  دوال البحث
// ══════════════════════════════════════════════════════════════

/// تحليل المسار: يُعيد (مكوّن_أول، باقي_المسار)
/// مثال: b"/etc/hostname" → (b"etc", b"/hostname")
fn split_first(path: &[u8]) -> (&[u8], &[u8]) {
    let path = if path.first() == Some(&b'/') { &path[1..] } else { path };
    match path.iter().position(|&b| b == b'/') {
        Some(i) => (&path[..i], &path[i..]),
        None    => (path, b""),
    }
}

/// البحث عن ملف بمسار مطلق مثل b"/etc/hostname"
pub fn lookup_file(path: &[u8]) -> Option<&'static RamFile> {
    lookup_file_in(&ROOT, path)
}

fn lookup_file_in(dir: &'static RamDir, path: &[u8]) -> Option<&'static RamFile> {
    let (component, rest) = split_first(path);
    if component.is_empty() { return None; }

    if rest.is_empty() || rest == b"/" {
        // المستوى الأخير — ابحث عن ملف باسمه
        for file in dir.files.iter() {
            if file.name == component {
                return Some(unsafe { &*(file as *const RamFile) });
            }
        }
        return None;
    }

    // ابحث في المجلدات الفرعية
    for subdir in dir.subdirs.iter() {
        if subdir.name == component {
            return lookup_file_in(
                unsafe { &*(subdir as *const RamDir) },
                rest,
            );
        }
    }
    None
}

/// البحث عن مجلد بمسار مطلق مثل b"/etc"
pub fn lookup_dir(path: &[u8]) -> Option<&'static RamDir> {
    lookup_dir_in(&ROOT, path)
}

fn lookup_dir_in(dir: &'static RamDir, path: &[u8]) -> Option<&'static RamDir> {
    if path == b"/" || path.is_empty() {
        return Some(unsafe { &*(dir as *const RamDir) });
    }

    let (component, rest) = split_first(path);
    if component.is_empty() { return None; }

    for subdir in dir.subdirs.iter() {
        if subdir.name == component {
            let sd = unsafe { &*(subdir as *const RamDir) };
            if rest.is_empty() || rest == b"/" {
                return Some(sd);
            }
            return lookup_dir_in(sd, rest);
        }
    }
    None
}

/// إحصاء ملف أو مجلد: يُعيد (size_bytes, is_dir)
pub fn stat(path: &[u8]) -> Option<(u32, bool)> {
    if let Some(file) = lookup_file(path) {
        return Some((file.data.len() as u32, false));
    }
    if lookup_dir(path).is_some() {
        return Some((0, true));
    }
    None
}

/// بناء قائمة أسماء محتويات مجلد في مخزن (مفصولة بـ \n)
/// يُعيد عدد البايتات المكتوبة
pub fn list_dir(path: &[u8], out: &mut [u8]) -> usize {
    let dir = match lookup_dir(path) {
        Some(d) => d,
        None    => return 0,
    };

    let mut pos = 0usize;

    for file in dir.files.iter() {
        let name = file.name;
        if pos + name.len() + 1 > out.len() { break; }
        out[pos..pos + name.len()].copy_from_slice(name);
        pos += name.len();
        out[pos] = b'\n';
        pos += 1;
    }

    for subdir in dir.subdirs.iter() {
        let name = subdir.name;
        if pos + name.len() + 2 > out.len() { break; }
        out[pos..pos + name.len()].copy_from_slice(name);
        pos += name.len();
        out[pos] = b'/';
        pos += 1;
        out[pos] = b'\n';
        pos += 1;
    }

    pos
}
