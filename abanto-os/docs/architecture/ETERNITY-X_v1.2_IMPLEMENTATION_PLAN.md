# ABANTO OS — ETERNITY-X v1.2 IMPLEMENTATION PLAN
## Process Management & Multitasking Milestone

**Document:** `ETERNITY-X_v1.2_IMPLEMENTATION_PLAN.md`  
**Milestone:** v1.2 (Process Management & Multitasking)  
**Kernel:** ETERNITY-X  
**Operating System:** ABANTO OS  
**Status:** Approved & Executable Implementation Plan  

---

## 1. MILESTONE OBJECTIVES

Transform the architectural designs of **NEXUS** (Execution Duality) and **Q-FLOW** (Dual-Epoch Flow Scheduler) into compilable, runtime-verified kernel source code.

### Acceptance Goals
1. Preserve existing BIOS bootloader, 64 MiB raw disk image packaging, and AbantoFS v24 storage integrity.
2. Implement `NexusVessel` (resource and address-space domain) and `NexusFilament` (schedulable CPU execution entity).
3. Implement a dedicated x86-64 hardware context-switch assembly routine (`eternity_switch_context`) preserving callee-saved registers and RFLAGS.
4. Implement Q-FLOW Dual-Epoch Active and Exhausted runqueues across five priority tiers.
5. Create at least two independent kernel filaments with separate stacks and observable counters.
6. Verify context switching, state preservation, and safe yielding in QEMU with captured serial diagnostics.
7. Ensure zero compiler warnings and zero compilation errors.

---

## 2. DETAILED PHASE ROADMAP

### Phase A: NEXUS Data Model
- Create `kernel/src/process/vessel.rs`:
  - `NexusVessel` struct holding stable ID, PML4 root address, quota bounds, memory accounting, and filament count.
  - Lifecycle state machine: `Dormant -> Active -> Quiescent -> Terminated`.
- Create `kernel/src/process/filament.rs`:
  - `NexusFilament` struct holding stable ID, parent vessel ID, saved stack pointer (`RSP`), priority flow tier, quantum remaining, and state (`Dormant`, `Runnable`, `Running`, `Blocked`, `Terminated`).
  - Pre-allocated 16 KiB stacks aligned to 16 bytes with guard boundary checks.
  - Method `init_stack(entry_point)` preparing the initial callee-saved register frame.

### Phase B: Hardware Context Switch ABI
- Create `kernel/src/arch/context.rs`:
  - Implement `eternity_switch_context(prev_sp: *mut usize, next_sp: usize)` using `core::arch::global_asm!`.
  - Push callee-saved registers (`r15, r14, r13, r12, rbx, rbp, rflags`) to current stack.
  - Save current `RSP` into `*prev_sp`.
  - Load `RSP` from `next_sp`.
  - Pop callee-saved registers from the new stack.
  - Return (`retq`) to the instruction pointer saved on the new stack.

### Phase C: Q-FLOW Dual-Epoch Scheduler
- Create `kernel/src/scheduler/runqueue.rs`:
  - Active and Exhausted epoch arrays indexed by 5 priority tiers:
    - Tier 0: `Critical` (1 ms)
    - Tier 1: `Interactive` (4 ms)
    - Tier 2: `SystemService` (10 ms)
    - Tier 3: `StandardBatch` (20 ms)
    - Tier 4: `IdleHarvest` (50 ms)
  - Constant-time $O(1)$ queue selection.
  - Atomic epoch swap when the active queue drains.
- Create `kernel/src/scheduler/mod.rs`:
  - `qflow_schedule()` and `qflow_yield()` functions.
  - Prevents double-queue insertion through strict queue ID tracking.

### Phase D: Timer Integration
- Interlock Q-FLOW quantum decrement with Timer IRQ0.
- Safe preemption trigger at clean kernel execution points.

### Phase E: Real Multitasking Test
- Instantiate `TestVessel` (ID: 1).
- Spawn `Filament 1 (Alpha)` and `Filament 2 (Beta)`.
- Execute alternating context switches:
  - Alpha increments `counter_a` -> yields to Q-FLOW.
  - Beta increments `counter_b` -> yields to Q-FLOW.
  - Alpha resumes -> counter preserved -> increments -> yields.
  - Beta resumes -> counter preserved -> increments -> yields.
- Output observable telemetry over COM1 UART.
