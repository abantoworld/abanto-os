#![allow(static_mut_refs)]
#![allow(dead_code)]

pub mod runqueue;

use crate::process::{FilamentState, FlowPriority, NexusFilament};
use runqueue::EpochQueues;

pub const MAX_FILAMENTS: usize = 8;

static mut ACTIVE_QUEUES: EpochQueues = EpochQueues::new();
static mut EXHAUSTED_QUEUES: EpochQueues = EpochQueues::new();
static mut CURRENT_FILAMENT_ID: u64 = 0;
static mut BOOTSTRAP_SP: usize = 0;
static mut CURRENT_EPOCH: u64 = 1;
static mut SWITCH_LOG_COUNT: usize = 0;
static mut FILAMENTS: [Option<NexusFilament>; MAX_FILAMENTS] = [
    None, None, None, None, None, None, None, None,
];

pub fn init() {
    crate::serial::print("[Q-FLOW] Preemptive scheduler initialized (Active: 0, Exhausted: 0).\n");
}

pub fn spawn_filament(
    id: u64,
    vessel_id: u64,
    priority: FlowPriority,
    entry_fn: extern "C" fn(),
) -> Result<u64, &'static str> {
    unsafe {
        for slot in FILAMENTS.iter_mut() {
            if slot.is_none() {
                *slot = Some(NexusFilament::new(id, vessel_id, priority));
                if let Some(ref mut f) = slot {
                    f.init_stack(entry_fn);
                }
                return Ok(id);
            }
        }
        Err("ERR_FILAMENT_TABLE_FULL")
    }
}

pub fn enqueue_active(id: u64) -> Result<(), &'static str> {
    unsafe {
        let fil = match get_filament_mut(id) {
            Some(f) => f,
            None => return Err("ERR_FILAMENT_NOT_FOUND"),
        };
        // Invariant 1: Singular Queue Residence
        if fil.sched_queue_id != 0 {
            return Err("ERR_DOUBLE_QUEUE_INSERTION");
        }
        let tier = fil.priority as usize;
        ACTIVE_QUEUES.push(tier, id)?;
        fil.sched_queue_id = 1;
        fil.state = FilamentState::Runnable;
        Ok(())
    }
}

pub fn enqueue_exhausted(id: u64) -> Result<(), &'static str> {
    unsafe {
        let fil = match get_filament_mut(id) {
            Some(f) => f,
            None => return Err("ERR_FILAMENT_NOT_FOUND"),
        };
        // Invariant 1: Singular Queue Residence
        if fil.sched_queue_id != 0 {
            return Err("ERR_DOUBLE_QUEUE_INSERTION");
        }
        let tier = fil.priority as usize;
        EXHAUSTED_QUEUES.push(tier, id)?;
        fil.sched_queue_id = 2;
        fil.state = FilamentState::Runnable;
        Ok(())
    }
}

pub unsafe fn get_filament_mut(id: u64) -> Option<&'static mut NexusFilament> {
    for slot in FILAMENTS.iter_mut() {
        if let Some(ref mut f) = slot {
            if f.id == id {
                return Some(f);
            }
        }
    }
    None
}

pub fn current_id() -> u64 {
    unsafe { CURRENT_FILAMENT_ID }
}

pub fn active_count() -> usize {
    unsafe { ACTIVE_QUEUES.total_count() }
}

pub fn exhausted_count() -> usize {
    unsafe { EXHAUSTED_QUEUES.total_count() }
}

pub fn qflow_yield() {
    unsafe {
        let cur_id = CURRENT_FILAMENT_ID;
        if cur_id == 0 {
            qflow_schedule();
            return;
        }

        if let Some(fil) = get_filament_mut(cur_id) {
            fil.quantum_remaining = 0;
            fil.sched_queue_id = 0;
            let _ = enqueue_exhausted(cur_id);
            fil.state = FilamentState::Runnable;
        }

        qflow_schedule();
    }
}

pub fn qflow_terminate() {
    unsafe {
        let cur_id = CURRENT_FILAMENT_ID;
        if let Some(fil) = get_filament_mut(cur_id) {
            fil.state = FilamentState::Terminated;
            fil.sched_queue_id = 0;
        }
        qflow_schedule();
    }
}

pub fn qflow_schedule() {
    unsafe {
        // Invariant 4: Epoch Swap Monotonicity
        if ACTIVE_QUEUES.is_empty() && !EXHAUSTED_QUEUES.is_empty() {
            core::mem::swap(&mut ACTIVE_QUEUES, &mut EXHAUSTED_QUEUES);
            CURRENT_EPOCH += 1;
            for slot in FILAMENTS.iter_mut() {
                if let Some(ref mut f) = slot {
                    if f.sched_queue_id == 2 {
                        f.sched_queue_id = 1;
                        f.quantum_remaining = f.nominal_quantum;
                    }
                }
            }
        }

        let next_candidate = ACTIVE_QUEUES.pop_highest();
        let (_next_tier, next_id) = match next_candidate {
            Some(pair) => pair,
            None => {
                if CURRENT_FILAMENT_ID != 0 {
                    let cur_id = CURRENT_FILAMENT_ID;
                    CURRENT_FILAMENT_ID = 0;
                    let cur_sp_ptr = match get_filament_mut(cur_id) {
                        Some(f) => &mut f.saved_sp as *mut usize,
                        None => return,
                    };
                    crate::arch::eternity_switch_context(cur_sp_ptr, BOOTSTRAP_SP);
                }
                return;
            }
        };

        let prev_id = CURRENT_FILAMENT_ID;
        if prev_id == next_id {
            if let Some(f) = get_filament_mut(next_id) {
                f.state = FilamentState::Running;
                f.sched_queue_id = 0;
            }
            return;
        }

        let next_sp = match get_filament_mut(next_id) {
            Some(f) => {
                f.state = FilamentState::Running;
                f.sched_queue_id = 0;
                f.saved_sp
            }
            None => return,
        };

        let prev_sp_ptr = if prev_id == 0 {
            &raw mut BOOTSTRAP_SP
        } else {
            match get_filament_mut(prev_id) {
                Some(f) => &mut f.saved_sp as *mut usize,
                None => return,
            }
        };

        CURRENT_FILAMENT_ID = next_id;

        if prev_id != 0 && next_id != 0 && SWITCH_LOG_COUNT < 4 {
            SWITCH_LOG_COUNT += 1;
            crate::serial::print("[Q-FLOW] Context switch: Filament ");
            crate::serial::print_u64(prev_id);
            crate::serial::print(" -> Filament ");
            crate::serial::print_u64(next_id);
            crate::serial::print("\n");
        }

        crate::arch::eternity_switch_context(prev_sp_ptr, next_sp);
    }
}
