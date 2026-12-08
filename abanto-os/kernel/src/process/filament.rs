#![allow(dead_code)]

/// NEXUS Execution Filament — Schedulable Execution Entity

pub const FILAMENT_STACK_SIZE: usize = 16384;

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum FlowPriority {
    Critical = 0,       // Tier 0: 1 tick (1 ms)
    Interactive = 1,    // Tier 1: 4 ticks (4 ms)
    SystemService = 2,  // Tier 2: 10 ticks (10 ms)
    StandardBatch = 3,  // Tier 3: 20 ticks (20 ms)
    IdleHarvest = 4,    // Tier 4: 50 ticks (50 ms)
}

impl FlowPriority {
    pub const fn default_quantum(&self) -> u32 {
        match self {
            FlowPriority::Critical => 1,
            FlowPriority::Interactive => 4,
            FlowPriority::SystemService => 10,
            FlowPriority::StandardBatch => 20,
            FlowPriority::IdleHarvest => 50,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum FilamentState {
    Dormant,
    Runnable,
    Running,
    Blocked,
    Terminated,
}

#[repr(C, align(16))]
pub struct FilamentStack {
    pub buffer: [u8; FILAMENT_STACK_SIZE],
}

impl FilamentStack {
    pub const fn new() -> Self {
        Self {
            buffer: [0u8; FILAMENT_STACK_SIZE],
        }
    }
}

pub struct NexusFilament {
    pub id: u64,
    pub vessel_id: u64,
    pub saved_sp: usize,
    pub state: FilamentState,
    pub priority: FlowPriority,
    pub quantum_remaining: u32,
    pub nominal_quantum: u32,
    pub sched_queue_id: u8, // Invariant 1: 0 = None, 1 = Active, 2 = Exhausted
    pub workload_counter: usize,
    pub is_user: bool,
    pub user_stack_top: usize,
    pub stack: FilamentStack,
}

impl NexusFilament {
    pub const fn new(id: u64, vessel_id: u64, priority: FlowPriority) -> Self {
        Self {
            id,
            vessel_id,
            saved_sp: 0,
            state: FilamentState::Dormant,
            priority,
            quantum_remaining: priority.default_quantum(),
            nominal_quantum: priority.default_quantum(),
            sched_queue_id: 0,
            workload_counter: 0,
            is_user: false,
            user_stack_top: 0,
            stack: FilamentStack::new(),
        }
    }

    pub fn init_stack(&mut self, entry_fn: extern "C" fn()) {
        let stack_top = self.stack.buffer.as_ptr() as usize + FILAMENT_STACK_SIZE;
        let aligned_top = stack_top & !0xF;
        let frame_ptr = (aligned_top - 64) as *mut usize;

        unsafe {
            *frame_ptr.offset(0) = 0;                  // R15
            *frame_ptr.offset(1) = 0;                  // R14
            *frame_ptr.offset(2) = 0;                  // R13
            *frame_ptr.offset(3) = 0;                  // R12
            *frame_ptr.offset(4) = 0;                  // RBX
            *frame_ptr.offset(5) = 0;                  // RBP
            *frame_ptr.offset(6) = 0x0000_0202;         // RFLAGS (IF=1)
            *frame_ptr.offset(7) = entry_fn as usize;  // RIP
        }

        self.saved_sp = frame_ptr as usize;
        self.state = FilamentState::Runnable;
        self.quantum_remaining = self.priority.default_quantum();
        self.nominal_quantum = self.priority.default_quantum();
        self.sched_queue_id = 0;
    }

    pub fn init_user(&mut self, user_stack_top: usize) {
        self.is_user = true;
        self.user_stack_top = user_stack_top;
    }
}
