pub mod ars;

pub use ars::{parse_ars_path, resolve_ars_node, ArsError, ArsParsedPath};

pub fn init() {
    crate::serial::print("[ARS] ABANTO Root Space logical namespace engine active.\n");
}
