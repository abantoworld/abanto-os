# ABANTO OS — ETERNITY-X SUBSYSTEM & ENGINE MODEL

**Document Version:** 1.0.0-ORIGINAL  
**Kernel:** ETERNITY-X  
**Architecture:** Original Modular Hybrid Kernel  
**Status:** Subsystem Catalog & Communication Specification  

---

## 1. SUBSYSTEM CLASSIFICATION MATRIX

Subsystems in ETERNITY-X are strictly categorized into four operational tiers according to their privilege level, execution environment, and failure blast radius:

| Subsystem Class | Execution Environment | Privilege Level | Dynamic Unload / Replace | Failure Containment |
| :--- | :--- | :--- | :--- | :--- |
| **Class A (Core Resident)** | Kernel Address Space | Ring 0 (Supervisor) | Permanent (Resident from boot to shutdown) | Critical; handled by AEGIS Controlled Panic |
| **Class B (Trusted Extension)** | Kernel Address Space | Ring 0 (Supervisor) | Quiescent Replace Only | High; bounded to engine state rollback |
| **Class C (Isolated Service)** | Dedicated Virtual Address Space | Ring 3 (User-Space Domain) | Hot Restart & Dynamic Replace Supported | Complete; isolated process crash containment |
| **Class D (Application Plugin)** | Application Address Space | Ring 3 (User Task) | Dynamic Unload via Task API | Complete; standard task cleanup |

---

## 2. THE 14 CORE ENGINES + STORAGE ENGINES CATALOG

```text
+-------------------------------------------------------------------------------+
|                       ETERNITY-X ENGINE FEDERATION                            |
+-------------------+-------------------+-------------------+-------------------+
|  EON [Class A]    |  MEM-X [Class A]  | ZERO-LOCK [Class A| TIME-X [Class A]  |
|  Orchestration    |  Memory Ownership |  Synchronization  |  Precision Clock  |
+-------------------+-------------------+-------------------+-------------------+
|  Q-FLOW [Class A] |  NEXUS [Class A]  |  AEGIS [Class A]  |  SECURA [Class A] |
|  Adaptive Sched   |  Task Execution   | Fault Containment | Capability Tokens |
+-------------------+-------------------+-------------------+-------------------+
|  PULSE [Class B]  | RECLAIM [Class A] | VECTRA [Class B]  | CORE-MAP [Class A]|
| Resource Account  | Resource Cleanup  | Parallel Workload |  HAL & Discovery  |
+-------------------+-------------------+-------------------+-------------------+
|  EVOLVE [Class C] |  OMNIS [Class C]  | NUSC-24 [Class A] | WAVE-X24 [Class A]|
|  Policy Tuning    |  Cost Estimation  | Storage Core 512B | Extent Allocator  |
+-------------------+-------------------+-------------------+-------------------+
```

### 1. EON — Engine Orchestration Nexus (Class A)
- **Role:** Central coordination authority for kernel bootstrapping, subsystem lifecycle state transitions, and dependency graph validation.
- **Invariants:** Cycle-free dependency DAG; reverse-order resource deallocation on initialization failure.

### 2. MEM-X — Memory Ownership Engine (Class A)
- **Role:** Physical memory frame tracking (PMM), 4-level x86-64 page table management (VMM), non-overlapping kernel heap pools, and guard page insertion.
- **Invariants:** Enforces strict 32,768 KiB aggregate RAM quota for kernel engines; zero unmapped page fault escapes.

### 3. ZERO-LOCK — Hierarchical Synchronization Engine (Class A)
- **Role:** Deadlock-free synchronization primitives including Ticket Spinlocks, Ticket RwLocks, and bounded Wait-Queue Sleepers.
- **Invariants:** Monotonically increasing lock order tiers (`0 = HW_IRQ < 1 = MEM < 2 = SCHED < 3 = FS < 4 = USER`); acquire-out-of-order triggers immediate debug assertion.

### 4. TIME-X — Monotonic Clock & Precision Timing Engine (Class A)
- **Role:** Hardware timer calibration (PIT, APIC, HPET), monotonic nanosecond timestamping, and high-precision event queue management.
- **Invariants:** Monotonically non-decreasing time readings; zero integer rollover for $1.26 \times 10^{19}$ nanoseconds (>400 years).

### 5. Q-FLOW — Flow-Based Preemptive Scheduler (Class A)
- **Role:** Task execution ordering, priority queue management, fair CPU-share distribution, and context switching.
- **Invariants:** Starvation-free execution via dynamic epoch promotions; bounded maximum context switch latency.

### 6. NEXUS — Execution & Address Space Manager (Class A/B)
- **Role:** Task Vessels, thread control blocks, address space bindings, syscall multiplexing, and native ELF loading.
- **Invariants:** Strict Ring 0 / Ring 3 privilege boundary; zero register state leakage across context switches.

### 7. AEGIS — Multi-Tier Fault Containment Engine (Class A)
- **Role:** CPU exception trapping (div-by-zero, page fault, GPF), application fault isolation, and controlled kernel panic reporting.
- **Invariants:** Traps Ring 3 crashes without panic; guarantees register state capture to COM1 before halting on supervisor invariant breach.

### 8. SECURA — Capability & Permission Authority (Class A)
- **Role:** Cryptographic token generation, validation, right-mask attenuation, and revocation.
- **Invariants:** Unforgeable 128-bit tokens; resource access denied if capability mask lacks required permission bits.

### 9. PULSE — Subsystem Telemetry & Resource Accounting (Class B)
- **Role:** Continuous tracking of per-task CPU ticks, memory high-water marks, syscall invocation counts, and I/O byte volumes.
- **Invariants:** Zero-overhead counting paths using atomic saturating increments.

### 10. RECLAIM — Quiescent Resource Cleanup Engine (Class A)
- **Role:** Deterministic teardown of abandoned task vessels, unmapping of user pages, closing of capability handles, and quiescent memory reclamation.
- **Invariants:** All allocated resources traced to a root handle; orphaned allocations reclaimed within 1 scheduler epoch.

### 11. VECTRA — Parallel Coordination & Multicore Engine (Class B)
- **Role:** Multi-core SMP startup, per-CPU work queue distribution, inter-processor interrupt (IPI) dispatch, and CPU affinity routing.
- **Invariants:** Per-CPU caches aligned to 64-byte cache lines; zero cross-CPU false sharing.

### 12. CORE-MAP — Hardware Abstraction Layer (Class A)
- **Role:** CPUID discovery, legacy/APIC interrupt controller mapping, physical port I/O isolation, and ACPI table parsing.
- **Invariants:** Encapsulates raw CPU instructions (`in`, `out`, `cli`, `sti`, `invlpg`, `wrmsr`) behind safe, documented Rust interfaces.

### 13. EVOLVE — Adaptive Policy Engine (Class C)
- **Role:** Safe, telemetry-driven scheduler and cache policy parameter adjustment within bounded, immutable ranges.
- **Invariants:** Self-modifying kernel code is strictly prohibited; updates are restricted to bounded numeric parameters.

### 14. OMNIS — Resource Cost Estimator (Class C)
- **Role:** Empirical memory and CPU time estimation for scheduled batch tasks based on historical profile hashes.
- **Invariants:** Mispredictions never degrade correctness or violate fairness bounds.

### 15. NUSC-24 — Native Unified Storage Core (Class A)
- **Role:** Zero-copy 512-byte block sector dispatcher interfacing with physical block devices (VirtIO-Blk, ATA).
- **Invariants:** Sector I/O operations boundary-checked against volume descriptor limits.

### 16. WAVE-X24 — Ultima Extent Allocator (Class A)
- **Role:** Continuous, coalescing free-extent allocation for AbantoFS partitions strictly above LBA 32,768.
- **Invariants:** Zero on-disk fragmentation; bit-vector allocation bitmaps validated via CRC32.

---

## 3. INTER-SUBSYSTEM COMMUNICATION PROTOCOL

Communication across ETERNITY-X subsystems occurs through two strictly regulated pathways:

### Pathway 1: Direct In-Memory Functional Bindings (Class A <-> Class A/B)
- Subsystems within supervisor mode invoke documented Rust traits with explicit error handling (`Result<T, EternityError>`).
- Direct pointer sharing of mutable internal state across subsystem boundaries is strictly prohibited. State transitions must occur via trait method contracts.

### Pathway 2: Capability-Gated Message Rings (Kernel <-> Class C / Ring 3)
- Subsystems communicating across address space boundaries utilize **Abanto Mailboxes**.
- A mailbox consists of a circular ring buffer mapped into both address spaces via read-only / write-only page permissions, accompanied by an event notification door-bell mediated by **NEXUS**.
