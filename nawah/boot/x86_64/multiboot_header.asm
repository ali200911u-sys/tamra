section .multiboot_header
header_start:
    dd 0xe85250d6               ; Multiboot2 Magic Number
    dd 0                        ; Architecture: 0 = i386/x86
    dd header_end - header_start ; Header Length
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start)) ; Checksum

    dw 0    ; type = 0 (end tag)
    dw 0    ; flags
    dd 8    ; size
header_end:
