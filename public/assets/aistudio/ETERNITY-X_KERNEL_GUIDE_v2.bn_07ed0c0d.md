# ABANTO ETERNITY-X --- সম্পূর্ণ Modular Kernel Engineering Guide

**ফাইল:** `ETERNITY-X_KERNEL_GUIDE_v2.bn.md`\
**প্রকল্প:** ABANTO OS\
**Kernel:** ETERNITY-X\
**ডকুমেন্ট সংস্করণ:** 1.0\
**অবস্থা:** Architecture ও implementation planning specification\
**Native Filesystem:** AbantoFS (AFS)\
**প্রাথমিক CPU Target:** x86-64\
**ভাষা:** বাংলা; API ও প্রযুক্তিগত নাম ইংরেজিতে

------------------------------------------------------------------------

## 0. গুরুত্বপূর্ণ Engineering Disclaimer

ETERNITY-X একটি মৌলিক Kernel Design ও গবেষণা প্রকল্প। এই নথি কোনো সম্পূর্ণ
বাস্তবায়িত Kernel, benchmark result, formal proof বা সর্বজনীন hardware
compatibility-এর দাবি করে না।

"শূন্য Memory Leak", "কখনো Hang নয়", "সব Application-এ সর্বোচ্চ গতি" এবং
"অসীম ভবিষ্যৎ শ্রেষ্ঠত্ব"---এ ধরনের absolute guarantee বাস্তব
Hardware/Software System-এর জন্য প্রমাণ করা যায় না। এই নথিতে এগুলোকে
পরিমাপযোগ্য reliability, bounded resource use, fault containment এবং
performance লক্ষ্য হিসেবে রূপান্তর করা হয়েছে।

প্রকল্পের মূল নিয়ম: **প্রতিটি দাবি test, benchmark, code review অথবা formal
verification দিয়ে যাচাই করতে হবে।**

------------------------------------------------------------------------

# PART I --- DESIGN FOUNDATION

## 1. Vision

ABANTO ETERNITY-X হবে ABANTO OS-এর জন্য একটি **Original, Fully Modular,
Capability-Based Hybrid Kernel Architecture**।

এর লক্ষ্য:

-   Kernel-এর trusted core ছোট রাখা।
-   অধিকাংশ service ও driver পৃথক module বা user-space service হিসেবে
    চালানো।
-   নতুন Module যোগ, update, disable বা replace করার জন্য সুস্পষ্ট lifecycle
    রাখা।
-   CPU, RAM, I/O এবং execution latency পরিমাপ করা।
-   Fault isolation ও resource reclamation শক্তিশালী করা।
-   Native AFS integration রাখা।
-   বিভিন্ন CPU architecture-এ port করার জন্য HAL boundary রাখা।
-   ABI এবং Module API versioned রাখা।

### 1.1 Core Design Principles

1.  **Modularity:** subsystem-এর স্পষ্ট interface ও dependency থাকবে।
2.  **Least Privilege:** প্রতিটি Module প্রয়োজনের সর্বনিম্ন permission পাবে।
3.  **Memory Safety:** ownership, lifetime, bounds এবং isolation যাচাই
    করতে হবে।
4.  **Fault Containment:** একটি service-এর fault যেন অপ্রয়োজনীয়ভাবে
    Kernel-কে ক্ষতিগ্রস্ত না করে।
5.  **Predictability:** resource budget ও latency distribution মাপতে
    হবে।
6.  **Explicit Lifecycle:** load, initialize, activate, quiesce, stop,
    unload---প্রতিটি ধাপ সংজ্ঞায়িত।
7.  **Reproducibility:** build ও benchmark পুনরায় চালানো সম্ভব হতে হবে।
8.  **Compatibility:** API/ABI পরিবর্তন versioning ও migration policy
    দিয়ে হবে।
9.  **Recoverability:** update ব্যর্থ হলে পূর্বের verified version-এ
    rollback করতে হবে।
10. **No Hidden Autonomy:** কোনো module নিজের permission বাড়াতে বা
    approval ছাড়া privileged code চালাতে পারবে না।

## 2. Architecture Classification

ETERNITY-X হবে microkernel-inspired hybrid design। "Fully Modular" মানে
প্রতিটি অংশ runtime-এ নিরাপদে unload করা যাবে---এমন নয়। Boot-critical ও
hardware-critical কিছু অংশ স্থায়ীভাবে resident থাকতে পারে।

### 2.1 Module Classes

  -----------------------------------------------------------------------
  Class             অবস্থান            উদাহরণ            Lifecycle
  ----------------- ----------------- ----------------- -----------------
  A --- Core        Privileged kernel Boot core,        সাধারণত boot থেকে
                                      low-level memory, shutdown পর্যন্ত
                                      interrupt entry   resident

  B --- Trusted     Privileged বা     বিশেষ scheduler   যাচাই ও
  Extension         isolated          policy,           quiescence থাকলে
                    execution         filesystem        replace/unload
                    boundary          adapter           

  C --- Isolated    User space        Network service,  Restart/replace
  Service                             filesystem        সহজতর
                                      service, device   
                                      service           

  D --- Application User space        Runtime plugin,   App lifecycle
  Module                              app extension     অনুযায়ী
  -----------------------------------------------------------------------

**নির্দেশনা:** সম্ভব হলে Driver, Network Stack, Filesystem Service এবং
Compatibility Runtime-কে Class C-তে রাখবে। Privileged Class B module
কেবল প্রয়োজনীয় trusted functionality-এর জন্য ব্যবহার করতে হবে।

------------------------------------------------------------------------

# PART II --- SYSTEM ARCHITECTURE

## 3. High-Level Architecture

``` text
+-------------------------------------------------------------+
|                    ABANTO OS APPLICATIONS                   |
+-------------------------------------------------------------+
|             Native Runtime / Libraries / SDK               |
+-------------------------------------------------------------+
|        User-Space Services and Isolated Modules             |
|  AFS Service | Network | Device Services | Compatibility    |
+-------------------------------------------------------------+
|              System Call / IPC / Capability API             |
+-------------------------------------------------------------+
|                 ETERNITY-X KERNEL CORE                      |
|                                                             |
|  Boot Core       Module Manager       Module Registry        |
|  Dependency      Version Manager      Security Manager        |
|  Event/IPC       Resource Accounting  Fault Coordinator       |
|                                                             |
|  Minimal Memory Core | Interrupt Core | Timer Core           |
+-------------------------------------------------------------+
|               Hardware Abstraction Layer (HAL)              |
+-------------------------------------------------------------+
|                  CPU / RAM / Devices / Storage              |
+-------------------------------------------------------------+
```

### 3.1 Core বনাম Module

Kernel Core-এ কেবল boot, privilege boundary, essential memory/interrupt
foundation, system-call entry এবং module lifecycle-এর ন্যূনতম trusted অংশ
থাকবে।

বাকি functionality modular service হিসেবে যোগ হবে। কোনো subsystem Core-এ
নেওয়ার আগে তার necessity, privilege requirement, performance impact এবং
failure impact নথিভুক্ত করতে হবে।

## 4. Core Management Components

### 4.1 Module Manager

দায়িত্ব: - Module manifest parse করা। - Signature ও integrity যাচাই। -
Dependency graph তৈরি করা। - Compatibility পরীক্ষা। - Load policy
প্রয়োগ। - Lifecycle transition নিয়ন্ত্রণ। - Failure হলে cleanup ও rollback
পরিচালনা।

Module Manager নিজেই Core-এর অংশ হওয়ায় প্রথম সংস্করণে runtime unload করা
যাবে না।

### 4.2 Module Registry

প্রতিটি module-এর: - Unique ID - Name - Version - API version - Class -
State - Dependencies - Capabilities - Resource limits - Integrity
digest - Build identity

রেকর্ড করবে।

Registry-এর state authoritative হবে; শুধু directory-তে file থাকা মানেই
module active নয়।

### 4.3 Dependency Resolver

-   Directed dependency graph ব্যবহার করবে।
-   Circular dependency reject করবে।
-   Required এবং optional dependency আলাদা করবে।
-   Version range validate করবে।
-   Load order নির্ধারণ করবে।
-   Dependency অনুপস্থিত থাকলে module activation বন্ধ করবে।

### 4.4 Version Manager

Versioning-এর নিয়ম: - Module version: Semantic Versioning বা documented
equivalent। - Module API version: independent। - Kernel ABI version:
independent। - Incompatible change হলে major API version বাড়বে। -
Unknown mandatory feature থাকলে module reject হবে।

### 4.5 Security Manager

-   Signature verification।
-   Capability assignment।
-   Permission validation।
-   Module provenance।
-   Revocation policy।
-   Secure update metadata।

Signature যাচাই সফল হলেই Module নিরাপদ---এমন নয়; code review, tests এবং
runtime isolation-ও প্রয়োজন।

### 4.6 Event Bus / IPC

Inter-module communication-এর জন্য typed message ও versioned interface
ব্যবহার করতে হবে।

নিয়ম: - Message length limit। - Sender identity validation। - Capability
check। - Timeout/cancellation policy। - Backpressure। - Queue limit। -
Fault হলে pending message cleanup।

একটি global Event Bus যেন সব subsystem-এর একমাত্র যোগাযোগ ব্যবস্থা না হয়;
high-frequency path-এর জন্য dedicated interface ব্যবহার করা যেতে পারে।

### 4.7 Resource Accounting

প্রতিটি Module বা Service-এর জন্য: - CPU time। - Current/peak memory। -
Allocation count। - I/O count ও bytes। - IPC message count। - Restart
count। - Fault count।

সংরক্ষণ করা হবে। Accounting overhead benchmark করতে হবে।

------------------------------------------------------------------------

# PART III --- MODULE LIFECYCLE

## 5. Lifecycle States

``` text
DISCOVERED
    |
    v
MANIFEST_VALIDATED
    |
    v
SIGNATURE_VERIFIED
    |
    v
DEPENDENCIES_RESOLVED
    |
    v
COMPATIBILITY_CHECKED
    |
    v
RESOURCES_RESERVED
    |
    v
INITIALIZING
    |
    v
REGISTERING
    |
    v
ACTIVE
    |
    v
QUIESCING
    |
    v
STOPPING
    |
    v
UNLOADED
```

যেকোনো validation বা initialization failure হলে `FAILED` state-এ যেতে
হবে এবং acquired resource reverse order-এ release করতে হবে।

### 5.1 Load

1.  Manifest পড়া।
2.  Manifest schema validate।
3.  Signature ও integrity যাচাই।
4.  Dependency resolve।
5.  Kernel API compatibility যাচাই।
6.  Capability policy যাচাই।
7.  Resource quota reserve।
8.  Module initialize।
9.  Interface register।
10. Health check।
11. Active state commit।

### 5.2 Unload

Unload কেবল অনুমোদিত Module-এর জন্য:

1.  নতুন request বন্ধ।
2.  Module-কে quiescing state-এ নেওয়া।
3.  Active call ও reference শেষ হওয়া পর্যন্ত অপেক্ষা।
4.  Pending operation cancel বা drain।
5.  Resource owner cleanup।
6.  Interface unregister।
7.  Module code/data unmap।
8.  Registry update।

Timeout হলে unsafe forced unload করা যাবে না। Module pinned রাখা,
service restart বা controlled system recovery বেছে নিতে হবে।

### 5.3 Hot Update

Hot update default-এ বন্ধ থাকবে। সমর্থিত module-এর ক্ষেত্রে: - নতুন version
আলাদা slot-এ stage। - Signature, dependency, ABI ও test validation। -
নতুন instance initialize। - Health check। - Quiescence point-এ interface
switch। - পুরোনো instance drain। - Success হলে commit। - Failure হলে
rollback।

Memory Manager, Interrupt Controller বা Scheduler-এর মতো Core-critical
module-এর live replacement প্রথম সংস্করণের scope-এর বাইরে।

------------------------------------------------------------------------

# PART IV --- MODULE PACKAGE FORMAT

## 6. Module Directory

প্রতিটি module আলাদা package directory-তে থাকবে:

``` text
modules/
└── memory/
    └── memx/
        ├── module.json
        ├── manifest.schema.json
        ├── source/
        ├── include/
        ├── tests/
        ├── docs/
        ├── build.toml
        └── SIGNATURE
```

### 6.1 Manifest Example

``` json
{
  "schema_version": 1,
  "id": "abanto.kernel.memory.memx",
  "name": "MEM-X",
  "version": "1.0.0",
  "module_api": "1.0",
  "kernel_abi": "1",
  "class": "A",
  "load_policy": "early",
  "dependencies": [
    {
      "id": "abanto.kernel.core.boot",
      "version": ">=1.0.0",
      "optional": false
    }
  ],
  "capabilities": [
    "memory.physical.manage",
    "memory.virtual.manage"
  ],
  "resource_limits": {
    "max_memory_bytes": 1048576
  },
  "lifecycle": {
    "hot_unload": false,
    "hot_update": false
  },
  "entrypoints": {
    "initialize": "memx_init",
    "shutdown": "memx_shutdown"
  }
}
```

এই JSON কেবল manifest-এর illustrative schema। প্রকৃত field, signature
format, ABI এবং resource policy আলাদা specification-এ freeze করতে হবে।

### 6.2 Package Integrity

-   Canonical manifest encoding নির্ধারণ।
-   Cryptographic digest।
-   Trusted key দ্বারা digital signature।
-   Signature-এর সঙ্গে package identity ও version bind করা।
-   Unsigned privileged module reject করা।
-   Downgrade attack প্রতিরোধে version policy।
-   Revoked key ও revoked package তালিকা।

------------------------------------------------------------------------

# PART V --- MODULE API CONTRACT

## 7. Interface Rules

প্রতিটি Module-এর public interface হবে: - Versioned। - Typed। -
Documented। - Permission-aware। - Error-returning। - Ownership-explicit।

### 7.1 Illustrative C Interface

``` c
#ifndef ABANTO_MODULE_API_H
#define ABANTO_MODULE_API_H

#include <stdint.h>

#define ABANTO_MODULE_API_V1 1u

typedef int32_t ab_status_t;

typedef struct {
    uint32_t api_version;
    uint32_t struct_size;
    void *kernel_services;
} ab_module_context_t;

typedef struct {
    const char *module_id;
    uint32_t module_version;
    uint32_t required_api;
} ab_module_info_t;

ab_status_t ab_module_initialize(
    const ab_module_context_t *context
);

ab_status_t ab_module_quiesce(void);

void ab_module_shutdown(void);

#endif
```

এটি API design sketch; target ABI, calling convention, symbol
visibility, structure packing এবং error-code range নির্দিষ্ট না করা পর্যন্ত
production interface নয়।

### 7.2 ABI Stability

-   Public structure-এ `struct_size` বা explicit version field।
-   Unknown optional field safely ignore।
-   Required unknown field হলে reject।
-   Raw internal Kernel pointer module-এ প্রকাশ না করা।
-   Handle/capability দিয়ে resource access।
-   ABI change-এর automated compatibility test।

------------------------------------------------------------------------

# PART VI --- ENGINE MODULE CATALOG

## 8. Proposed Engine Set

ETERNITY-X-এর প্রস্তাবিত ১৪টি Research/Kernel Engine:

  Engine      Responsibility                         Suggested Class
  ----------- -------------------------------------- -----------------
  EON         Core coordination and initialization   A
  Q-FLOW      Task scheduling policy                 A/B
  MEM-X       Physical/virtual memory foundation     A
  ZERO-LOCK   Synchronization primitives             A
  PULSE       CPU/resource accounting                B/C
  NEXUS       Process and execution management       A/B
  AEGIS       Fault containment and recovery         A/B/C
  TIME-X      Clock and timer services               A
  VECTRA      Parallel work coordination             B/C
  CORE-MAP    Hardware abstraction                   A
  RECLAIM     Resource cleanup                       A/B
  SECURA      Capability and security policy         A/B
  EVOLVE      Policy tuning and telemetry            C
  OMNIS       Resource-cost estimation research      C

এগুলোর বাইরে AFS, networking, audio, graphics, USB, PCI, storage এবং
compatibility পৃথক module/service হিসেবে থাকবে।

## 9. Engine Specifications

### 9.1 EON --- Eternal Orchestration Nexus

-   Initialization dependency order।
-   Core service registration।
-   Startup diagnostics।
-   Configuration validation।
-   Subsystem health state।

### 9.2 Q-FLOW --- Adaptive Scheduler

প্রথম সংস্করণ: - Kernel thread। - Ready queue। - Round-robin। - Idle
thread। - Context switch। - Timer tick।

পরবর্তী সংস্করণ: - Priority scheduling। - Per-CPU queue। - CPU affinity। -
Deadline-aware policy research। - Interactive latency tuning।

### 9.3 MEM-X --- Memory Ownership Engine

স্তর: 1. Firmware memory map validation। 2. Physical page allocator। 3.
Virtual memory manager। 4. Kernel heap। 5. User address space। 6. Memory
mapping। 7. Page fault handling।

Requirements: - Overflow-checked arithmetic। - Allocation failure
handling। - Page permission separation। - W\^X policy। - Guard pages
যেখানে উপযুক্ত। - Debug allocation tracking। - Ownership/lifetime
documentation।

### 9.4 ZERO-LOCK --- Synchronization Engine

-   Atomic primitives।
-   Memory ordering rules।
-   Lock hierarchy।
-   Interrupt-safe locking rules।
-   Debug deadlock detection।
-   Lock contention metrics।

Lock-free structure কেবল correctness ও performance যাচাইয়ের পর গ্রহণ করতে
হবে।

### 9.5 PULSE --- Resource Accounting

Per-task ও per-service CPU, memory, I/O, IPC, fault এবং restart counter
রাখবে। Accounting overhead মাপতে হবে।

### 9.6 NEXUS --- Process and Execution

-   Process/thread model।
-   Address-space association।
-   Syscall dispatch।
-   User-mode transition।
-   Process exit cleanup।
-   Native executable loader।

### 9.7 AEGIS --- Fault Management

-   Kernel invariant violation হলে controlled panic।
-   User process fault হলে process containment।
-   Isolated service restart।
-   Fault record।
-   Recovery eligibility check।

Corrupted state অন্ধভাবে পুনরায় ব্যবহার করা যাবে না।

### 9.8 TIME-X --- Timing

-   Monotonic clock।
-   Wall clock।
-   Timer source abstraction।
-   Deadline ও timeout।
-   Timer jitter measurement।

### 9.9 VECTRA --- Parallel Execution

-   Work queue।
-   Per-CPU data।
-   SMP coordination।
-   Work stealing research।
-   Race detection tests।

### 9.10 CORE-MAP --- Hardware Abstraction

-   CPU feature discovery।
-   Interrupt controller interface।
-   Timer interface।
-   MMIO/port access abstraction।
-   ACPI/device discovery।
-   SMP startup interface।

প্রথমে x86-64; পরে ARM64 ও RISC-V port।

### 9.11 RECLAIM --- Resource Reclamation

-   Process cleanup।
-   Handle close।
-   Memory unmap।
-   Deferred destruction।
-   Resource quota।
-   Leak diagnostics।

### 9.12 SECURA --- Security

-   Capability assignment।
-   Least privilege।
-   Module signature policy।
-   Handle validation।
-   Permission audit।
-   Revocation।

### 9.13 EVOLVE --- Adaptive Policy

-   Telemetry analysis।
-   Bounded policy parameters।
-   Configuration validation।
-   Rollback।
-   Benchmark comparison।

প্রথম সংস্করণে self-modifying kernel code নিষিদ্ধ।

### 9.14 OMNIS --- Cost Estimation

-   Offline workload profile।
-   CPU/memory/I/O cost estimate।
-   Confidence range।
-   Estimate error tracking।
-   Scheduler hint integration research।

ভুল estimate যেন correctness বা fairness নষ্ট করতে না পারে।

------------------------------------------------------------------------

# PART VII --- AFS AND SERVICES

## 10. AbantoFS Integration

AFS হলো ABANTO OS-এর Native Filesystem। Kernel ও AFS-এর মধ্যে versioned
storage boundary থাকবে।

``` text
Application
    |
Native File API
    |
VFS / Namespace Interface
    |
AFS Core or AFS Service
    |
Block Device Interface
    |
Storage Driver
    |
Physical Storage
```

প্রাথমিক ধাপ: 1. Read-only AFS image discovery। 2. Superblock validation।
3. Bounds ও metadata validation। 4. File read। 5. Corruption rejection।
6. পরে transactional write এবং crash-consistency।

AFS-এর পূর্বনির্ধারিত on-disk format ও LBA layout আলাদা specification
অনুযায়ী সংরক্ষণ করতে হবে। Kernel modularization-এর কারণে AFS format অকারণে
বদলানো যাবে না।

## 11. User-Space Services

যেখানে সম্ভব, নিচেরগুলো user-space service হবে: - Network stack। - Complex
device drivers। - AFS service (design feasibility অনুযায়ী)। - Audio
service। - Graphics service। - Compatibility runtime। - System
management service।

Service communication-এর জন্য IPC, capability এবং resource quota ব্যবহার
হবে।

------------------------------------------------------------------------

# PART VIII --- BOOT AND HARDWARE

## 12. BIOS and UEFI Boot

``` text
BIOS:
Firmware -> Boot Sector -> Stage 2 -> Kernel Loader

UEFI:
UEFI Firmware -> EFI Loader -> Kernel Loader

Common:
Validate Boot Info
 -> CPU/Mode Setup
 -> Minimal Memory
 -> Interrupt Foundation
 -> Timer
 -> Core Registry
 -> Load Early Modules
 -> Start Scheduler
 -> Start Essential Services
 -> Mount AFS
 -> Start User Environment
```

Boot Information Structure-এ version, memory map, framebuffer, ACPI
data, boot device এবং loader identity থাকবে।

BIOS ও UEFI path একই documented Kernel Entry Contract অনুসরণ করবে।

## 13. Hardware Targets

  Target       Priority   Status
  ------------ ---------- -------------------------------
  x86-64       First      Initial implementation target
  ARM64        Later      Porting target
  RISC-V 64    Later      Porting target
  32-bit x86   Optional   Resource/legacy research

"যেকোনো PC" support করতে হলে প্রতিটি CPU, chipset, firmware, storage
controller, GPU ও network adapter-এর জন্য driver এবং compatibility test
প্রয়োজন। Hardware list ছাড়া universal support দাবি করা যাবে না।

------------------------------------------------------------------------

# PART IX --- SOURCE TREE

## 14. Complete Proposed Repository

``` text
ETERNITY-X/
├── README.md
├── KERNEL_GUIDE.bn.md
├── LICENSE
├── Makefile
├── build/
├── boot/
│   ├── bios/
│   └── uefi/
├── core/
│   ├── entry/
│   ├── panic/
│   ├── init/
│   ├── module_manager/
│   ├── module_registry/
│   ├── dependency_engine/
│   ├── version_manager/
│   ├── security_manager/
│   ├── event_bus/
│   └── resource_accounting/
├── interfaces/
│   ├── kernel_api/
│   ├── module_api/
│   ├── driver_api/
│   ├── ipc_api/
│   ├── storage_api/
│   └── abi/
├── modules/
│   ├── core/
│   │   └── eon/
│   ├── memory/
│   │   └── memx/
│   ├── scheduler/
│   │   └── qflow/
│   ├── synchronization/
│   │   └── zerolock/
│   ├── process/
│   │   └── nexus/
│   ├── fault/
│   │   └── aegis/
│   ├── timing/
│   │   └── timex/
│   ├── resource/
│   │   ├── pulse/
│   │   └── reclaim/
│   ├── parallel/
│   │   └── vectra/
│   ├── hardware/
│   │   └── coremap/
│   ├── security/
│   │   └── secura/
│   ├── policy/
│   │   ├── evolve/
│   │   └── omnis/
│   ├── filesystem/
│   │   └── afs/
│   ├── networking/
│   ├── graphics/
│   ├── audio/
│   ├── compatibility/
│   └── drivers/
├── hal/
│   ├── x86_64/
│   ├── arm64/
│   └── riscv64/
├── userland/
│   ├── init/
│   ├── runtime/
│   └── services/
├── sdk/
├── tools/
│   ├── module_builder/
│   ├── module_inspector/
│   ├── module_validator/
│   ├── module_signer/
│   ├── module_manager/
│   └── benchmark/
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── boot/
│   ├── lifecycle/
│   ├── security/
│   ├── stress/
│   ├── fault_injection/
│   └── compatibility/
├── docs/
│   ├── architecture/
│   ├── adr/
│   ├── api/
│   ├── abi/
│   ├── boot/
│   ├── security/
│   ├── testing/
│   └── benchmarks/
└── scripts/
```

### 14.1 Auto Discovery Rule

নতুন directory দেখা গেলেই module execute করা যাবে না।

Discovery pipeline: 1. Package scanner candidate খুঁজবে। 2. Manifest
parser schema validate করবে। 3. Integrity/signature verifier package
যাচাই করবে। 4. Dependency resolver graph তৈরি করবে। 5. Policy engine
permission নির্ধারণ করবে। 6. Validator compatibility ও declared tests
যাচাই করবে। 7. Administrator/system policy activation অনুমোদন করবে। 8.
Module Manager lifecycle শুরু করবে।

প্রতিটি stage log করবে। Untrusted module default-এ inactive থাকবে।

------------------------------------------------------------------------

# PART X --- DEVELOPMENT ROADMAP

## 15. Staged Implementation

### Stage 0 --- Architecture Freeze

Deliverables: - Architecture Decision Records। - Core/module boundary। -
Boot contract। - Module manifest schema। - Kernel/module ABI draft। -
Security model।

Exit criteria: - প্রতিটি interface documented। - Dependency graph
acyclic। - Class A/B/C/D policy নির্ধারিত।

### Stage 1 --- Bootable Skeleton

Deliverables: - BIOS loader। - UEFI loader। - Kernel entry। - Serial
logging। - Panic handler। - QEMU scripts।

Exit: - BIOS ও UEFI boot repeatable। - Failure diagnostic পাওয়া যায়।

### Stage 2 --- Minimal Core

Deliverables: - CPU setup। - Exception handling। - Minimal physical
memory allocator। - Basic virtual memory। - Timer foundation।

Exit: - Memory boundary test। - Exception test। - Timer test।

### Stage 3 --- Modular Management Foundation

Deliverables: - Manifest parser। - Registry। - Dependency graph। -
Version validation। - Module state machine। - Signature verification
interface।

Exit: - Invalid manifest reject। - Circular dependency reject। - Unknown
API version reject। - Unsigned privileged package reject।

### Stage 4 --- First Core Engines

ক্রম: 1. MEM-X foundation। 2. ZERO-LOCK primitives। 3. TIME-X। 4. Q-FLOW।
5. NEXUS। 6. PULSE। 7. RECLAIM।

Exit: - Thread scheduling। - Resource cleanup। - Memory stress tests। -
Race/deadlock diagnostics।

### Stage 5 --- Service and Isolation

Deliverables: - User address space। - System call API। - IPC। -
Capability handles। - User-space service manager।

Exit: - Invalid handle rejection। - Process fault containment। - Service
restart cleanup।

### Stage 6 --- AFS and Drivers

Deliverables: - Block device API। - AFS read-only integration। - Basic
storage driver। - Device discovery।

Exit: - Valid AFS image read। - Corrupt metadata reject। - Storage fault
containment।

### Stage 7 --- Safe Module Update

Deliverables: - Module staging। - Quiescence protocol। - Reference
tracking। - Rollback। - Health check।

Exit: - Failed update rollback। - Busy module unload reject। - Resource
leak test। - API compatibility test।

### Stage 8 --- SMP and Performance

Deliverables: - Multi-core startup। - Per-CPU state। - Parallel work
queue। - Scheduler benchmark।

Exit: - Race test। - Scaling test। - Latency distribution report।

### Stage 9 --- Compatibility and Release

Deliverables: - Native SDK। - Installer। - Recovery environment। -
Compatibility runtime research। - Release signing।

Exit: - Clean install। - Regression suite। - Security review। -
Reproducible build।

------------------------------------------------------------------------

# PART XI --- TESTING AND QUALITY

## 16. Required Test Matrix

  -----------------------------------------------------------------------
  Domain                  Test                    Acceptance Criteria
  ----------------------- ----------------------- -----------------------
  Boot                    BIOS/UEFI repeated boot কোনো unexplained boot
                                                  failure নয়

  Manifest                Malformed JSON/schema   Reject

  Signature               Modified package        Reject

  Dependency              Missing/circular        Reject with diagnostic
                          dependency              

  Version                 Incompatible API        Reject safely

  Lifecycle               Init failure            Reverse cleanup

  Lifecycle               Busy unload             Unload blocked

  Memory                  Allocate/free stress    Outstanding allocations
                                                  baseline-এ ফেরে

  Memory                  Invalid mapping         Controlled
                                                  rejection/fault

  Scheduler               Thread stress           Lost/corrupted task নয়

  IPC                     Invalid handle/message  Reject

  Security                Excess capability       Deny
                          request                 

  AFS                     Corrupt metadata        Safe error

  Fault                   User service crash      Kernel core সচল থাকে

  Update                  New version failure     Rollback

  SMP                     Parallel stress         Race report শূন্য হওয়া
                                                  লক্ষ্য

  Resource                Long-duration test      Unexplained unbounded
                                                  growth নয়
  -----------------------------------------------------------------------

একটি test pass মানেই সব পরিস্থিতিতে bug-free নয়। Test coverage, duration,
hardware এবং known limitations রিপোর্ট করতে হবে।

## 17. Benchmark Protocol

প্রতিটি benchmark report-এ লিখতে হবে: - Hardware model। - CPU features। -
RAM size/type। - Storage type। - Firmware version। - Kernel commit। -
Compiler/linker version। - Build flags। - Test workload। - Warm-up
policy। - Run count। - Median, p95, p99 এবং variance। - Idle/peak CPU ও
RAM। - Power data, যদি নির্ভরযোগ্য হয়।

Required metrics: - Boot time। - Idle CPU। - Idle RAM। - Context switch
latency। - Syscall latency। - IPC latency। - Allocation/free
throughput। - File I/O throughput। - Process startup time। - Peak
memory। - Long-duration resource growth।

অন্য OS-এর সঙ্গে তুলনা করতে হলে একই Hardware, একই workload এবং comparable
configuration ব্যবহার করতে হবে।

------------------------------------------------------------------------

# PART XII --- CODING AND SECURITY RULES

## 18. Coding Standards

1.  প্রতিটি Module-এর public API ও dependency documented।
2.  Allocation failure handle করতে হবে।
3.  User data ও disk metadata untrusted।
4.  Kernel/user pointer boundary validate করতে হবে।
5.  Interrupt handler সংক্ষিপ্ত রাখতে হবে।
6.  Blocking operation interrupt context-এ নিষিদ্ধ।
7.  Lock ordering লিখিত থাকতে হবে।
8.  Privileged module-এ unsafe operation review করতে হবে।
9.  Debug build-এ assertions ও diagnostics চালু রাখতে হবে।
10. Build reproducible করতে হবে।
11. প্রতিটি Module-এর unit ও integration test থাকতে হবে।
12. API change হলে migration note লিখতে হবে।
13. Module নিজে privilege বাড়াতে পারবে না।
14. Runtime code loading signature ও policy ছাড়া নিষিদ্ধ।
15. Core-critical module unload করা যাবে না।

## 19. Language Strategy

-   Rust: memory-safe subsystem যেখানে freestanding target support
    উপযুক্ত।
-   C: low-level interfaces ও প্রয়োজনীয় systems code।
-   Assembly: boot entry, context switch এবং ছোট architecture-specific
    অংশ।

Toolchain policy: - Freestanding target। - Linker script। - Calling
convention। - Stack alignment। - Interrupt ABI। - Red-zone policy
(x86-64)। - Panic/abort strategy। - Reproducible build।

কোনো ভাষাই নিজে থেকে bug-free Kernel নিশ্চিত করে না।

------------------------------------------------------------------------

# PART XIII --- FIRST PROTOTYPE

## 20. ETERNITY-X v0.1 Definition of Done

-   [ ] BIOS boot।
-   [ ] UEFI boot।
-   [ ] Serial log।
-   [ ] Panic handler।
-   [ ] CPU exception handling।
-   [ ] Physical memory allocator।
-   [ ] Basic virtual memory।
-   [ ] Kernel heap allocate/free।
-   [ ] Timer।
-   [ ] At least two kernel threads।
-   [ ] Basic scheduler।
-   [ ] Module manifest parser।
-   [ ] Static module registry।
-   [ ] Dependency validation।
-   [ ] Module signature verification design।
-   [ ] QEMU automated test।
-   [ ] Reproducible build instructions।

প্রথম prototype-এ signed, statically linked বা boot-time modules দিয়ে শুরু
করা যেতে পারে। Runtime hot loading পরবর্তী পর্যায়ে যোগ হবে।

## 21. First Working Module Set

প্রথম Bootable Kernel-এর জন্য বাস্তবসম্মত ন্যূনতম set:

  Order   Component        Initial State
  ------- ---------------- --------------------------
  1       EON              Built-in
  2       CORE-MAP         Built-in x86-64
  3       MEM-X            Core-resident foundation
  4       ZERO-LOCK        Core primitive
  5       TIME-X           Core timer
  6       Q-FLOW           Initial scheduler
  7       NEXUS            Kernel threads
  8       PULSE            Basic accounting
  9       RECLAIM          Basic cleanup
  10      Module Manager   Static registry first

AFS, Networking, Graphics, Audio এবং Compatibility পরে যোগ হবে।

------------------------------------------------------------------------

# PART XIV --- GOVERNANCE AND EVOLUTION

## 22. Architecture Decision Records

গুরুত্বপূর্ণ সিদ্ধান্ত `docs/adr/`-এ লিখতে হবে।

প্রতিটি ADR format:

``` text
Title:
Status: Proposed / Accepted / Rejected / Superseded
Context:
Decision:
Alternatives:
Security Impact:
Performance Impact:
Compatibility Impact:
Test Plan:
Consequences:
```

## 23. Long-Term Evolution

দীর্ঘমেয়াদি Kernel স্থায়িত্বের ভিত্তি হবে: - Stable public interfaces। -
Versioned ABI। - Modular drivers/services। - Documented invariants। -
Automated regression tests। - Formal verification of critical
components। - Secure update and rollback। - Hardware porting guide। -
Reproducible builds। - Long-term format compatibility।

৫০,০০০ বছর বা তার বেশি সময়ের শ্রেষ্ঠত্ব নিশ্চিত করা সম্ভব নয়। তবে
architecture এমন করা সম্ভব যাতে ভবিষ্যৎ developer নতুন hardware ও
technology-র সঙ্গে system-টি evolve করতে পারে।

------------------------------------------------------------------------

# FINAL PROJECT RULE

**একবারে একটি Module বাস্তবায়ন করবে।**

প্রতিটি Module-এর জন্য এই sequence বাধ্যতামূলক:

1.  Requirement লিখো।
2.  Interface ও invariant নির্ধারণ করো।
3.  Manifest তৈরি করো।
4.  Minimal implementation লিখো।
5.  Unit test চালাও।
6.  Integration test চালাও।
7.  Failure ও security test চালাও।
8.  Benchmark record করো।
9.  Documentation update করো।
10. তারপর Module Registry-তে release candidate হিসেবে যুক্ত করো।

শুধু নতুন directory বা source file যোগ করলেই সেটি Kernel-এ সক্রিয় হবে না।
Manifest, signature, dependency, compatibility, permission এবং explicit
activation policy পাস করতে হবে।

**Project:** ABANTO OS\
**Kernel:** ETERNITY-X\
**Architecture:** Original Modular Hybrid Kernel\
**Native Filesystem:** AbantoFS (AFS)\
**Document:** ETERNITY-X_KERNEL_GUIDE_v2.bn.md\
**Status:** Engineering specification for staged implementation.
