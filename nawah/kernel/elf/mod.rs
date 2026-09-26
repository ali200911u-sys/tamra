/// # محمل ELF64 — قراءة ملفات البرامج المجمعة
///
/// يقرأ رأس ELF64 ورؤوس البرنامج (Program Headers)
/// ويستخرج القطع القابلة للتحميل (PT_LOAD segments)
///
/// ## الحد الأدنى المطلوب:
/// - ELF64 (class=2, data=little-endian)
/// - x86_64 (machine=0x3E)
/// - قطعة واحدة على الأقل من نوع PT_LOAD

/// السحر: 0x7F 'E' 'L' 'F'
const ELF_MAGIC: [u8; 4] = [0x7F, b'E', b'L', b'F'];

/// نوع القطعة: قابلة للتحميل في الذاكرة
const PT_LOAD: u32 = 1;

/// أعلام القطعة
const PF_X: u32 = 1; // قابلة للتنفيذ
const PF_W: u32 = 2; // قابلة للكتابة
const PF_R: u32 = 4; // قابلة للقراءة

/// رأس ELF64
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64Header {
    pub e_ident: [u8; 16],      // السحر + class + data + version + OS/ABI
    pub e_type: u16,             // نوع الملف (ET_EXEC=2)
    pub e_machine: u16,          // نوع المعالج (EM_X86_64=0x3E)
    pub e_version: u32,
    pub e_entry: u64,            // 🔴 نقطة الدخول — أهم حقل!
    pub e_phoff: u64,            // إزاحة رؤوس البرنامج
    pub e_shoff: u64,            // إزاحة رؤوس الأقسام
    pub e_flags: u32,
    pub e_ehsize: u16,
    pub e_phentsize: u16,        // حجم كل رأس برنامج
    pub e_phnum: u16,            // 🔴 عدد رؤوس البرنامج
    pub e_shentsize: u16,
    pub e_shnum: u16,
    pub e_shstrndx: u16,
}

/// رأس قطعة البرنامج (Program Header)
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Elf64Phdr {
    pub p_type: u32,     // نوع القطعة (PT_LOAD=1)
    pub p_flags: u32,    // أعلام (PF_R | PF_W | PF_X)
    pub p_offset: u64,   // إزاحة القطعة في الملف
    pub p_vaddr: u64,    // 🔴 العنوان الافتراضي المطلوب
    pub p_paddr: u64,    // العنوان الفيزيائي (نتجاهله)
    pub p_filesz: u64,   // 🔴 حجم البيانات في الملف
    pub p_memsz: u64,    // 🔴 حجم القطعة في الذاكرة (≥ filesz)
    pub p_align: u64,    // محاذاة
}

/// قطعة محملة — النتيجة النهائية
#[derive(Debug, Clone, Copy)]
pub struct LoadSegment {
    pub vaddr: u64,       // أين تُربط في الذاكرة الافتراضية
    pub file_offset: u64, // أين البيانات في ملف ELF
    pub file_size: u64,   // كم بايت ننسخ من الملف
    pub mem_size: u64,    // كم بايت نخصص (الباقي أصفار — BSS)
    pub writable: bool,   // قابلة للكتابة؟
    pub executable: bool, // قابلة للتنفيذ؟
}

/// نتيجة تحليل ملف ELF
pub struct ElfInfo {
    pub entry_point: u64,               // نقطة الدخول
    pub segments: [LoadSegment; 8],      // القطع القابلة للتحميل
    pub segment_count: usize,           // عدد القطع الفعلي
}

/// تحليل ملف ELF64 من بايتات خام
pub fn parse_elf64(data: &[u8]) -> Result<ElfInfo, &'static str> {
    if data.len() < 64 {
        return Err("ELF: file too small");
    }

    // التحقق من السحر
    if data[0..4] != ELF_MAGIC {
        return Err("ELF: bad magic");
    }

    // التحقق من class=64bit و data=little-endian
    if data[4] != 2 { return Err("ELF: not 64-bit"); }
    if data[5] != 1 { return Err("ELF: not little-endian"); }

    // قراءة الرأس
    let hdr = unsafe { &*(data.as_ptr() as *const Elf64Header) };

    if hdr.e_machine != 0x3E {
        return Err("ELF: not x86_64");
    }

    let ph_off = hdr.e_phoff as usize;
    let ph_size = hdr.e_phentsize as usize;
    let ph_count = hdr.e_phnum as usize;

    if ph_count == 0 {
        return Err("ELF: no program headers");
    }

    let mut info = ElfInfo {
        entry_point: hdr.e_entry,
        segments: [LoadSegment {
            vaddr: 0, file_offset: 0, file_size: 0,
            mem_size: 0, writable: false, executable: false,
        }; 8],
        segment_count: 0,
    };

    // قراءة رؤوس البرنامج
    for i in 0..ph_count {
        let offset = ph_off + i * ph_size;
        if offset + ph_size > data.len() {
            return Err("ELF: phdr out of bounds");
        }

        let phdr = unsafe { &*(data.as_ptr().add(offset) as *const Elf64Phdr) };

        if phdr.p_type != PT_LOAD { continue; }

        if info.segment_count >= 8 {
            return Err("ELF: too many LOAD segments");
        }

        info.segments[info.segment_count] = LoadSegment {
            vaddr: phdr.p_vaddr,
            file_offset: phdr.p_offset,
            file_size: phdr.p_filesz,
            mem_size: phdr.p_memsz,
            writable: phdr.p_flags & PF_W != 0,
            executable: phdr.p_flags & PF_X != 0,
        };
        info.segment_count += 1;
    }

    if info.segment_count == 0 {
        return Err("ELF: no LOAD segments");
    }

    Ok(info)
}
