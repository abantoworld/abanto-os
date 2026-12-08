/// VGA Text Mode Framebuffer Driver (0xB8000)
const VGA_BUFFER: *mut u8 = 0xB8000 as *mut u8;

pub fn init() {}

pub fn print(s: &str) {
    let mut offset = 0;
    for b in s.bytes() {
        unsafe {
            *VGA_BUFFER.offset(offset) = b;
            *VGA_BUFFER.offset(offset + 1) = 0x0F; // white on black
        }
        offset += 2;
    }
}
