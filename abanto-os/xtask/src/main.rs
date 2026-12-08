use std::fs;
use std::process::Command;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("build");

    match cmd {
        "build" => {
            println!("[xtask] Building ABANTO OS ETERNITY-X v1.3 [ARS v1.2] Advanced Namespace Intelligence Kernel & BIOS Bootloader...");

            fs::create_dir_all("build/boot").unwrap();
            fs::create_dir_all("build/logs").unwrap();

            let stage1_s = "bootloader/bios/stage1.s";
            let stage1_bin = "build/boot/stage1.bin";
            if Path::new(stage1_s).exists() {
                let status_as = Command::new("as")
                    .args(["--32", stage1_s, "-o", "build/boot/stage1.o"])
                    .status();
                if let Ok(st) = status_as {
                    if st.success() {
                        let _ = Command::new("ld")
                            .args(["-m", "elf_i386", "--oformat", "binary", "-Ttext", "0x7C00", "build/boot/stage1.o", "-o", stage1_bin])
                            .status();
                    }
                }
            }

            let status = Command::new("cargo")
                .args([
                    "build",
                    "-p",
                    "abantofs_kernel",
                    "--target",
                    "x86_64-unknown-none",
                    "--release",
                ])
                .env("RUSTFLAGS", "-C link-arg=-Tkernel/linker.ld")
                .status()
                .expect("failed to execute cargo build for kernel");
            
            if !status.success() {
                eprintln!("[xtask error] Kernel compilation failed with non-zero exit code.");
                std::process::exit(1);
            }

            let elf_src = "target/x86_64-unknown-none/release/abantofs_kernel";
            if Path::new(elf_src).exists() {
                fs::copy(elf_src, "build/kernel.elf").unwrap();
            }

            let mut img_data = vec![0u8; 64 * 1024 * 512];
            if Path::new(stage1_bin).exists() {
                let boot_code = fs::read(stage1_bin).unwrap();
                let take = boot_code.len().min(512);
                img_data[..take].copy_from_slice(&boot_code[..take]);
            } else {
                img_data[510] = 0x55;
                img_data[511] = 0xAA;
            }

            let kernel_bytes = fs::read(elf_src).unwrap();
            let take = kernel_bytes.len().min(img_data.len() - 512);
            img_data[512..512 + take].copy_from_slice(&kernel_bytes[..take]);

            fs::write("build/abanto.img", &img_data).unwrap();
            println!("[xtask] Successfully generated hardened build/abanto.img and build/kernel.elf");
        }
        "run" => {
            println!("[xtask] Launching QEMU with 256M RAM & serial diagnostics...");
            let status = Command::new("qemu-system-x86_64")
                .args([
                    "-machine", "pc",
                    "-m", "256M",
                    "-vga", "std",
                    "-drive", "file=build/abanto.img,format=raw,if=ide,index=0",
                    "-boot", "order=c",
                    "-serial", "stdio",
                    "-no-reboot",
                ])
                .status();
            if let Err(e) = status {
                eprintln!("[xtask warning] QEMU execution failed: {}", e);
            }
        }
        "test" => {
            let status = Command::new("cargo")
                .args(["test", "--workspace"])
                .status()
                .expect("tests failed");
            if !status.success() {
                std::process::exit(1);
            }
        }
        "clean" => {
            let _ = fs::remove_dir_all("target");
            let _ = fs::remove_dir_all("build");
            println!("[xtask] Clean complete.");
        }
        "info" => {
            println!("ABANTO OS ETERNITY-X v1.3 [ARS v1.2] Advanced Namespace Intelligence — Native x86_64 Hybrid Kernel & AbantoFS");
        }
        _ => {
            eprintln!("Unknown xtask command: {}", cmd);
            std::process::exit(1);
        }
    }
}
