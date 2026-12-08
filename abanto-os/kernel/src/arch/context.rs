/// ETERNITY-X v1.3 Hardware Context Switch, Fast Syscall & Privilege Transition Assembly

use core::arch::global_asm;

#[no_mangle]
pub static mut KERNEL_SYSCALL_STACK: [u8; 16384] = [0; 16384];
#[no_mangle]
pub static mut KERNEL_SYSCALL_STACK_TOP: usize = 0;
#[no_mangle]
pub static mut KERNEL_SAVED_USER_RSP: usize = 0;
#[no_mangle]
pub static mut SUPERVISOR_SAVED_RSP: usize = 0;

global_asm!(
    ".global eternity_switch_context",
    "eternity_switch_context:",
    "    pushfq",
    "    push rbp",
    "    push rbx",
    "    push r12",
    "    push r13",
    "    push r14",
    "    push r15",
    "    mov [rdi], rsp",
    "    mov rsp, rsi",
    "    pop r15",
    "    pop r14",
    "    pop r13",
    "    pop r12",
    "    pop rbx",
    "    pop rbp",
    "    popfq",
    "    ret",

    ".global eternity_run_user_mode",
    "eternity_run_user_mode:",
    "    pushfq",
    "    push rbp",
    "    push rbx",
    "    push r12",
    "    push r13",
    "    push r14",
    "    push r15",
    "    mov [rip + SUPERVISOR_SAVED_RSP], rsp",
    "    push 0x1B",          // User SS (DPL=3)
    "    push rsi",           // User RSP
    "    push 0x202",         // User RFLAGS (IF=1)
    "    push 0x23",          // User CS (DPL=3)
    "    push rdi",           // User RIP
    "    iretq",

    ".global eternity_return_to_supervisor",
    "eternity_return_to_supervisor:",
    "    mov rsp, [rip + SUPERVISOR_SAVED_RSP]",
    "    pop r15",
    "    pop r14",
    "    pop r13",
    "    pop r12",
    "    pop rbx",
    "    pop rbp",
    "    popfq",
    "    ret",

    ".global eternity_fast_syscall_entry",
    "eternity_fast_syscall_entry:",
    "    mov [rip + KERNEL_SAVED_USER_RSP], rsp",
    "    mov rsp, [rip + KERNEL_SYSCALL_STACK_TOP]",
    "    push rcx",
    "    push r11",
    "    push rbp",
    "    push rbx",
    "    push r12",
    "    push r13",
    "    push r14",
    "    push r15",
    "    mov rcx, rdx",
    "    mov rdx, rsi",
    "    mov rsi, rdi",
    "    mov rdi, rax",
    "    call eternity_dispatch_syscall",
    "    pop r15",
    "    pop r14",
    "    pop r13",
    "    pop r12",
    "    pop rbx",
    "    pop rbp",
    "    pop r11",
    "    pop rcx",
    "    mov rsp, [rip + KERNEL_SAVED_USER_RSP]",
    "    sysretq",
);

extern "C" {
    pub fn eternity_switch_context(prev_sp: *mut usize, next_sp: usize);
    pub fn eternity_run_user_mode(user_entry: usize, user_sp: usize);
    pub fn eternity_return_to_supervisor() -> !;
    pub fn eternity_fast_syscall_entry();
}
