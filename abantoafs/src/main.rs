#![no_std]
#![no_main]

#[path = "arch.rs"]
pub mod arch;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    arch::kernel_main();
}
