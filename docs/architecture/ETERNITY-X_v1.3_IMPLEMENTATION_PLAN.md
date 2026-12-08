# ABANTO OS — ETERNITY-X v1.3 IMPLEMENTATION PLAN
## Native User Mode, Ring 3 Isolation & Secure Syscall Architecture

**Document Version:** 1.0.0-PLAN  
**Milestone:** v1.3 (User Mode & Syscall Architecture)  
**Kernel:** ETERNITY-X  
**Operating System:** ABANTO OS  
**Status:** Approved & Executable Implementation Plan  

---

## 1. MILESTONE OBJECTIVES

Implement genuine, isolated x86_64 Ring 3 user-mode execution with a secure kernel entry/return mechanism, per-Vessel memory isolation, and SECURA capability validation.

### Acceptance Criteria
1. Full preservation of working v1.2 BIOS boot, 64 MiB raw disk image packaging, and AbantoFS v24 storage integrity.
2. Architecture-compliant 64-bit Global Descriptor Table (GDT) containing:
   - Kernel Code (0x08, DPL=0)
   - Kernel Data (0x10, DPL=0)
   - User Data (0x18 | 3 = 0x1B, DPL=3)
   - User Code (0x20 | 3 = 0x23, DPL=3)
   - Task State Segment (TSS, 0x28, 16-byte 64-bit descriptor with `RSP0` privilege stack).
3. Privilege domain transition mechanism (`iretq`) jumping from Ring 0 to Ring 3 with synthetic 5-quadword stack frame (`RIP, CS=0x23, RFLAGS=0x202, RSP, SS=0x1B`).
4. Native ETERNITY-X fast system call entry and return via `syscall`/`sysretq` and `int 0x80`.
5. SECURA capability token validation (generation checking, unforgeable cryptographic signature, rights attenuation, and revocation).
6. Execution of a real native Ring 3 user program demonstrating:
   - Verification of CPL == 3.
   - Successful execution of allowed syscalls with validated return codes.
   - Safe rejection of invalid syscall numbers (`ERR_INVALID_SYSCALL`).
   - Safe rejection of kernel pointers in user syscall arguments (`ERR_INVALID_POINTER`).
   - Safe rejection of unauthorized actions (`ERR_CAP_DENIED`).
   - Clean termination through `SYSCALL_TERMINATE`.
7. Zero compiler errors and zero compiler warnings across all targets.

---

## 2. PHASED EXECUTION ROADMAP

- **Phase 1: Privilege Architecture (GDT & TSS):**
  - Implement 64-bit GDT with DPL=0 and DPL=3 segments.
  - Implement 64-bit Task State Segment (TSS) with valid `RSP0`.
  - Load TSS using `ltr ax`.
- **Phase 2: NEXUS User Execution Extension:**
  - Extend `NexusVessel` with user address space root and memory quota.
  - Extend `NexusFilament` with user stack (`user_sp`) and kernel privilege stack (`kernel_sp`).
  - Implement `enter_user_mode(entry_point, user_stack_top)`.
- **Phase 3: Fast Syscall MSR Configuration & Dispatcher:**
  - Configure `IA32_EFER.SCE` (0xC0000080).
  - Configure `IA32_STAR` (0xC0000081) with selectors `0x08` and `0x10`.
  - Configure `IA32_LSTAR` (0xC0000082) pointing to `eternity_syscall_entry`.
  - Configure `IA32_FMASK` (0xC0000084) to mask interrupt and direction flags.
- **Phase 4: SECURA Capability Validation:**
  - Implement `SecuraToken` with `object_id, rights_mask, generation, signature`.
  - Implement kernel validation verifying generation validity and signature integrity.
- **Phase 5: Native Ring 3 Program & Runtime Test:**
  - Write `user_program_entry` in Ring 3 executing syscalls and testing invalid parameters.
  - Verify state preservation and return to kernel bootstrap.
- **Phase 6: Verification & Synchronization:**
  - Update `abanto-os.py` generator.
  - Verify idempotency, zero warnings, and update documentation.
