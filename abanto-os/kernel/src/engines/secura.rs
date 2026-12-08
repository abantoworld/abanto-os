#![allow(dead_code)]

/// SECURA Engine — Cryptographic Capability Enforcement

pub const RIGHT_READ: u32 = 0x0001;
pub const RIGHT_WRITE: u32 = 0x0002;
pub const RIGHT_EXEC: u32 = 0x0004;
pub const RIGHT_DELEGATE: u32 = 0x0008;
pub const RIGHT_REVOKE: u32 = 0x0010;

const K_MASTER: u64 = 0x5E_C0_0A_70_B5_20_26_AA;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SecuraToken {
    pub object_id: u64,
    pub rights_mask: u32,
    pub generation: u32,
    pub signature: u64,
}

static mut OBJECT_GENERATIONS: [u32; 64] = [1; 64];

pub fn sign_token(object_id: u64, rights_mask: u32, generation: u32) -> u64 {
    let mut hash = K_MASTER;
    hash ^= object_id.wrapping_mul(0x517c_c1b7_2722_0a95);
    hash = hash.rotate_left(13);
    hash ^= (rights_mask as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    hash = hash.rotate_left(17);
    hash ^= ((generation as u64) << 32).wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 33;
    hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    hash ^= hash >> 33;
    hash
}

pub fn mint_token(object_id: u64, rights_mask: u32) -> SecuraToken {
    let gen = unsafe {
        let idx = (object_id as usize) % OBJECT_GENERATIONS.len();
        OBJECT_GENERATIONS[idx]
    };
    let sig = sign_token(object_id, rights_mask, gen);
    SecuraToken {
        object_id,
        rights_mask,
        generation: gen,
        signature: sig,
    }
}

pub fn validate_token(token: &SecuraToken, required_right: u32) -> Result<(), &'static str> {
    let expected_sig = sign_token(token.object_id, token.rights_mask, token.generation);
    if token.signature != expected_sig {
        return Err("ERR_FORGED_SIGNATURE");
    }

    let current_gen = unsafe {
        let idx = (token.object_id as usize) % OBJECT_GENERATIONS.len();
        OBJECT_GENERATIONS[idx]
    };
    if token.generation != current_gen {
        return Err("ERR_STALE_GENERATION");
    }

    if (token.rights_mask & required_right) == 0 {
        return Err("ERR_INSUFFICIENT_RIGHTS");
    }

    Ok(())
}

pub fn revoke_object(object_id: u64) {
    unsafe {
        let idx = (object_id as usize) % OBJECT_GENERATIONS.len();
        OBJECT_GENERATIONS[idx] = OBJECT_GENERATIONS[idx].wrapping_add(1);
    }
}
