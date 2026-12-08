; ETERNITY-X BIOS Boot Sector Stub
[org 0x7c00]
start:
    cli
    hlt
times 510-($-$$) db 0
dw 0xaa55
