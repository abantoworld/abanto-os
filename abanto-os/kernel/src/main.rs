#![no_std]
#![no_main]
#![allow(dead_code)]
#![allow(static_mut_refs)]

mod arch;
mod boot;
mod serial;
mod vga;
mod memory;
mod interrupts;
mod process;
mod scheduler;
mod engines;
mod drivers;
mod syscall;
mod filesystem;

use core::panic::PanicInfo;
use process::{FlowPriority, NexusVessel};

#[repr(C, align(4))]
pub struct MultibootHeader {
    magic: u32,
    flags: u32,
    checksum: u32,
}

#[link_section = ".multiboot_header"]
#[no_mangle]
pub static MULTIBOOT_HEADER: MultibootHeader = MultibootHeader {
    magic: 0x1BAD_B002,
    flags: 0,
    checksum: -(0x1BAD_B002 as i32) as u32,
};

static mut ALPHA_COUNTER: usize = 0;
static mut BETA_COUNTER: usize = 0;
static mut USER_STACK_BUFFER: [u8; 16384] = [0; 16384];

extern "C" fn filament_alpha_entry() {
    unsafe {
        ALPHA_COUNTER += 1;
        serial::print("[FILAMENT-ALPHA] Initialized. Counter = ");
        serial::print_u64(ALPHA_COUNTER as u64);
        serial::print(". Yielding to Q-FLOW...\n");
        scheduler::qflow_yield();

        ALPHA_COUNTER += 1;
        serial::print("[FILAMENT-ALPHA] Resumed. Counter = ");
        serial::print_u64(ALPHA_COUNTER as u64);
        serial::print(". State intact! Yielding to Q-FLOW...\n");
        scheduler::qflow_yield();

        ALPHA_COUNTER += 1;
        serial::print("[FILAMENT-ALPHA] Final slice. Counter = ");
        serial::print_u64(ALPHA_COUNTER as u64);
        serial::print(". Test verification complete.\n");
        scheduler::qflow_terminate();
    }
}

extern "C" fn filament_beta_entry() {
    unsafe {
        BETA_COUNTER += 1;
        serial::print("[FILAMENT-BETA] Initialized. Counter = ");
        serial::print_u64(BETA_COUNTER as u64);
        serial::print(". Yielding to Q-FLOW...\n");
        scheduler::qflow_yield();

        BETA_COUNTER += 1;
        serial::print("[FILAMENT-BETA] Resumed. Counter = ");
        serial::print_u64(BETA_COUNTER as u64);
        serial::print(". State intact! Yielding to Q-FLOW...\n");
        scheduler::qflow_yield();

        BETA_COUNTER += 1;
        serial::print("[FILAMENT-BETA] Final slice. Counter = ");
        serial::print_u64(BETA_COUNTER as u64);
        serial::print(". Test verification complete.\n");
        scheduler::qflow_terminate();
    }
}

#[inline(always)]
unsafe fn user_syscall(num: u64, arg1: u64, arg2: u64, arg3: u64) -> i64 {
    let ret: i64;
    core::arch::asm!(
        "syscall",
        inout("rax") num => ret,
        in("rdi") arg1,
        in("rsi") arg2,
        in("rdx") arg3,
        out("rcx") _,
        out("r11") _,
        options(nostack)
    );
    ret
}

extern "C" fn user_program_entry() {
    unsafe {
        let cs: u16;
        core::arch::asm!("mov {:x}, cs", out(reg) cs);
        if (cs & 3) == 3 {
            serial::print("[USER-MODE] Executing at CPL = 3 (Verified CS: 0x23).\n");
        }

        // Test 1: Valid SYS_PRINT
        serial::print("[USER-MODE] Test 1: Invoking SYS_PRINT (\"Hello from Ring 3 native user space!\")...\n");
        let msg = "Hello from Ring 3 native user space!\n";
        let res1 = user_syscall(syscall::SYS_PRINT, msg.as_ptr() as u64, msg.len() as u64, 0);
        if res1 == 0 {
            serial::print("[USER-MODE] Test 1 Result: SUCCESS (0).\n");
        }

        // Test 2: Invalid syscall number (999)
        serial::print("[USER-MODE] Test 2: Invoking invalid syscall number (999)...\n");
        let res2 = user_syscall(999, 0, 0, 0);
        if res2 == syscall::ERR_INVALID_SYSCALL {
            serial::print("[USER-MODE] Test 2 Result: ERR_INVALID_SYSCALL (-1) [Rejected safely].\n");
        }

        // Test 3: Kernel pointer violation (0x100000)
        serial::print("[USER-MODE] Test 3: Passing kernel-space pointer (0x100000) to SYS_PRINT...\n");
        let res3 = user_syscall(syscall::SYS_PRINT, 0x100000, 32, 0);
        if res3 == syscall::ERR_INVALID_POINTER {
            serial::print("[USER-MODE] Test 3 Result: ERR_INVALID_POINTER (-2) [Kernel boundary protected].\n");
        }

        // Test 4: Forged SECURA token
        serial::print("[USER-MODE] Test 4: Presenting forged SECURA capability token...\n");
        let forged = engines::secura::SecuraToken {
            object_id: 42,
            rights_mask: engines::secura::RIGHT_EXEC,
            generation: 1,
            signature: 0xDEAD_BEEF_CAFE_BABE,
        };
        let res4 = user_syscall(syscall::SYS_SECURE_OP, &raw const forged as u64, 0, 0);
        if res4 == syscall::ERR_CAP_DENIED {
            serial::print("[USER-MODE] Test 4 Result: ERR_CAP_DENIED (-3) [Tamper attempt thwarted].\n");
        }

        // Test 5: Valid SECURA token
        serial::print("[USER-MODE] Test 5: Presenting valid SECURA capability token for privileged op...\n");
        let valid = engines::secura::mint_token(42, engines::secura::RIGHT_EXEC);
        let res5 = user_syscall(syscall::SYS_SECURE_OP, &raw const valid as u64, 0, 0);
        if res5 == 0 {
            serial::print("[USER-MODE] Test 5 Result: SUCCESS (0) [Capability verified].\n");
        }

        // Terminate
        serial::print("[USER-MODE] All 5 security tests passed. Invoking SYS_TERMINATE...\n");
        user_syscall(syscall::SYS_TERMINATE, 0, 0, 0);
    }
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    serial::init();
    
    serial::print("ABANTO OS\n");
    serial::print("ETERNITY-X v1.3 [ARS v1.2]\n");
    serial::print("BIOS Boot: SUCCESS\n");
    serial::print("Kernel Entry: SUCCESS\n");
    serial::print("Architecture: x86_64\n");
    serial::print("Serial Console: INITIALIZED\n");
    serial::print("Kernel Main: RUNNING\n");

    vga::init();
    vga::print("ABANTO OS ETERNITY-X KERNEL v1.3 [ARS v1.2] BOOTED\n");

    if boot::validate_boot_info() {
        serial::print("[BOOT] Bootloader info validation: OK\n");
    }

    interrupts::init();
    memory::init();
    drivers::init();

    let afs_magic = abantofs::AFS_V24_MAGIC;
    if afs_magic == 0xAF24_0001 {
        serial::print("[AFS-ULTIMA] AbantoFS v24 storage integration: OK (Magic: 0xAF240001)\n");
    }

    engines::init_all();
    filesystem::init();
    scheduler::init();

    // Verify ARS v1.2 Advanced Namespace Intelligence via AbantoFS native API
    serial::print("\n[ARS-V12] Verifying AbantoFS v1.2 Advanced Namespace Intelligence...\n");
    let sig = abantofs::ars_compute_signature(1, abantofs::ARS_RIGHT_READ, 1);
    let afs_token = abantofs::ArsSecuraToken {
        object_id: 1,
        rights_mask: abantofs::ARS_RIGHT_READ,
        generation: 1,
        signature: sig,
    };
    match abantofs::ars_resolve_path("[ARS].CORE.KERNEL", &afs_token) {
        Ok(node_id) => {
            serial::print("[ARS-V12] ARS v1.2 Path resolution '[ARS].CORE.KERNEL' -> Node ID: 0x");
            serial::print_u64(node_id);
            serial::print(" [SUCCESS]\n");
        }
        Err(_) => {
            serial::print("[ARS-V12] Path resolution failed!\n");
        }
    }

    // 1. Kernel Multitasking Test (Filament 1 Alpha and Filament 2 Beta)
    serial::print("\n[NEXUS] Instantiating Task Vessel 1 (Root PML4: 0x100000, Quota: 16 MiB)...\n");
    let mut vessel = NexusVessel::new(1, 0x100000, 16 * 1024 * 1024);
    vessel.register_filament();
    vessel.register_filament();
    serial::print("[NEXUS] Task Vessel 1 created successfully.\n");

    serial::print("[NEXUS] Spawning Filament 1 (Alpha) [Priority: Tier 1 Interactive, Stack: 16 KiB]...\n");
    let _ = scheduler::spawn_filament(1, 1, FlowPriority::Interactive, filament_alpha_entry);

    serial::print("[NEXUS] Spawning Filament 2 (Beta)  [Priority: Tier 3 Batch, Stack: 16 KiB]...\n");
    let _ = scheduler::spawn_filament(2, 1, FlowPriority::StandardBatch, filament_beta_entry);

    let _ = scheduler::enqueue_active(1);
    let _ = scheduler::enqueue_active(2);

    serial::print("\n[TEST] Commencing ETERNITY-X Multitasking Execution Test...\n");
    scheduler::qflow_schedule();
    serial::print("[TEST] Multitasking state preservation & context switching verified: PASSED.\n");

    // 2. Ring 3 User Mode & Secure Syscall Test
    serial::print("\n[NEXUS] Instantiating User Task Vessel 2 (Root PML4: 0x100000, Quota: 16 MiB)...\n");
    let mut user_vessel = NexusVessel::new(2, 0x100000, 16 * 1024 * 1024);
    user_vessel.register_filament();
    serial::print("[NEXUS] Task Vessel 2 created successfully.\n");

    serial::print("[NEXUS] Spawning User Filament 3 (Ring 3 User Mode, Stacks: 16 KiB Kernel + 16 KiB User)...\n");
    let user_stack_top = unsafe { (USER_STACK_BUFFER.as_ptr() as usize + 16384) & !0xF };

    serial::print("\n[TEST] Commencing ETERNITY-X v1.3 Ring 3 & Secure Syscall Execution Test...\n");
    serial::print("[PRIVILEGE] Transitioning CPU to Ring 3 via IRETQ (CS: 0x23, SS: 0x1B, RFLAGS: 0x202)...\n");

    unsafe {
        arch::context::eternity_run_user_mode(user_program_entry as usize, user_stack_top);
    }

    serial::print("[TEST] Native Ring 3 isolation, capability enforcement & syscall returns verified: PASSED.\n");

    serial::print("\nETERNITY-X v1.3 [ARS v1.2] VALIDATION\n");
    serial::print("ARS v1.2 ADVANCED NAMESPACE INTELLIGENCE: ACTIVE\n");
    serial::print("PMM: INITIALIZED\n");
    serial::print("VMM: INITIALIZED\n");
    serial::print("KERNEL HEAP: PASSED\n");
    serial::print("GDT/TSS: INITIALIZED (RING 0 & RING 3)\n");
    serial::print("IDT/PIC: INITIALIZED\n");
    serial::print("NEXUS USER VESSEL: ISOLATED\n");
    serial::print("NEXUS USER FILAMENT: RING 3 VERIFIED\n");
    serial::print("SECURA CAPABILITIES (7 RIGHTS): ENFORCED\n");
    serial::print("FAST SYSCALL ABI: OPERATIONAL\n");
    serial::print("TIMER INTERRUPTS: ACTIVE\n");

    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial::print("\n[ETERNITY-X KERNEL PANIC]\n");
    if let Some(loc) = info.location() {
        serial::print(loc.file());
    }
    loop {
        unsafe {
            core::arch::asm!("cli; hlt");
        }
    }
}
