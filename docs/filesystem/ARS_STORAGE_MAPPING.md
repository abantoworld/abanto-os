# ABANTO Root Space (ARS) Storage Mapping & Mount Rules

**Document Version:** 1.0.0-MAP  
**Status:** Authoritative Mount & Volume Mapping Specification  

---

## 1. MOUNT TABLE & VOLUME SUBSYSTEMS

The ARS VFS resolver maps logical subtrees to backing drivers and AbantoFS v24 (AFS-ULTIMA) clusters:

| Logical ARS Subtree | Backing Provider | Description |
| :--- | :--- | :--- |
| `[ARS].CORE` | In-Memory Virtual FS | Core kernel binaries, active engines, and services |
| `[ARS].BOOT` | BIOS / UEFI Sector Driver | Bootloader stage images and firmware handover data |
| `[ARS].HARDWARE` | Hardware Register Bus | Driver registries and physical device nodes |
| `[ARS].LIFE` | AbantoFS v24 (Cluster 1) | User accounts, profiles, and personal state |
| `[ARS].REALM` | AbantoFS v24 (Cluster 2) | Installed native applications and packages |
| `[ARS].MEMORY` | VMM / PMM Direct Bridge | Physical and virtual memory inspection nodes |
| `[ARS].STORAGE` | AbantoFS v24 Block Driver | General persistent storage volumes |
| `[ARS].SECURITY` | SECURA Cryptographic Engine | Capability tokens, master keys, and audit logs |
| `[ARS].RECOVERY` | NVRAM / Backup Cluster | Kernel panic dumps and diagnostic checkpoints |
