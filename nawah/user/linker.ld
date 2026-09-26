/* Nawah User Space Linker Script */
/* برامج المستخدم تبدأ من 0x80010000 (slot 1 default) */
/* محمل ELF يقرأ العناوين من program headers فالعنوان هنا هو الافتراضي */

ENTRY(_start)

SECTIONS
{
    . = 0x80010000;

    .text : ALIGN(4096)
    {
        *(.text._start)
        *(.text .text.*)
    }

    .rodata : ALIGN(4096)
    {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4096)
    {
        *(.data .data.*)
    }

    .bss : ALIGN(4096)
    {
        *(.bss .bss.*)
    }

    /DISCARD/ :
    {
        *(.comment)
        *(.eh_frame)
        *(.note.*)
    }
}
