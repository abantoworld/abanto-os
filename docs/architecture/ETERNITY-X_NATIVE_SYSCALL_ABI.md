# ABANTO OS — ETERNITY-X NATIVE SYSTEM CALL & ABI SPECIFICATION

**Document Version:** 1.0.0-ORIGINAL  
**Kernel Subsystem:** NEXUS / SECURA  
**Architecture:** Original Modular Hybrid Kernel  
**ABI Identifier:** `ETERNITY-X-ABI-v24.1` (`0x2401`)  
**Status:** Authoritative System Call & ABI Specification  

---

## 1. SOVEREIGN ABI CALLING CONVENTION

ETERNITY-X provides a high-performance, non-POSIX system call interface utilizing the hardware x86-64 `syscall` / `sysretq` instructions:

```text
CPU Register Assignment during SYSCALL:
+-------------------+---------------------------------------------------------+
| Register          | Purpose / Payload                                       |
+-------------------+---------------------------------------------------------+
| RAX               | System Call Number (Input) / Status Code (Output)       |
| RDI               | Primary Capability Handle (AbantoHandle)                |
| RSI               | Argument 1 (e.g. Virtual Address or Primary Value)      |
| RDX               | Argument 2 (e.g. Size or Flags) / Secondary Output      |
| R10               | Argument 3 (Replaces RCX; destroyed by CPU for RIP)     |
| R8                | Argument 4 (Additional Parameter)                       |
| R9                | Argument 5 (Timeout or Secondary Flags)                 |
| RCX (Destroyed)   | Used by CPU to store user return RIP                    |
| R11 (Destroyed)   | Used by CPU to store user RFLAGS                        |
+-------------------+---------------------------------------------------------+
```

### 1.1 Status & Error Representation (`AbantoStatus`)
All system calls return an explicit 64-bit status code in `RAX`. Positive values or zero signify success; negative values signify errors:

```text
 0 : ABANTO_SUCCESS               (Operation completed successfully)
-1 : ERR_INVALID_CAPABILITY       (Handle invalid, expired, or non-existent)
-2 : ERR_PERMISSION_DENIED        (Capability lacks required right bits)
-3 : ERR_INVALID_MEMORY_POINTER   (Buffer pointer in unmapped or guard page)
-4 : ERR_RESOURCE_EXHAUSTED       (Memory quota or handle table full)
-5 : ERR_DEVICE_IO_FAULT          (Hardware sector read/write failure)
-6 : ERR_TIMEOUT                  (Operation exceeded specified time budget)
-7 : ERR_OBJECT_BUSY              (Resource currently undergoing state change)
-8 : ERR_ABI_VERSION_MISMATCH     (Caller incompatible with kernel ABI)
```

---

## 2. SYSTEM CALL CATALOG

ETERNITY-X organizes its native system calls into functional namespaces, rejecting legacy POSIX numbers:

```text
=============================================================================
                  ETERNITY-X SYSTEM CALL NUMERICAL DISPATCH
=============================================================================
```

### Namespace 0: System Control & Execution
- **`0x0001 : sys_abi_version(out_version_ptr)`**  
  Returns the kernel ABI version (`0x2401`) and system identity string.
- **`0x0002 : sys_yield()`**  
  Voluntarily relinquishes the remaining time quantum back to **Q-FLOW**.
- **`0x0003 : sys_sleep(nanoseconds)`**  
  Suspends the calling filament until the **TIME-X** deadline arrives.
- **`0x0004 : sys_task_exit(exit_code)`**  
  Terminates the calling filament and triggers **RECLAIM** cleanup.

### Namespace 1: Memory & Address Space (MEM-X)
- **`0x0010 : sys_mem_map(virtual_addr, page_count, flags, out_handle)`**  
  Maps usable virtual memory frames into the calling Task Vessel.
- **`0x0011 : sys_mem_unmap(virtual_addr, page_count)`**  
  Unmaps virtual pages and returns physical frames to PMM.
- **`0x0012 : sys_mem_protect(virtual_addr, page_count, new_flags)`**  
  Modifies page permissions enforcing $W \oplus X$ constraints.

### Namespace 2: Task Vessels & Filaments (NEXUS)
- **`0x0020 : sys_vessel_create(quota_budget, out_vessel_handle)`**  
  Instantiates an empty isolated resource domain.
- **`0x0021 : sys_filament_spawn(vessel_handle, entry_rip, stack_rsp, priority, out_fil_handle)`**  
  Spawns an execution filament inside the target vessel.
- **`0x0022 : sys_filament_join(fil_handle, timeout_ns)`**  
  Awaits filament completion.

### Namespace 3: Capability Token Management (SECURA)
- **`0x0030 : sys_cap_attenuate(source_handle, reduced_rights_mask, out_handle)`**  
  Creates a restricted child capability token with reduced privileges.
- **`0x0031 : sys_cap_revoke(handle)`**  
  Invalidates a capability token across all child vessels.
- **`0x0032 : sys_cap_delegate(target_vessel_handle, handle)`**  
  Grants a capability token to another Task Vessel.

### Namespace 4: AbantoFS Native Storage (AFS / NUSC-24)
- **`0x0040 : sys_afs_open(path_ptr, path_len, access_mode, out_file_handle)`**  
  Resolves a path in AbantoFS and returns an authenticated file capability.
- **`0x0041 : sys_afs_read(file_handle, offset, buffer_ptr, length, out_bytes_read)`**  
  Reads verified sectors into a user buffer.
- **`0x0042 : sys_afs_write(file_handle, offset, buffer_ptr, length, out_bytes_written)`**  
  Writes Copy-on-Write (CoW) extents verified via SHA3 digests.
- **`0x0043 : sys_afs_sync(file_handle)`**  
  Commits transactional EpochCapsule to storage media.
- **`0x0044 : sys_afs_snapshot(label_ptr, out_epoch)`**  
  Pins an immutable time-travel snapshot of the filesystem.

### Namespace 5: Typed Mailbox & IPC
- **`0x0050 : sys_mailbox_create(ring_capacity, out_mailbox_handle)`**  
  Constructs a bounded circular event ring.
- **`0x0051 : sys_mailbox_send(target_handle, msg_ptr, length, timeout_ns)`**  
  Sends a structured message to a service mailbox.
- **`0x0052 : sys_mailbox_recv(mailbox_handle, out_buffer, max_len, out_sender)`**  
  Retrieves the next pending message from the mailbox.

### Namespace 6: Telemetry & Console
- **`0x0060 : sys_console_write(buffer_ptr, len)`**  
  Outputs diagnostic text directly to the serial console and VGA framebuffer.
- **`0x0061 : sys_telemetry_query(query_type, out_telemetry_ptr)`**  
  Inspects real-time PULSE resource counters.
