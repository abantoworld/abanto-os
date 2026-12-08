# ABANTO Root Space (ARS) Kernel API

**Document Version:** 1.0.0-API  
**Status:** API Specification  

---

## 1. PUBLIC NATIVE FUNCTIONS

- `ars_init()`: Initializes the ARS Root Namespace Manager.
- `ars_parse_path(path: &str)`: Parses a logical ARS path string into components.
- `ars_resolve_path(path: &str, token: &SecuraToken)`: Resolves an ARS path to an inode/object ID with capability validation.
- `ars_mount_volume(path: &str, volume_id: u64)`: Mounts a federation volume.
