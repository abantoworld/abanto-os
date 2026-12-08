# ABANTO Root Space (ARS) AFS Core Integration

**Document Version:** 1.0.0-INT  
**Status:** Integration Specification  

---

## 1. INTEGRATION MODEL

ARS is embedded inside AbantoFS v24 (`abantofs`) as an internal core module. It operates as the logical abstraction layer sitting directly above raw block clusters and inode indices, maintaining 100% on-disk format compatibility while providing high-performance in-memory namespace indexing and metadata caching.
