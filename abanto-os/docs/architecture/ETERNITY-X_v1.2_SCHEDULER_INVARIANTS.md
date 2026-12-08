# ABANTO OS — ETERNITY-X v1.2 SCHEDULER INVARIANTS & DUAL-EPOCH MECHANICS

**Document Version:** 1.0.0-INVARIANTS  
**Milestone:** v1.2  
**Subsystem:** Q-FLOW (Class A Scheduler)  
**Status:** Authoritative Mathematical Invariants & Verification Rules  

---

## 1. QUEUE MEMBERSHIP INVARIANTS

### Invariant 1: Singular Queue Residence
At any point in time $t$, an execution filament $F$ must satisfy:
$$F.\text{sched\_queue\_id} \in \{0, 1, 2\}$$
- `0`: None (Filament is running on a CPU core, blocked on I/O, or dormant/terminated).
- `1`: Active Epoch Queue.
- `2`: Exhausted Epoch Queue.

**Assertion:** Attempting to insert a filament into any queue when $F.\text{sched\_queue\_id} \neq 0$ is an architectural violation that triggers an immediate kernel diagnostic panic (`ERR_DOUBLE_QUEUE_INSERTION`).

### Invariant 2: State-Queue Consistency
- If $F.\text{state} == \text{Running}$, then $F.\text{sched\_queue\_id} == 0$.
- If $F.\text{state} == \text{Runnable}$, then $F.\text{sched\_queue\_id} \in \{1, 2\}$.
- If $F.\text{state} \in \{\text{Blocked}, \text{Dormant}, \text{Terminated}\}$, then $F.\text{sched\_queue\_id} == 0$.

---

## 2. QUANTUM BOUNDEDNESS & EPOCH SWAPPING

### Invariant 3: Strict Quantum Consumption
During active epoch $E$, a filament $F_k$ of priority tier $P_k$ consumes discrete timer-tick quantum slices:
$$Q(F_k) \in [1, Q_{\max}(P_k)]$$
When $F_k.\text{quantum\_remaining} \to 0$, $F_k$ is demoted to the **Exhausted Epoch Queue** (`sched_queue_id = 2`).

### Invariant 4: Epoch Swap Monotonicity
The atomic swap between the Active Queue and the Exhausted Queue occurs if and only if:
$$\sum_{i=0}^{4} |\text{ActiveQueue}[i]| = 0$$
When the swap occurs:
1. Pointers to Active and Exhausted queues are exchanged in $O(1)$ constant time.
2. Every filament in the newly activated queue has its quantum replenished to its nominal budget:
   $$F.\text{quantum\_remaining} = Q_{\max}(F.\text{priority})$$
   $$F.\text{sched\_queue\_id} = 1$$
3. The epoch counter is monotonically incremented: $\text{Epoch} \leftarrow \text{Epoch} + 1$.

---

## 3. IDLE FILAMENT & DEADLOCK IMMUNITY

### Invariant 5: Idle Fallback Safety
If both Active and Exhausted queues are empty (all application filaments are blocked or terminated), the scheduler selects the dedicated **Idle Filament** (Filament 0). The Idle Filament executes a safe CPU low-power wait instruction (`hlt`) until the next hardware interrupt (Timer IRQ0 or I/O) arrives.

### Invariant 6: Zero Allocation in Dispatch Path
Neither `qflow_schedule()` nor `eternity_switch_context()` may allocate physical frames from PMM or dynamic blocks from the kernel heap. All runqueues operate over static pre-allocated ring buffers.
