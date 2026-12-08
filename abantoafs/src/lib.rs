#![no_std]

#[path = "../drivers/block_device.rs"]
pub mod drivers;

#[path = "../drivers/virtio_blk.rs"]
pub mod virtio_blk;

#[path = "../afs/mod.rs"]
pub mod afs;

pub const AFS_V24_MAGIC_SUPERBLOCK: u32 = 0xAF24_0001;
pub const AFS_V24_MAGIC_ULTIMA: u32 = 0xCE24_0000;
pub const AFS_V24_FORMAT_VERSION: u16 = 0x2400;
pub const AFS_V24_DATA_START_LBA: u64 = 32768;
pub const AFS_V24_DB_START_LBA: u64 = 24_576;
pub const AFS_V24_ETERNITY_HORIZON: u32 = 2426;
pub const AFS_V24_RAM_BUDGET_KIB: u32 = 32768;
pub const SUPERBLOCK_MIRROR_LBAS: [u64; 3] = [0, 16_384, 32_766];
pub const DESCRIPTOR_MIRROR_LBAS: [u64; 3] = [32_000, 32_001, 32_767];

pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}
