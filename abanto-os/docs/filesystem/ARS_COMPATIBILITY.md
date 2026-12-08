# ABANTO Root Space (ARS) Compatibility & Migration Specification

**Document Version:** 1.0.0-COMPAT  
**Status:** Authoritative Backward Compatibility & On-Disk Rules  

---

## 1. ON-DISK COMPATIBILITY WITH AbantoFS v24

The adoption of `[ARS]` as the logical root namespace does not alter the physical on-disk layout of AbantoFS v24 (AFS-ULTIMA). 
- **Magic Constant:** `0xAF24_0001` remains strictly validated.
- **Block Layout:** Superblocks, inode tables, and cluster bitmaps remain 100% binary compatible.
- **Logical Abstraction:** The VFS translation layer intercepts `[ARS]` paths and translates them into internal AbantoFS inode lookups without requiring physical disk reformatting or data migration.
- **Legacy Notations:** All legacy path strings (`AROOT/`, `/`, `C:\`, `⌈ARS⌉`) are deprecated and systematically rejected with `ERR_LEGACY_NAMESPACE_REJECTED`.
