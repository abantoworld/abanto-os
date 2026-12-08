# ABANTO OS — ETERNITY-X NATIVE PROCESS & EXECUTION ARCHITECTURE (NEXUS)

**Document Version:** 1.0.0-ORIGINAL  
**Kernel Subsystem:** NEXUS (Class A Execution Subsystem)  
**Architecture:** Original Modular Hybrid Kernel  
**Status:** Process, Filament & Address-Space Domain Specification  

---

## 1. DUALITY MODEL: TASK VESSELS AND EXECUTION FILAMENTS

ETERNITY-X rejects the monolithic Unix `task_struct` and Windows `EPROCESS/KTHREAD` designs where memory management, scheduling, signal handling, and hardware context are entrained in massive, tangled structures. 

Instead, NEXUS strictly decouples **Resource Containment** from **Schedulable Execution**:

```text
+-------------------------------------------------------------------------------+
|                        NEXUS TASK VESSEL (Resource Domain)                     |
|                                                                               |
|  [Vessel ID: u64]           [Parent ID: u64]          [Epoch: u64]            |
|  [PML4 Address: usize]      [Quota Budget: NexusQuota][Status: VesselStatus]  |
|  [Capability Table: 256 x SecuraToken]                [Memory Regions: Map]   |
|  [Accounting: PulseTelemetryBlock]                    [ReclaimHook: Ptr]      |
+-------------------------------------------------------------------------------+
                 |                                      |
                 v                                      v
+----------------------------------+   +----------------------------------+
|  EXECUTION FILAMENT 0 (Worker)   |   |  EXECUTION FILAMENT 1 (IO Wait)  |
|  - Filament ID: u64              |   |  - Filament ID: u64              |
|  - Stack Pointer (RSP): usize    |   |  - Stack Pointer (RSP): usize    |
|  - Instruction Pointer: usize    |   |  - Instruction Pointer: usize    |
|  - Register State: NexusCpuFrame |   |  - Register State: NexusCpuFrame |
|  - Sched State: FilamentState    |   |  - Sched State: FilamentState    |
|  - Priority Tier: FlowPriority   |   |  - Priority Tier: FlowPriority   |
|  - Kernel Stack: 16 KiB Guarded  |   |  - Kernel Stack: 16 KiB Guarded  |
+----------------------------------+   +----------------------------------+
```

### 1.1 The Task Vessel (`NexusVessel`)
A Task Vessel is an isolated resource envelope. It holds:
- The private 4-level x86-64 page table root (`CR3` value).
- A private **Capability Table** containing unforgeable tokens authorized by **SECURA**.
- The bounded resource allocation quota enforced by **RAE-X**.
- The telemetry accounting records monitored by **PULSE**.
- A Vessel does **not** execute instructions directly; it serves solely as the security and address-space domain for its child filaments.

### 1.2 The Execution Filament (`NexusFilament`)
An Execution Filament is the fundamental schedulable unit of CPU execution. It holds:
- Hardware execution context (general purpose registers, stack pointer, instruction pointer, RFLAGS).
- A 16 KiB dedicated kernel stack flanked by physical guard pages to catch stack overflows.
- Scheduling priority, quantum allotment, and CPU affinity mask.
- A back-reference to its enclosing Task Vessel.

---

## 2. FILAMENT STATE TRANSITION MODEL

The execution state of a Filament follows a deterministic finite state machine managed jointly by **NEXUS** and **Q-FLOW**:

```text
            +-------------------+
            |      DORMANT      |
            +-------------------+
                      | (activate)
                      v
            +-------------------+
            |       READY       |<----------------------+
            +-------------------+                       |
                      | (dispatch)                      | (yield/preempt)
                      v                                 |
            +-------------------+                       |
            |    DISPATCHED     |-----------------------+
            +-------------------+
                      |
                      | (block on event/io/timer)
                      v
            +-------------------+
            |      BLOCKED      |
            +-------------------+
                      | (event unblocked)
                      v
                 [ -> READY ]
```

- **`DORMANT`:** Allocated in memory with initialized stack and registers, but not yet linked into scheduler runqueues.
- **`READY`:** Linked into the active priority queue of **Q-FLOW**, waiting for CPU allocation.
- **`DISPATCHED`:** Running actively on a physical CPU core.
- **`BLOCKED(WaitReason)`:** Removed from CPU execution while awaiting an I/O completion, a mailbox message, or a TIME-X timer deadline.
- **`TERMINATED`:** Finished execution or killed by AEGIS fault containment; awaits reclamation by **RECLAIM**.

---

## 3. CANONICAL VIRTUAL ADDRESS SPACE PARTITIONING

ETERNITY-X partitions the 64-bit 48-bit canonical virtual address space into isolated zones:

```text
0x0000_0000_0000_0000 - 0x0000_0000_003F_FFFF : Null Guard Zone (Unmapped 4 MiB)
0x0000_0000_0040_0000 - 0x0000_7FFF_FFFF_FFFF : User Address Domain (Private per Vessel)
0x0000_8000_0000_0000 - 0xFFFF_7FFF_FFFF_FFFF : Non-Canonical Architectural Hole
0xFFFF_8000_0000_0000 - 0xFFFF_80FF_FFFF_FFFF : Kernel Engine Resident Space (Class A/B)
0xFFFF_9000_0000_0000 - 0xFFFF_9FFF_FFFF_FFFF : Physical Frame Direct Map (PhysMap)
0xFFFF_A000_0000_0000 - 0xFFFF_AFFF_FFFF_FFFF : Dynamic Kernel Heap Pool
0xFFFF_FFFF_8000_0000 - 0xFFFF_FFFF_FFFF_FFFF : Micro-Core Text & Hardware Gateway
```

1. **Null Guard Zone:** The bottom 4 MiB is permanently unmapped. Any null or low pointer dereference immediately raises an unrecoverable Page Fault trapped by **AEGIS**.
2. **User Address Domain:** Private code, stack, and heap for the application. Completely isolated from other Task Vessels.
3. **Higher-Half Kernel Space:** Mapped identically across all Task Vessels using the supervisor bit (`User/Supervisor = 0`). Ring 3 user code cannot read, write, or execute this space under hardware enforcement.

---

## 4. CONTEXT SWITCH INTERFACE & ATOMIC STATE SAVE

When **Q-FLOW** initiates a context switch from Filament $A$ to Filament $B$:
1. General-purpose registers are pushed onto Filament $A$'s kernel stack.
2. Filament $A$'s current stack pointer (`RSP`) is stored into its control block.
3. If Filament $B$ belongs to a different Task Vessel, the `CR3` register is reloaded with Filament $B$'s page table root, invalidating the non-global TLB entries.
4. Filament $B$'s kernel stack pointer is loaded into `RSP`.
5. Filament $B$'s general-purpose registers are popped, and execution resumes via `sysretq` or `iretq`.
