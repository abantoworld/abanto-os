# ABANTO OS — ETERNITY-X Q-FLOW SCHEDULER ARCHITECTURE

**Document Version:** 1.0.0-ORIGINAL  
**Kernel Subsystem:** Q-FLOW (Class A Adaptive Scheduler)  
**Architecture:** Original Modular Hybrid Kernel  
**Status:** Scheduling Architecture & Epoch Model Specification  

---

## 1. SOVEREIGN DESIGN: WHY NOT CFS OR ROUND-ROBIN?

The Linux Completely Fair Scheduler (CFS) relies on balancing a red-black tree indexed by virtual runtime (`vruntime`). While mathematically elegant, it incurs $O(\log N)$ tree manipulation overhead, relies on floating-point or complex fixed-point scaling tables, and produces jitter under high I/O burst workloads. Legacy Round-Robin schedulers suffer from priority inversion and severe interactive lag under heavy batch load.

**Q-FLOW** is designed around a **Bounded-Latency Dual-Epoch Flow Model**:
- Scheduling operations are strictly $O(1)$ constant time.
- Guarantees zero starvation through atomic **Epoch Swapping**.
- Prioritizes interactive fluidity while preserving compute throughput for background tasks.

---

## 2. THE DUAL-EPOCH QUEUE ARCHITECTURE

Each CPU core manages a pair of epoch queues: the **Active Epoch Queue** and the **Exhausted Epoch Queue**:

```text
+=============================================================================+
|                      Q-FLOW CORE SCHEDULING DISPATCHER                      |
+=============================================================================+

  [ ACTIVE EPOCH QUEUE ]                             [ EXHAUSTED EPOCH QUEUE ]
  +-------------------------------------+            +-----------------------+
  | Tier 0: Critical (Quantum = 1 ms)   |            |                       |
  | [Filament 101] -> [Filament 102]    |            |                       |
  +-------------------------------------+            +-----------------------+
  | Tier 1: Interactive (Quantum = 4 ms)|            |                       |
  | [Filament 204]                      |            |                       |
  +-------------------------------------+            +-----------------------+
  | Tier 2: System Svc (Quantum = 10 ms)|   Demote   | [Filament 301]        |
  | [Filament 302]                      | ---------> | [Filament 305]        |
  +-------------------------------------+ (on slice) +-----------------------+
  | Tier 3: Batch (Quantum = 20 ms)     |            | [Filament 401]        |
  | [Filament 402] -> [Filament 403]    |            | [Filament 409]        |
  +-------------------------------------+            +-----------------------+

                     ||
                     || (When Active Queue is completely empty)
                     \/
             [ ATOMIC EPOCH SWAP ]
             Active <-----> Exhausted
             (All filaments re-energized with fresh quantums)
```

### 2.1 The Dispatch Cycle
1. The scheduler selects the head of the highest non-empty priority tier in the **Active Epoch Queue**.
2. The filament runs until it yields voluntarily, blocks on an I/O event, or exhausts its time quantum slice.
3. If the quantum slice expires, the filament is moved to the **Exhausted Epoch Queue** for its tier.
4. When all tiers in the Active Queue become empty, an atomic pointer swap occurs: the Exhausted Queue becomes the Active Queue, and all filaments receive fresh time quanta.
5. Starvation is impossible because no newly arrived task can preempt the exhausted queue indefinitely without an Epoch Swap occurring.

---

## 3. PRIORITY TIERS & QUANTUM BUDGETS

Q-FLOW defines five discrete priority tiers, each tuned for specific execution characteristics:

| Priority Tier | Value | Time Quantum | Target Workload | Preemption Policy |
| :--- | :---: | :---: | :--- | :--- |
| **`CRITICAL_REALTIME`** | `0` | 1 ms | Hardware IRQ bottom-halves, audio renderers | Preempts all lower tiers immediately |
| **`INTERACTIVE`** | `1` | 4 ms | Window manager, UI event loops, keyboard/mouse | Preempts Tier 2 and Tier 3 |
| **`SYSTEM_SERVICE`** | `2` | 10 ms | AbantoFS storage flushers, network routing | Cooperative preemption within slice |
| **`STANDARD_BATCH`** | `3` | 20 ms | Numerical computation, compilers, rendering | Yields to higher tiers |
| **`IDLE_HARVEST`** | `4` | 50 ms | Bit-rot scrubbing (HAE-X), telemetry indexing | Runs only when all higher tiers are empty |

---

## 4. DYNAMIC PREEMPTION & TIME-X TIMER INTEGRATION

Q-FLOW is driven by high-precision periodic timer interrupts from **TIME-X**:
- On each timer tick (calibrated at 1000 Hz / 1 ms interval), the currently executing Filament's elapsed quantum is decremented.
- **PULSE** increments the task's accumulated CPU cycle counter using `RDTSC`.
- If the remaining quantum reaches zero, the interrupt handler sets the `NEEDS_RESCHED` flag.
- When exiting the interrupt context back to user mode or yielding, Q-FLOW performs the context switch.

---

## 5. ANTI-STARVATION EPOCH ELEVATION

To prevent low-priority batch filaments from experiencing starvation during continuous interactive load:
- If a filament remains in the runqueue without execution for longer than $\Delta T_{\text{starve}} = 100\text{ ms}$, **Q-FLOW** temporarily boosts its priority tier by $+1$.
- Once the filament receives a full quantum execution slice, it returns to its nominal priority tier.
