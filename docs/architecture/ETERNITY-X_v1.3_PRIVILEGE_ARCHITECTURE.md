# ABANTO OS — ETERNITY-X v1.3 PRIVILEGE ARCHITECTURE
## Hardware Isolation, GDT Descriptors & Task State Segment Specification

**Document Version:** 1.0.0-PRIV  
**Milestone:** v1.3  
**Architecture:** x86-64  
**Status:** Authoritative Privilege Architecture Specification  

---

## 1. SEGMENT DESCRIPTORS & GDT LAYOUT

In 64-bit mode (long mode), segmentation is largely disabled for base/limit addressing, but code and data segment descriptors remain authoritative for CPU Current Privilege Level (`CPL = CS & 3`), default operand sizes, and hardware transition gates.

### 1.1 GDT Entry Structure
```text
Offset  Selector  DPL  Description
0x00    0x00      0    Null Descriptor
0x08    0x08      0    Kernel Code 64-bit (R-X, Non-conforming, Long Mode)
0x10    0x10      0    Kernel Data 64-bit (R-W, Present)
0x18    0x1B      3    User Data 64-bit (R-W, DPL=3)
0x20    0x23      3    User Code 64-bit (R-X, DPL=3, Long Mode)
0x28    0x28      0    Task State Segment (TSS) Low 8 Bytes (Type = 0x9 Available TSS)
0x30    --        0    Task State Segment (TSS) High 8 Bytes (Base [63:32])
```

### 1.2 Descriptor Bitmasks
- **Kernel Code (0x08):** `0x00AF_9A00_0000_FFFF` (Present, DPL=0, Code, Readable, 64-bit Long Mode).
- **Kernel Data (0x10):** `0x00CF_9200_0000_FFFF` (Present, DPL=0, Data, Writable).
- **User Data (0x18 | 3 = 0x1B):** `0x00CF_F200_0000_FFFF` (Present, DPL=3, Data, Writable).
- **User Code (0x20 | 3 = 0x23):** `0x00AF_FA00_0000_FFFF` (Present, DPL=3, Code, Readable, 64-bit Long Mode).
- **TSS Descriptor (0x28):** 16-byte descriptor with Type = `0x9` (Available 64-bit TSS), Limit = `103`, Base = address of `TaskStateSegment`.

---

## 2. TASK STATE SEGMENT (TSS) SPECIFICATION

The 64-bit TSS occupies 104 bytes and defines the privileged stack pointer `RSP0` loaded upon Ring 3 -> Ring 0 transitions:

```rust
#[repr(C, packed)]
pub struct TaskStateSegment {
    pub reserved0: u32,
    pub rsp0: u64,           // Ring 0 stack pointer
    pub rsp1: u64,
    pub rsp2: u64,
    pub reserved1: u64,
    pub ist: [u64; 7],       // Interrupt Stack Table
    pub reserved2: u64,
    pub reserved3: u16,
    pub iomap_base: u16,     // I/O Map base address
}
```

When an interrupt, exception, or system call occurs while the CPU is executing at CPL=3, the CPU automatically loads `RSP` from `TSS.rsp0`, guaranteeing that kernel handlers execute on a clean, valid kernel stack.

---

## 3. RING 3 ENTRY VIA IRETQ

Transition from Ring 0 to Ring 3 is executed by placing a synthetic 5-quadword frame onto the current kernel stack and executing `iretq`:

```text
High Address
+-----------------------+
| User SS (0x1B)        | [RSP + 32]
+-----------------------+
| User RSP              | [RSP + 24] (Top of 16 KiB user stack)
+-----------------------+
| User RFLAGS (0x202)   | [RSP + 16] (IF=1, Reserved bit 1=1)
+-----------------------+
| User CS (0x23)        | [RSP + 8]  (RPL=3, DPL=3)
+-----------------------+
| User RIP              | [RSP + 0]  (User entry function pointer)
+-----------------------+
Low Address (current RSP)
```

Upon `iretq`:
1. CPU loads `CS` with `0x23` -> sets `CPL = 3`.
2. CPU loads `SS` with `0x1B` -> sets `SS.DPL = 3`.
3. CPU loads `RIP` and `RSP`.
4. Execution begins in genuine Ring 3 user mode.
