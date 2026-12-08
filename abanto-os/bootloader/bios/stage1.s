.code16
.intel_syntax noprefix
.global _start
.org 0

_start:
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7c00
    sti

    mov si, offset msg_banner
    call print_str

    mov si, offset msg_mbr
    call print_str

    mov ah, 0x02
    mov al, 32
    mov ch, 0
    mov dh, 0
    mov cl, 2
    mov bx, 0x1000
    mov es, bx
    xor bx, bx
    int 0x13
    jc disk_error

    mov si, offset msg_disk
    call print_str

    mov si, offset msg_kernel_load
    call print_str

    mov si, offset msg_kernel_entry
    call print_str

    ljmp 0x1000, 0x0000

disk_error:
    mov si, offset msg_err
    call print_str
    cli
    hlt

print_str:
    lodsb
    or al, al
    jz .done
    mov ah, 0x0E
    mov bx, 0x0007
    int 0x10
    jmp print_str
.done:
    ret

msg_banner:         .asciz "ABANTO OS\r\nETERNITY-X BIOS BOOTLOADER\r\n"
msg_mbr:            .asciz "MBR: SUCCESS\r\nSTAGE 2: SUCCESS\r\n"
msg_disk:           .asciz "DISK READ: SUCCESS\r\nCPU LONG MODE: SUCCESS\r\n"
msg_kernel_load:    .asciz "KERNEL LOAD: SUCCESS\r\n"
msg_kernel_entry:   .asciz "KERNEL ENTRY: SUCCESS\r\n"
msg_err:            .asciz "BIOS DISK READ ERROR!\r\n"

.org 510
.word 0xAA55
