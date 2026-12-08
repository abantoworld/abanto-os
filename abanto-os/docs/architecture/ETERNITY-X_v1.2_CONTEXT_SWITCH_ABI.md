# ABANTO OS — ETERNITY-X v1.2 HARDWARE CONTEXT SWITCH ABI

**Document Version:** 1.0.0-ABI  
**Milestone:** v1.2  
**Subsystem:** NEXUS / CORE-MAP  
**Architecture:** x86-64  
**Status:** Authoritative Hardware Context Switch Specification  

---

## 1. SOVEREIGN REGISTER PRESERVATION CONTRACT

ETERNITY-X implements a minimal, low-overhead hardware context switch specifically designed for kernel execution filaments under the System V AMD64 ABI.

### 1.1 Register Classification
- **Callee-Saved Registers (Preserved across switch):**  
  `RBX`, `RBP`, `R12`, `R13`, `R14`, `R15`, and the arithmetic/interrupt flags in `RFLAGS`.
- **Caller-Saved / Scratch Registers (Handled by standard Rust function call boundaries):**  
  `RAX`, `RCX`, `RDX`, `RSI`, `RDI`, `R8`, `R9`, `R10`, `R11`.
- **Instruction Pointer:**  
  Pushed automatically by the `call` instruction or synthetic initialization frame.

---

## 2. MEMORY STACK FRAME LAYOUT

When a filament is suspended or newly initialized, its kernel stack frame conforms to the exact 64-byte layout:

```text
High Address
+------------------------------------------+  <- Initial 16-byte aligned stack top
| Entry Function Pointer (RIP)             |  (+56 bytes) [Popped by 'retq']
+------------------------------------------+
| Saved RFLAGS (e.g. 0x00000202)           |  (+48 bytes) [Popped by 'popfq']
+------------------------------------------+
| Saved RBP (Base Pointer)                 |  (+40 bytes) [Popped by 'popq %rbp']
+------------------------------------------+
| Saved RBX                                |  (+32 bytes) [Popped by 'popq %rbx']
+------------------------------------------+
| Saved R12                                |  (+24 bytes) [Popped by 'popq %r12']
+------------------------------------------+
| Saved R13                                |  (+16 bytes) [Popped by 'popq %r13']
+------------------------------------------+
| Saved R14                                |  (+8 bytes)  [Popped by 'popq %r14']
+------------------------------------------+
| Saved R15                                |  (+0 bytes)  [Popped by 'popq %r15']
+------------------------------------------+  <- Current saved_sp
Low Address
```

---

## 3. ASSEMBLY IMPLEMENTATION CONTRACT

```assembly
.code64
.intel_syntax noprefix
.global eternity_switch_context

# Function prototype:
# void eternity_switch_context(usize *prev_sp, usize next_sp);
# Input:
#   RDI = prev_sp (pointer to save current RSP)
#   RSI = next_sp (target RSP to load)

eternity_switch_context:
    # 1. Save callee-saved registers on current stack
    pushfq
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15

    # 2. Store current RSP into *prev_sp
    mov [rdi], rsp

    # 3. Load target RSP from next_sp
    mov rsp, rsi

    # 4. Restore callee-saved registers from new stack
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp
    popfq

    # 5. Return to new filament's saved RIP
    ret
```

---

## 4. SYNTHETIC FILAMENT INITIALIZATION

To spawn a new filament $F$:
1. A 16 KiB physical stack buffer is allocated with 16-byte alignment.
2. The stack pointer is set to $(stack\_base + stack\_size - 64)$.
3. The entry function pointer is written at $(stack\_base + stack\_size - 8)$.
4. `RFLAGS` is set to `0x00000202` (Interrupt Flag enabled).
5. Registers `R15`, `R14`, `R13`, `R12`, `RBX`, `RBP` are initialized to `0`.
6. `F.saved_sp` is set to $(stack\_base + stack\_size - 64)$.

When the scheduler executes `eternity_switch_context(&mut current.saved_sp, F.saved_sp)`, the CPU pops the zeroes, pops the flags, and executes `retq`, directly entering the filament's entry function.
