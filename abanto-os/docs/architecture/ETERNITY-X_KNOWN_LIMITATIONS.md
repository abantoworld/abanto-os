# ABANTO OS — ETERNITY-X KNOWN LIMITATIONS & TECHNICAL DEBT AUDIT

**Document Version:** 1.0.0-AUDIT  
**Operating System:** ABANTO OS  
**Kernel:** ETERNITY-X (v1.1 Hardened State)  
**Status:** Authoritative Technical Limitations & Engineering Roadmap  

---

## 1. PURPOSE & ENGINEERING INTEGRITY

In strict accordance with the Master Engineering Directive, this document records the known limitations, unverified edge cases, and incomplete hardware integrations in the current ETERNITY-X codebase.

No feature is represented as fully operational unless verified through compilable source code and runtime testing.

---

## 2. SUBSYSTEM-BY-SUBSYSTEM LIMITATIONS

### 1. BIOS Bootloader & Stage 2 Transition
- **Current State:** `bootloader/bios/stage1.s` executes in 16-bit real mode, reads 32 sectors from the boot drive via BIOS INT 13h (AH=0x02) into segment `0x1000:0000`, and long-jumps to transfer control.
- **Limitation:** A full Stage 2 loader transitioning from Real Mode $\to$ 32-bit Protected Mode (A20 gate, temporary GDT) $\to$ 64-bit Long Mode (PAE, EFER.LME, CR0.PG) with an in-memory 64-bit ELF header parser is needed to load kernel images exceeding physical conventional memory limits on diverse hardware.
- **Remediation Plan:** Implement Stage 2 loader in Milestone v1.2 before activating userland binaries.

### 2. Physical Memory Map Ingestion (PMM)
- **Current State:** PMM initializes with frame counts calibrated to standard QEMU VM sizes (65,536 frames for 256 MiB).
- **Limitation:** Does not yet ingest arbitrary physical address ranges from BIOS INT 15h, AX=0xE820 or UEFI `GetMemoryMap()` tables at runtime.
- **Remediation Plan:** Add native E820 memory map parser in `kernel/src/boot.rs` to ingest memory descriptors directly from bootloader handoff registers.

### 3. Virtual Memory Manager (VMM) & User Space CR3
- **Current State:** `kernel/src/memory/vmm.rs` provides 4-level paging definitions and identity mapping stubs.
- **Limitation:** Dynamic per-vessel page table allocation, user-space virtual memory mapping (`sys_mem_map`), and dynamic `CR3` register reloading during thread context switches are not yet bound to active userland processes.
- **Remediation Plan:** Implement full page-table walking and physical frame allocation in `vmm.rs` during Milestone v1.2.

### 4. Kernel Heap Allocator (`#[global_allocator]`)
- **Current State:** Safe 1 MiB heap memory pool defined at `0x200000` with boundary and underflow tags.
- **Limitation:** Does not yet register a formal `#[global_allocator]` implementing `core::alloc::GlobalAlloc`, meaning dynamic Rust heap structures (`Box`, `Vec`, `String`) cannot yet be instantiated in `#![no_std]` kernel modules without local buffers.
- **Remediation Plan:** Wire `HeapBlockHeader` free-list allocator to `GlobalAlloc` in `kernel/src/memory/heap.rs`.

### 5. Interrupt Controllers (PIC vs APIC)
- **Current State:** Master and Slave 8259 PIC controllers are remapped to interrupt vectors 32 and 40, with Timer IRQ0 unmasked.
- **Limitation:** The 8259 PIC is a legacy architecture limited to single-core interrupt delivery. Modern multi-core execution (SMP) requires Local APIC, I/O APIC, and MSI/MSI-X message-signaled interrupts.
- **Remediation Plan:** Implement Local APIC and I/O APIC driver in `kernel/src/arch.rs` during Stage 8 (SMP & Multicore).

### 6. Scheduler Context Switching (Q-FLOW & NEXUS)
- **Current State:** Dual-Epoch priority flow architecture is mathematically specified; static initialization stub runs on boot.
- **Limitation:** Hardware context-switch assembly routines (`pushq %rax ... movq %rsp, ... sysretq`) and per-CPU runqueues are not yet active in QEMU execution. The kernel currently executes on its bootstrap stack in a single-threaded idle loop.
- **Remediation Plan:** Milestone v1.2 will implement the context switch assembly, `NexusVessel` structures, and Q-FLOW active/exhausted queue structures.

### 7. AbantoFS Block Device Runtime Mounting
- **Current State:** `abantoafs/` contains a comprehensive implementation of AFS-ULTIMA with 13 passing unit/integration tests, RS(512,480) erasure healing, ChaCha20 encryption, and VirtIO-Blk drivers. The boot kernel actively checks storage magic (`0xAF240001`).
- **Limitation:** The running kernel in `abanto-os` does not yet mount the raw disk image partitions at runtime via an active filesystem VFS namespace.
- **Remediation Plan:** Connect `abantoafs` VFS driver to the kernel's block storage layer in Stage 5.
