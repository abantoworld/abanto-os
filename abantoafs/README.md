# AbantoFS v24 (AFS-ULTIMA)

**A 400-Year Horizon (`2026–2426 CE`), 16-Engine `#![no_std]` Rust Storage Kernel & Self-Healing Filesystem**

AbantoFS v24 (`AFS-ULTIMA`) is a freestanding (`#![no_std]`) Rust storage kernel, disk-image bootstrapper, and host volume utility engineered for multi-century data preservation, zero-heap deterministic execution, algebraic erasure recovery, authenticated encryption, and crash-safe Copy-on-Write (CoW) snapshots.

---

## Key Capabilities

- **400-Year Quadricentennial Covenant (`2026–2426 CE`)**: Format metadata, horizon validation (`CENT-COV`), and deterministic epoch key rotation chained forward through `2426 CE`.
- **3x Mirror Metadata & Auto-Healing**: Stores redundant copies of both the Superblock (`LBA 0, 16384, 32766`) and Ultima Descriptor (`LBA 32000, 32001, 32767`). During mount or scrub, surviving mirrors automatically repair wiped or bit-rotted primary headers.
- **Full `GF(2^16)` Cauchy Reed-Solomon `RS(512, 480)`**: Primitive polynomial `0x1002D` (`x^16 + x^5 + x^3 + x^2 + 1`) encodes 480 data sectors + 32 parity sectors and reconstructs **any 32 simultaneously erased** sectors in pure `#![no_std]` without heap allocation, alongside fast `GF(2^8)` `P+Q` dual-parity scrubbing (`HAE-X`).
- **Zero-Dependency `#![no_std]` Cryptography (`AFS-QSE`)**:
  - FIPS-202 **SHA3-256** and **SHA3-512** (Keccak-f[1600])
  - RFC 8439 **ChaCha20-Poly1305 AEAD** (496-byte authenticated payload + 16-byte Poly1305 tag per 512-byte sector)
  - Post-quantum signature tagging (`ML-DSA-87` / `SLH-DSA` suite mask `0x00000408`)
- **Crash-Safe Atomic Epoch Commits (`AECS`)**: Dual ping-pong root slots verified across 500-cycle simulated torn-write and power-cut fuzz testing.
- **Copy-on-Write VFS & Time-Travel Snapshots (`CowVfs`)**: Persisted inode/directory tree, per-file SHA3-256 verification, root Merkle digest, and instant epoch snapshot pinning/rollback.
- **Bare-Metal `VirtIO-Blk` Driver & Host `afs-cli`**: OASIS Split-Virtqueue MMIO driver (`drivers/virtio_blk.rs`) using interior mutability (`core::cell::RefCell`) so `CowVfs` runs directly over hardware queues, plus a host `FileBlockDevice` CLI for inspecting and mutating `abantofs.img`.

---

## On-Disk Layout & Binary Format

The Python DAO (`abantoafs.py`) scaffolds a `16,777,216`-byte (`32,768` sectors × `512` bytes) bootstrap volume (`abantofs.img`) representing a `64 GiB` logical address space (`134,217,728` sectors) starting user data at `LBA 32,768`.

### Volume Region Map

| LBA Range | Size | Purpose |
| :--- | :--- | :--- |
| `0` | 512 B | Primary `Afs24UltimaSuperBlock` |
| `1 .. 16,383` | ~8 MiB | Epoch capsules & reserved boot metadata |
| `16,384` | 512 B | Secondary `Afs24UltimaSuperBlock` mirror |
| `24,576 .. 24,577` | 1 KiB | `AFS_V24_DB_START_LBA` — Multi-Page CoW `PersistentDatabase` (`DME-X`) Ping-Pong Root Slots A/B |
| `32,000` | 512 B | Primary `Afs24UltimaDescriptor` |
| `32,001` | 512 B | Secondary `Afs24UltimaDescriptor` mirror |
| `32,766` | 512 B | Tertiary `Afs24UltimaSuperBlock` mirror |
| `32,767` | 512 B | Tertiary `Afs24UltimaDescriptor` mirror |
| `32,768 .. 32,769` | 1 KiB | `AFS_V24_DATA_START_LBA` — `CowVfs` Ping-Pong Root Slots A/B |
| `32,770+` | 64 GiB | Shared collision-free CoW pool (`VfsDirPage`/`DbDirPage` chains, Leaf Pages, Snapshots & Extents) |

### `Afs24UltimaSuperBlock` (512 Bytes, Little-Endian)

| Offset | Field | Type | Value / Description |
| :--- | :--- | :--- | :--- |
| `0..4` | `magic` | `u32` | `0xAF240001` |
| `4..6` | `fs_version` | `u16` | `0x2400` (v24.0) |
| `6..8` | `block_size` | `u16` | `512` bytes |
| `8..16` | `total_sectors` | `u64` | `134,217,728` (default 64 GiB logical volume) |
| `16..24` | `free_sectors` | `u64` | `total_sectors - 32,768` |
| `24..40` | `root_object_id` | `[u8; 16]` | `sha3_256(volume_label)[0..16]` |
| `40..48` | `ultima_descriptor_lba` | `u64` | `32,000` |
| `48..112` | `volume_label` | `[u8; 64]` | UTF-8 null-padded label (`ABANTO_ULTIMA_VOL`) |
| `112..116` | `checksum` | `u32` | IEEE CRC32 over all 512 bytes (with `112..116` zeroed) |
| `116..512` | `reserved` | `[u8; 396]` | Zero-padded to 512 B boundary |

### `Afs24UltimaDescriptor` (512 Bytes, Little-Endian)

| Offset | Field | Type | Value / Description |
| :--- | :--- | :--- | :--- |
| `0..4` | `magic` | `u32` | `0xCE240000` |
| `4..6` | `format_version` | `u16` | `0x2400` |
| `6..10` | `eternity_horizon_year` | `u32` | `2426` CE |
| `10..12` | `active_engines` | `u16` | `16` |
| `12..16` | `crypto_suite` | `u32` | `0x00000408` (ML-DSA-87 + SLH-DSA + ChaCha20-Poly1305) |
| `16..18` | `parity_k` | `u16` | `480` data sectors per stripe |
| `18..20` | `parity_n` | `u16` | `512` total sectors per stripe (`RS(512, 480)`) |
| `20..52` | `master_holographic_hash` | `[u8; 32]` | `sha3_512(b"ABANTOFS_V24_ULTIMA_HORIZON")[0..32]` |
| `52..508` | `reserved` | `[u8; 456]` | Zero-padded |
| `508..512` | `crc32_seal` | `u32` | IEEE CRC32 over bytes `0..508` |

### Dynamic Multi-Page CoW Layout (`CowVfs` & `PersistentDatabase`)

- **`CowVfs` (`base_lba = 32,768`)**: Ping-Pong `VfsRootHeader` slots (`magic = 0x56465324`) point to dynamically allocated CoW `VfsDirPage` chains (`60` leaf LBAs/page × `4` inodes/leaf × `256` chained pages = up to **`61,440` files/dirs**) and chained `VfsSnapPage` pages (`6` `SnapshotEntry` records/page × `256` pages = up to **`1,536` snapshots**), verified by streaming SHA3-256 Merkle roots with `O(1)` stack RAM.
- **`PersistentDatabase` (`base_lba = 24,576`)**: Ping-Pong `DbRootHeader` slots (`magic = 0x444D4532`) point to dynamically allocated CoW `DbDirPage` chains (`60` leaf LBAs/page × `2` × `256`-byte `DbRecord`s/leaf × `256` chained pages = up to **`30,720` records**) queried via `O(1)` / `O(K)` streaming `QueryProcessor` filters.
- **Collision-Free Shared Pool**: `afs-cli` synchronizes `next_free_lba` across `CowVfs` and `PersistentDatabase` strictly at `LBA >= 32,770`, preventing any overlap across files, snapshots, DB pages, or header mirrors (`32,000..32,767`).

---

## The 16 Kernel Engines

All 16 engines share a hard `32.00 MiB` (`32,768 KiB`) aggregate memory ceiling enforced by `RAE-X`:

| # | Engine Code | Subsystem | Module | Core Responsibility |
| :-: | :--- | :--- | :--- | :--- |
| 1 | `NUSC-24` | Native Unified Storage Core | `afs/core/mod.rs` | Zero-copy 512 B sector dispatcher for 16 typed object classes |
| 2 | `WAVE-X24` | Ultima Extent Allocator | `afs/core/mod.rs` | Coalescing free-extent allocator strictly above `LBA 32,768` |
| 3 | `OIE-X` | Object Identity Engine | `afs/core/mod.rs` | 256-bit deterministic object ID generator |
| 4 | `FAE` | Physical Address & Extent Mapper | `afs/core/mod.rs` | Logical-to-physical LBA extent translation |
| 5 | `DME-X` | Database & Multi-Model Engine | `afs/database/mod.rs` | Relational, vector, property graph & immutable log storage records |
| 6 | `QPE-X` | Query & Processing Engine | `afs/query/mod.rs` | In-kernel vector similarity scoring + epoch predicate scans |
| 7 | `AECS` | Atomic Epoch Commit System | `afs/transaction/mod.rs` | Dual-slot ping-pong `EpochCapsule` atomic commit & crash recovery |
| 8 | `AFS-QSE` | Quantum Security Engine | `afs/security/mod.rs` | SHA3-256/512, ChaCha20-Poly1305 AEAD, 400-year key rotation |
| 9 | `RAE-X` | Resource & Adaptive Engine | `afs/resource/mod.rs` | Enforces `<= 32,768 KiB` aggregate RAM budget across engines |
| 10 | `TRIAX-X2` | Verified Recovery Engine | `afs/integrity/mod.rs` | `GF(2^16)` Cauchy `RS(512, 480)` (32 erasures) + `GF(2^8)` `P+Q` parity |
| 11 | `TRIAX-AUD` | Integrity Audit Engine | `afs/integrity/mod.rs` | Immutable recovery ring recording healed LBAs & SHA-3 digests |
| 12 | `CENT-COV` | Century Covenant | `afs/century_x/mod.rs` | Enforces `2426 CE` horizon invariants |
| 13 | `AFS-FSIM` | Filesystem State Monitor | `afs/century_x/mod.rs` | Lock-free 16-subsystem health vector tracking |
| 14 | `TNE-X` | Temporal Neural Engine | `afs/century_x/mod.rs` | Fixed-point stride/temporal LBA access predictor |
| 15 | `QHE-X` | Quantum Holographic Engine | `afs/century_x/mod.rs` | 64-way holographic lattice sharding & exact reconstruction |
| 16 | `HAE-X` | Hyper-Archival Eternity Engine | `afs/integrity/mod.rs` | Continuous SHA3-256 stripe scrubbing & automatic dual-erasure heal |

---

## Workspace Structure

```text
abantoafs/
├── .cargo/config.toml        # `cargo xtask` alias
├── Cargo.toml                # Workspace root (`abantofs_v24` #![no_std], `xtask`, `afs-cli`)
├── README.md                 # Generated project documentation
├── abantofs.img              # 16 MiB formatted AFS v24 volume with 3x mirrors
├── src/lib.rs                # #![no_std] crate root, constants & IEEE CRC32
├── drivers/
│   ├── block_device.rs       # `BlockDevice` trait, `BlockError`, fault-injecting `MemBlockDevice`
│   └── virtio_blk.rs         # OASIS VirtIO-Blk MMIO Split-Virtqueue driver + `QemuVirtioSimTransport`
├── afs/
│   ├── mod.rs                # 10 module exports
│   ├── format/mod.rs         # Superblock, UltimaDescriptor & `mount_and_heal_mirrors`
│   ├── core/mod.rs           # NUSC-24, WAVE-X24, OIE-X, FAE
│   ├── database/mod.rs       # DME-X
│   ├── query/mod.rs          # QPE-X
│   ├── transaction/mod.rs    # AECS
│   ├── security/mod.rs       # SHA3-256/512, RFC 8439 ChaCha20-Poly1305, AFS-QSE
│   ├── resource/mod.rs       # RAE-X
│   ├── integrity/mod.rs      # TRIAX-X2 (`RS(512,480)` + `P+Q`), TRIAX-AUD, HAE-X
│   ├── century_x/mod.rs      # CENT-COV, AFS-FSIM, TNE-X, QHE-X
│   └── vfs/mod.rs            # CoW VFS, SHA-3 Merkle root & Time-Travel Snapshots
├── afs-cli/
│   ├── Cargo.toml
│   └── src/main.rs           # Host `FileBlockDevice` & `afs-cli` binary
├── xtask/
│   └── src/main.rs           # Workspace test runner & release build orchestrator
└── tests/
    └── kernel_suite.rs       # 9 exhaustive integration, fuzz, crypto & driver tests
```

---

## Quickstart & `afs-cli`

```bash
# Scaffold, run all 13 workspace tests, and build release kernel + afs-cli
python3 abantoafs.py && cd abantoafs && cargo xtask build

# Inspect & scrub volume
cargo run -p afs-cli -- info abantofs.img
cargo run -p afs-cli -- scrub abantofs.img

# CoW files, directories & time-travel snapshots
cargo run -p afs-cli -- mkdir abantofs.img /archive
cargo run -p afs-cli -- write abantofs.img /archive/manifest.txt "AbantoFS 2426 CE"
cargo run -p afs-cli -- cat abantofs.img /archive/manifest.txt
cargo run -p afs-cli -- ls abantofs.img /
cargo run -p afs-cli -- snapshot abantofs.img snap-2026
cargo run -p afs-cli -- rollback abantofs.img snap-2026

# Persisted Multi-Model Database (DME-X) & SQL/Vector Queries (QPE-X)
cargo run -p afs-cli -- db-put abantofs.img users u1 '{"name":"Abanto","role":"admin"}' --score 100 --vec 10,20,30,40
cargo run -p afs-cli -- db-get abantofs.img users u1
cargo run -p afs-cli -- db-ls abantofs.img users
cargo run -p afs-cli -- db-query abantofs.img "SELECT * FROM users WHERE score >= 50 AND value LIKE '%admin%' ORDER BY score DESC"
cargo run -p afs-cli -- db-vec abantofs.img users 10,20,30,40 --top 5
cargo run -p afs-cli -- db-del abantofs.img users u1
```

---

## Verification Matrix

| Test Name | Scope Verified |
| :--- | :--- |
| `test_real_abantofs_img_file_cross_language_sha3_and_mirrors` | Cross-verifies Python-generated `abantofs.img` against Rust SHA3-256/512 & all 6 header mirrors |
| `test_mirror_self_healing_when_primary_superblock_wiped` | Wipes `LBA 0`, `LBA 16384`, and `LBA 32000`; verifies recovery & physical rewrite from 3rd mirrors |
| `test_full_rs512_480_cauchy_32_simultaneous_erasures` | Encodes 480+32 sectors, destroys 32 sectors simultaneously (26 data + 6 parity), recovers bit-identical |
| `test_rfc8439_chacha20_poly1305_aead_and_400_year_key_rotation` | Official RFC 8439 Sec. 2.8.2 test vector, tamper rejection & key rotation through `2426 CE` (`2427 CE` rejected) |
| `test_cow_vfs_directory_merkle_and_time_travel_snapshots` | CoW directory/file mutation, snapshot pinning, overwrite, and atomic rollback |
| `test_virtio_blk_mmio_split_virtqueue_driver` | Probes `VirtioBlkDriver` over simulated MMIO transport and mounts `CowVfs` directly on hardware driver |
| `test_power_loss_and_crash_recovery_500_cycle_fuzz` | 500 PRNG cycles of torn writes & simulated power cuts verified against PQC epoch tags |
| `test_triax_gf256_dual_erasure_and_hae_self_healing_exhaustively` | Exhaustively tests all C(8,2) = 28 dual-sector bit-rot combinations across an 8-sector stripe |
| `test_remaining_engines_wave_fae_dme_qpe_rae_tne_qhe_cent_fsim` | Exercises `NUSC-24`, `WAVE-X24`, `OIE-X`, `FAE`, `DME-X`, `QPE-X`, `RAE-X`, `CENT-COV`, `AFS-FSIM`, `TNE-X`, `QHE-X` |
| `test_persistent_dme_x_and_qpe_x_sql_vector_crash_safe_roundtrip` | Verifies CoW ping-pong `PersistentDatabase` crash recovery (mid-tree + torn root), SQL `ORDER BY`, & Top-K vectors |
| `test_dynamic_multipage_cow_vfs_and_db_beyond_legacy_limits` | Writes 70 VFS files + 12 snapshots across chained pages & 150 DB records across multiple `DbDirPage`s with streaming SQL/Top-K |
| `tests::test_file_block_device_and_cow_vfs_roundtrip` (`afs-cli`) | Real host file-backed snapshot & rollback persistence roundtrip |
| `tests::test_file_block_device_persistent_db_and_sql_vector_query` (`afs-cli`) | Host file-backed `PersistentDatabase` SQL + vector query persistence roundtrip |

---

## Architectural Notes & Scope

- **Multi-Page CoW Trees in `#![no_std]`**: Both `CowVfs` and `PersistentDatabase` use streaming 512 B CoW Page Directories (`O(1)` stack RAM, zero heap allocation) scaling up to `61,440` inodes, `1,536` snapshots, and `30,720` database records across the 64 GiB logical volume (`LBA 32,770+`).
- **Hardware Integration**: `drivers/virtio_blk.rs` implements the OASIS `VirtioTransport` abstraction cleanly; connecting it to QEMU/x86_64/ARM64 requires implementing `VirtioTransport` backed by physical MMIO register pointers and DMA-mapped memory.

Copyright (c) 2026–2426 Abanto OS. All rights reserved.
