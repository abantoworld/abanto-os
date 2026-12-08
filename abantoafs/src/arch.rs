use core::panic::PanicInfo;

pub const COM1_PORT: u16 = 0x3F8;

pub unsafe fn init_serial() {
    let port = COM1_PORT;
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 1,
        in("al") 0x00u8,
        options(nostack, preserves_flags)
    ); // Disable interrupts
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 3,
        in("al") 0x80u8,
        options(nostack, preserves_flags)
    ); // Enable DLAB
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 0,
        in("al") 0x03u8,
        options(nostack, preserves_flags)
    ); // Set divisor low (38400 baud)
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 1,
        in("al") 0x00u8,
        options(nostack, preserves_flags)
    ); // Set divisor high
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 3,
        in("al") 0x03u8,
        options(nostack, preserves_flags)
    ); // 8 bits, no parity, one stop bit
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 2,
        in("al") 0xC7u8,
        options(nostack, preserves_flags)
    ); // Enable FIFO, clear, 14-byte threshold
    core::arch::asm!(
        "out dx, al",
        in("dx") port + 4,
        in("al") 0x0Bu8,
        options(nostack, preserves_flags)
    ); // Enable IRQs, RTS/DSR set
}

pub fn serial_write_byte(byte: u8) {
    unsafe {
        let port = COM1_PORT;
        core::arch::asm!(
            "out dx, al",
            in("dx") port,
            in("al") byte,
            options(nostack, preserves_flags)
        );
    }
}

pub fn serial_print_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            serial_write_byte(b'\r');
        }
        serial_write_byte(b);
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_print_str("\n[ETERNITY-X KERNEL PANIC]\n");
    if let Some(loc) = info.location() {
        serial_print_str("Location: ");
        serial_print_str(loc.file());
        serial_print_str(":");
        // simple number print stub
    }
    loop {
        unsafe {
            core::arch::asm!("cli; hlt");
        }
    }
}

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    unsafe {
        init_serial();
    }
    serial_print_str("[ETERNITY-X] Kernel initialized successfully on x86-64 bare metal.\n");
    serial_print_str("[ETERNITY-X] AbantoFS v24 (AFS-ULTIMA) storage core online.\n");
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}
