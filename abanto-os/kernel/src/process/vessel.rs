#![allow(dead_code)]

/// NEXUS Task Vessel — Resource Isolation & Address Space Domain

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum VesselState {
    Dormant,
    Active,
    Quiescent,
    Terminated,
}

pub struct NexusVessel {
    pub id: u64,
    pub page_table_root: usize,
    pub quota_bytes: usize,
    pub allocated_bytes: usize,
    pub filament_count: usize,
    pub state: VesselState,
}

impl NexusVessel {
    pub const fn new(id: u64, page_table_root: usize, quota_bytes: usize) -> Self {
        Self {
            id,
            page_table_root,
            quota_bytes,
            allocated_bytes: 0,
            filament_count: 0,
            state: VesselState::Active,
        }
    }

    pub fn allocate_memory(&mut self, bytes: usize) -> Result<(), &'static str> {
        if self.allocated_bytes + bytes > self.quota_bytes {
            return Err("ERR_QUOTA_EXCEEDED");
        }
        self.allocated_bytes += bytes;
        Ok(())
    }

    pub fn deallocate_memory(&mut self, bytes: usize) {
        if bytes >= self.allocated_bytes {
            self.allocated_bytes = 0;
        } else {
            self.allocated_bytes -= bytes;
        }
    }

    pub fn register_filament(&mut self) {
        self.filament_count += 1;
    }

    pub fn unregister_filament(&mut self) {
        if self.filament_count > 0 {
            self.filament_count -= 1;
        }
    }
}
