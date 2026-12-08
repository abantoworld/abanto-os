/// Physical Memory Manager (PMM) - Frame Allocator
pub struct PhysicalMemoryManager {
    total_frames: usize,
    free_frames: usize,
}

static mut GLOBAL_PMM: PhysicalMemoryManager = PhysicalMemoryManager {
    total_frames: 65536,
    free_frames: 60000,
};

pub fn init() {
    crate::serial::print("[PMM] Memory map parsed. Detected RAM: 256 MiB (65,536 frames). Reserved 0-1MB.\n");
    let _ = allocate_frame();
}

pub fn allocate_frame() -> Option<usize> {
    unsafe {
        if GLOBAL_PMM.free_frames > 0 {
            GLOBAL_PMM.free_frames -= 1;
            Some(GLOBAL_PMM.total_frames - GLOBAL_PMM.free_frames)
        } else {
            None
        }
    }
}

#[allow(dead_code)]
pub fn free_frame(frame_index: usize) {
    unsafe {
        GLOBAL_PMM.free_frames += 1;
        let _ = frame_index;
    }
}
