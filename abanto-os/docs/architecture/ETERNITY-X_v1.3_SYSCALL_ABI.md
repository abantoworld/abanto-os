# ABANTO OS — ETERNITY-X v1.3 SYSCALL ABI
## Fast System Call Interface, Register Conventions & Pointer Validation

**Document Version:** 1.0.0-ABI  
**Milestone:** v1.3  
**Architecture:** x86-64  
**Status:** Authoritative Syscall Specification  

---

## 1. REGISTER CALLING CONVENTIONS

ETERNITY-X implements a fast native syscall interface conforming to the AMD64 architecture:

| Register | Usage in Syscall Request | Usage in Syscall Return |
| :--- | :--- | :--- |
| **RAX** | Syscall Number | Return Code / Result |
| **RDI** | Argument 1 | Preserved / Output Arg 1 |
| **RSI** | Argument 2 | Preserved / Output Arg 2 |
| **RDX** | Argument 3 | Preserved / Output Arg 3 |
| **R10** | Argument 4 (substitutes RCX) | Preserved |
| **R8** | Argument 5 | Preserved |
| **R9** | Argument 6 | Preserved |
| **RCX** | Saved User RIP (overwritten by CPU) | Restored to User RIP |
| **R11** | Saved User RFLAGS (overwritten by CPU) | Restored to User RFLAGS |

---

## 2. SYSTEM CALL INVENTORY

| Number | Identifier | Description | Required Rights |
| :---: | :--- | :--- | :---: |
| **0** | `SYS_TERMINATE` | Terminate user filament and return to kernel | None |
| **1** | `SYS_PRINT` | Print user string buffer to serial/console | `RIGHT_WRITE` |
| **2** | `SYS_GET_PID` | Query current Vessel and Filament ID | `RIGHT_READ` |
| **3** | `SYS_YIELD` | Relinquish remainder of execution quantum | None |
| **4** | `SYS_CAP_VALIDATE` | Validate and inspect SECURA capability token | `RIGHT_READ` |
| **5** | `SYS_SECURE_OP` | Execute capability-gated privileged action | `RIGHT_EXEC` |

---

## 3. USER POINTER VALIDATION POLICY

Before accessing any user-supplied pointer in Ring 0:
1. **Canonical Address Check:** The pointer must be canonical: `ptr < 0x0000_7FFF_FFFF_FFFF`.
2. **Kernel Space Boundary:** Pointers into kernel space (`ptr >= 0x0010_0000` for physical kernel, or `ptr >= 0xFFFF_8000_0000_0000`) are rejected immediately with `ERR_INVALID_POINTER (-2)`.
3. **Buffer Length Overflow:** `ptr.checked_add(len)` must not wrap around or cross into kernel memory.

---

## 4. ERROR RETURN CODES

- `0`: Success (`SYS_SUCCESS`).
- `-1`: Invalid Syscall Number (`ERR_INVALID_SYSCALL`).
- `-2`: Invalid / Kernel Pointer Violation (`ERR_INVALID_POINTER`).
- `-3`: SECURA Capability Verification Failed (`ERR_CAP_DENIED`).
- `-4`: Invalid Buffer Size / Alignment (`ERR_INVALID_BUFFER`).
