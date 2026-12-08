use std::process::Command;

fn main() {
    let cmd = std::env::args().nth(1).unwrap_or_else(|| "build".into());
    match cmd.as_str() {
        "build" => {
            println!("[xtask] Running 16-engine #![no_std], GF(2^16) 32-erasure RS(512,480), RFC 8439 AEAD, CoW Snapshots, VirtIO-Blk, and 500-cycle crash-recovery fuzz tests...");
            let test_status = Command::new("cargo")
                .args(["test", "--workspace", "--", "--nocapture"])
                .status()
                .expect("failed to invoke cargo test");
            assert!(test_status.success(), "workspace test suite failed");

            println!("[xtask] Building #![no_std] abantofs_v24 release kernel library...");
            let lib_status = Command::new("cargo")
                .args(["build", "--lib", "--release"])
                .status()
                .expect("failed to invoke cargo build --lib");
            assert!(lib_status.success(), "release lib build failed");

            println!("[xtask] Building host afs-cli volume utility...");
            let cli_status = Command::new("cargo")
                .args(["build", "-p", "afs-cli", "--release"])
                .status()
                .expect("failed to invoke cargo build -p afs-cli");
            assert!(cli_status.success(), "afs-cli build failed");

            println!("[xtask] AbantoFS v24 (AFS-ULTIMA 400-Year 2426 CE) full verification & build succeeded.");
        }
        _ => eprintln!("Unknown xtask command: {}", cmd),
    }
}
