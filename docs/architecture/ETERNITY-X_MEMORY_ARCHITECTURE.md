# ABANTO OS — ETERNITY-X MEM-X MEMORY ARCHITECTURE

**Document Version:** 1.0.0-ORIGINAL  
**Kernel Subsystem:** MEM-X (Class A Memory Ownership Engine)  
**Architecture:** Original Modular Hybrid Kernel  
**Status:** Memory Ownership, Paging & Allocator Specification  

---

## 1. SOVEREIGN MEMORY DESIGN PRINCIPLES

Memory management in ETERNITY-X is governed by three non-negotiable architectural mandates:

1. **Explicit Spatial Ownership:** Every physical frame has a known, singular owner (a Task Vessel, a Kernel Subsystem, or the Free Frame Pool). Untracked or orphaned memory is prohibited.
2. **Strict $W \oplus X$ (Write-XOR-Execute) Policy:** No virtual memory page may ever be simultaneously writable and executable.
   - Code Pages: Read-Only + Executable (`RW=0, NX=0`).
   - Data & Heap Pages: Read/Write + No-Execute (`RW=1, NX=1`).
   - Guard Pages: Completely Unmapped (`P=0`).
3. **Bounded Kernel Allocation:** Kernel engines operate under an aggregate ceiling of 32,768 KiB (32.00 MiB) enforced by **RAE-X**.

---

## 2. PHYSICAL MEMORY MANAGER (PMM)

The Physical Memory Manager tracks raw 4096-byte hardware page frames using a continuous bit-vector bitmap initialized from the BIOS/UEFI physical memory map:

```text
+-------------------------------------------------------------------------------+
|                       PHYSICAL MEMORY BITMAP ALLOCATOR                        |
|                                                                               |
|  [Frame 0..255: Low 1MB Reserved (BIOS, IVT, BDA, VGA, Bootloader)]  -> Marked |
|  [Frame 256..N: Kernel ELF Image & Static Page Tables]               -> Marked |
|  [Frame N..M: Free Usable RAM (Dynamically Allocated in 4KiB Chunks)] -> Free   |
|  [Frame M..P: ACPI NVS & Device MMIO Ranges]                         -> Marked |
+-------------------------------------------------------------------------------+
```

### 2.1 Frame Allocation & Free Algorithms
- **`allocate_frame() -> Option<PhysAddr>`:** Scans the bitmap for the first clear bit, marks it occupied (`1`), decrements the free frame count, and returns the physical base address ($frame\_index \times 4096$).
- **`free_frame(PhysAddr)`:** Validates that the frame lies within available physical RAM bounds, clears the bit (`0`), and increments the free frame counter. Double-free attempts trigger an immediate diagnostic alert through **AEGIS**.

---

## 3. VIRTUAL MEMORY MANAGER (VMM) & 4-LEVEL PAGING

ETERNITY-X implements native x86-64 long mode four-level paging:

```text
Virtual Address (48-bit canonical):
+------------+------------+------------+------------+----------------+
| PML4 Index | PDPT Index |  PD Index  |  PT Index  | Physical Offset|
|  (9 bits)  |  (9 bits)  |  (9 bits)  |  (9 bits)  |   (12 bits)    |
+------------+------------+------------+------------+----------------+
  Bits 47-39   Bits 38-30   Bits 29-21   Bits 20-12     Bits 11-0
```

### 3.1 Entry Flags
Every entry across PML4, PDPT, PD, and PT tables follows the architectural bit layout:
- **Bit 0 (P):** Present (1 = mapped, 0 = unmapped / fault).
- **Bit 1 (RW):** Read/Write (0 = read-only, 1 = read/write).
- **Bit 2 (US):** User/Supervisor (0 = Ring 0 only, 1 = Ring 3 accessible).
- **Bit 3 (PWT):** Page-level write-through.
- **Bit 4 (PCD):** Page-level cache disable (set for MMIO device registers).
- **Bit 7 (PS):** Page size (0 for 4 KiB pages).
- **Bit 8 (G):** Global page (retained in TLB across CR3 reloads; used for kernel text).
- **Bit 63 (NX):** No-Execute (prevents instruction fetch from stack or data buffers).

### 3.2 Page Mapping Algorithm
When mapping virtual page $V$ to physical frame $P$ with flags $F$:
1. Extract indices: $pml4\_idx$, $pdpt\_idx$, $pd\_idx$, $pt\_idx$.
2. Traverse from active PML4 root; if intermediate tables do not exist, allocate new physical frames via PMM and zero-fill them.
3. Write target entry in PT: $(P \ \& \ \sim 0xFFF) \ | \ F \ | \ 0x1$.
4. Invalidate the translation lookaside buffer for address $V$ using `invlpg [V]`.

---

## 4. KERNEL HEAP ARCHITECTURE

The Kernel Heap operates independently from user-space memory pools:
- **Location:** Anchored in higher-half virtual memory starting at `0xFFFF_A000_0000_0000`.
- **Structure:** Free-list allocator with 16-byte alignment headers, block coalescing, and guard boundaries.
- **Header Structure:**
  ```rust
  #[repr(C, align(16))]
  pub struct HeapBlockHeader {
      pub magic: u32,       // 0xAB24_0002
      pub is_free: bool,    // Block allocation state
      pub size: usize,      // Payload byte length
      pub next: *mut HeapBlockHeader,
  }
  ```
- **Integrity Validation:** Every deallocation verifies the header magic tag to detect buffer underflows before returning the block to the free list.
