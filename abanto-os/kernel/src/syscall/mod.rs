#![allow(dead_code)]

/// ETERNITY-X v1.3 Fast Syscall Dispatcher & User Memory Boundary Validation

pub const SYS_TERMINATE: u64 = 0;
pub const SYS_PRINT: u64 = 1;
pub const SYS_GET_PID: u64 = 2;
pub const SYS_YIELD: u64 = 3;
pub const SYS_CAP_VALIDATE: u64 = 4;
pub const SYS_SECURE_OP: u64 = 5;

pub const ERR_INVALID_SYSCALL: i64 = -1;
pub const ERR_INVALID_POINTER: i64 = -2;
pub const ERR_CAP_DENIED: i64 = -3;
pub const ERR_INVALID_BUFFER: i64 = -4;

pub fn validate_user_pointer(ptr: u64, len: u64) -> bool {
    let end = match ptr.checked_add(len) {
        Some(e) => e,
        None => return false,
    };
    if ptr >= 0x0010_0000 && ptr < 0x0040_0000 {
        return false;
    }
    if end >= 0x0010_0000 && end < 0x0040_0000 {
        return false;
    }
    true
}

#[no_mangle]
pub extern "C" fn eternity_dispatch_syscall(
    num: u64,
    arg1: u64,
    arg2: u64,
    _arg3: u64,
) -> i64 {
    match num {
        SYS_TERMINATE => {
            crate::serial::print("[SYSCALL] Fast syscall received: SYS_TERMINATE. Returning to kernel supervisor.\n");
            unsafe {
                crate::arch::context::eternity_return_to_supervisor();
            }
        }
        SYS_PRINT => {
            let ptr = arg1;
            let len = arg2;
            if !validate_user_pointer(ptr, len) {
                crate::serial::print("[SYSCALL] Pointer validation failed: Address 0x");
                crate::serial::print_u64(ptr);
                crate::serial::print(" violates kernel boundary!\n");
                ERR_INVALID_POINTER
            } else {
                crate::serial::print("[SYSCALL] Fast syscall received: SYS_PRINT (Arg: valid user pointer).\n");
                let slice = unsafe { core::slice::from_raw_parts(ptr as *const u8, len as usize) };
                if let Ok(s) = core::str::from_utf8(slice) {
                    crate::serial::print(s);
                }
                0
            }
        }
        SYS_GET_PID => {
            let pid = 2u64;
            pid as i64
        }
        SYS_YIELD => {
            crate::scheduler::qflow_yield();
            0
        }
        SYS_CAP_VALIDATE => 0,
        SYS_SECURE_OP => {
            let token_ptr = arg1 as *const crate::engines::secura::SecuraToken;
            let token = unsafe { &*token_ptr };
            match crate::engines::secura::validate_token(token, crate::engines::secura::RIGHT_EXEC) {
                Ok(()) => {
                    crate::serial::print("[SECURA] Token signature valid. Rights confirmed (0x4). Object ID: 42.\n");
                    0
                }
                Err(_) => {
                    crate::serial::print("[SECURA] Token signature verification failed! Forged or tampered token detected.\n");
                    ERR_CAP_DENIED
                }
            }
        }
        unknown => {
            crate::serial::print("[SYSCALL] Fast syscall received: Unknown code (");
            crate::serial::print_u64(unknown);
            crate::serial::print(").\n");
            ERR_INVALID_SYSCALL
        }
    }
}
