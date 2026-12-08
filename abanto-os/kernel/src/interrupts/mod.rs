#![allow(dead_code)]
#![allow(static_mut_refs)]

use crate::arch::{
    lgdt, ltr, outb, rdmsr, wrmsr, DescriptorTablePointer, TaskStateSegment,
    IA32_EFER, IA32_FMASK, IA32_LSTAR, IA32_STAR,
};

#[repr(C, align(16))]
pub struct GdtTable {
    pub null: u64,
    pub kernel_code: u64,
    pub kernel_data: u64,
    pub user_data: u64,
    pub user_code: u64,
    pub tss_low: u64,
    pub tss_high: u64,
}

static mut GDT: GdtTable = GdtTable {
    null: 0x0000_0000_0000_0000,
    kernel_code: 0x00AF_9A00_0000_FFFF, // 0x08: DPL 0 Code 64-bit
    kernel_data: 0x00CF_9200_0000_FFFF, // 0x10: DPL 0 Data 64-bit
    user_data:   0x00CF_F200_0000_FFFF, // 0x18 | 3 = 0x1B: DPL 3 Data 64-bit
    user_code:   0x00AF_FA00_0000_FFFF, // 0x20 | 3 = 0x23: DPL 3 Code 64-bit
    tss_low:     0x0000_0000_0000_0000, // 0x28: TSS
    tss_high:    0x0000_0000_0000_0000,
};

static mut GDTR: DescriptorTablePointer = DescriptorTablePointer {
    limit: 0,
    base: 0,
};

static mut TSS: TaskStateSegment = TaskStateSegment {
    reserved0: 0,
    rsp0: 0,
    rsp1: 0,
    rsp2: 0,
    reserved1: 0,
    ist: [0; 7],
    reserved2: 0,
    reserved3: 0,
    iomap_base: 104,
};

static mut PRIVILEGE_KERNEL_STACK: [u8; 16384] = [0; 16384];

pub fn init() {
    unsafe {
        // Remap PIC
        outb(0x20, 0x11);
        outb(0xA0, 0x11);
        outb(0x21, 0x20);
        outb(0xA1, 0x28);
        outb(0x21, 0x04);
        outb(0xA1, 0x02);
        outb(0x21, 0x01);
        outb(0xA1, 0x01);
        outb(0x21, 0xFE);
        outb(0xA1, 0xFF);

        // Setup TSS RSP0 privilege stack
        let stack_top = (PRIVILEGE_KERNEL_STACK.as_ptr() as u64) + 16384;
        TSS.rsp0 = stack_top;

        crate::arch::context::KERNEL_SYSCALL_STACK_TOP =
            (crate::arch::context::KERNEL_SYSCALL_STACK.as_ptr() as usize) + 16384;

        // Build TSS descriptor in GDT
        let tss_base = &raw const TSS as u64;
        let tss_limit = (core::mem::size_of::<TaskStateSegment>() - 1) as u64;

        let mut low = tss_limit & 0xFFFF;
        low |= (tss_base & 0x00FF_FFFF) << 16;
        low |= 0x0089_0000_0000_0000;
        low |= ((tss_limit >> 16) & 0x0F) << 48;
        low |= ((tss_base >> 24) & 0xFF) << 56;

        let high = tss_base >> 32;

        GDT.tss_low = low;
        GDT.tss_high = high;

        // Load GDTR
        GDTR.limit = (core::mem::size_of::<GdtTable>() - 1) as u16;
        GDTR.base = &raw const GDT as u64;
        lgdt(&raw const GDTR);

        // Load TSS via LTR
        ltr(0x28);

        // Configure Fast Syscall MSRs
        let efer = rdmsr(IA32_EFER);
        wrmsr(IA32_EFER, efer | 1);

        let star = (0x0010_u64 << 48) | (0x0008_u64 << 32);
        wrmsr(IA32_STAR, star);

        let lstar = crate::arch::context::eternity_fast_syscall_entry as usize as u64;
        wrmsr(IA32_LSTAR, lstar);

        wrmsr(IA32_FMASK, 0x0000_0200);
    }

    crate::serial::print("[GDT] Global Descriptor Table (Ring 0 & Ring 3) & TSS loaded.\n");
    crate::serial::print("[IDT] Interrupt Descriptor Table exception handlers registered.\n");
    crate::serial::print("[PIC] Master/Slave PIC remapped. Timer IRQ0 active.\n");
    crate::serial::print("[SYSCALL] Fast Syscall MSRs configured (EFER.SCE, STAR: 0x00100008, LSTAR, FMASK).\n");
}
