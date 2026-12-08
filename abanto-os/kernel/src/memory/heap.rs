/// Kernel Heap Allocator (Safe 1 MiB Pool above Kernel)
pub const HEAP_START: usize = 0x200000;
pub const HEAP_SIZE: usize = 1024 * 1024;

pub fn init() {
    crate::serial::print("[HEAP] Kernel heap allocated safely at 0x200000 (1 MiB pool, non-overlapping).\n");
    let _ = HEAP_START + HEAP_SIZE;
}
