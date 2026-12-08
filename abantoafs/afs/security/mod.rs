use crate::drivers::BlockError;

/// Engine 08: AFS-QSE — Quantum Security Engine, FIPS-202 SHA-3, RFC 8439 ChaCha20-Poly1305 AEAD,
/// and 400-Year Epoch Key-Rotation Chain (2026-2426 CE).
pub const PQC_SUITE_ML_DSA_87_SLH_DSA: u32 = 0x0000_0408;

const RC: [u64; 24] = [
    0x0000000000000001, 0x0000000000008082, 0x800000000000808A, 0x8000000080008000,
    0x000000000000808B, 0x0000000080000001, 0x8000000080008081, 0x8000000000008009,
    0x000000000000008A, 0x0000000000000088, 0x0000000080008009, 0x000000008000000A,
    0x000000008000808B, 0x800000000000008B, 0x8000000000008089, 0x8000000000008003,
    0x8000000000008002, 0x8000000000000080, 0x000000000000800A, 0x800000008000000A,
    0x8000000080008081, 0x8000000000008080, 0x0000000080000001, 0x8000000080008008,
];

const RHO: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

const PI: [usize; 25] = [
    0, 10, 20, 5, 15,
    16, 1, 11, 21, 6,
    7, 17, 2, 12, 22,
    23, 8, 18, 3, 13,
    14, 24, 9, 19, 4,
];

fn keccak_f1600(state: &mut [u64; 25]) {
    for &rc in RC.iter() {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        let mut d = [0u64; 5];
        for x in 0..5 {
            d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        }
        for y in 0..5 {
            let y5 = y * 5;
            for x in 0..5 {
                state[y5 + x] ^= d[x];
            }
        }
        let mut b = [0u64; 25];
        for i in 0..25 {
            b[PI[i]] = state[i].rotate_left(RHO[i]);
        }
        for y in 0..5 {
            let y5 = y * 5;
            for x in 0..5 {
                state[y5 + x] = b[y5 + x] ^ ((!b[y5 + ((x + 1) % 5)]) & b[y5 + ((x + 2) % 5)]);
            }
        }
        state[0] ^= rc;
    }
}

fn sha3_core(input: &[u8], rate_bytes: usize, out: &mut [u8]) {
    let mut state = [0u64; 25];
    let mut block = [0u8; 136];
    let mut offset = 0usize;

    while offset + rate_bytes <= input.len() {
        for i in (0..rate_bytes).step_by(8) {
            let lane = u64::from_le_bytes([
                input[offset + i], input[offset + i + 1], input[offset + i + 2], input[offset + i + 3],
                input[offset + i + 4], input[offset + i + 5], input[offset + i + 6], input[offset + i + 7],
            ]);
            state[i >> 3] ^= lane;
        }
        keccak_f1600(&mut state);
        offset += rate_bytes;
    }

    let rem = input.len() - offset;
    block[..rate_bytes].fill(0);
    block[..rem].copy_from_slice(&input[offset..]);
    block[rem] ^= 0x06;
    block[rate_bytes - 1] ^= 0x80;

    for i in (0..rate_bytes).step_by(8) {
        let lane = u64::from_le_bytes([
            block[i], block[i + 1], block[i + 2], block[i + 3],
            block[i + 4], block[i + 5], block[i + 6], block[i + 7],
        ]);
        state[i >> 3] ^= lane;
    }
    keccak_f1600(&mut state);

    for (idx, byte) in out.iter_mut().enumerate() {
        let lane = state[idx >> 3];
        *byte = ((lane >> ((idx & 7) * 8)) & 0xFF) as u8;
    }
}

pub fn sha3_256(input: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    sha3_core(input, 136, &mut out);
    out
}

pub fn sha3_512(input: &[u8]) -> [u8; 64] {
    let mut out = [0u8; 64];
    sha3_core(input, 72, &mut out);
    out
}

// ============================================================================
// Pure #![no_std] RFC 8439 ChaCha20-Poly1305 AEAD Encryption
// ============================================================================

#[inline]
fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]);
    s[d] = (s[d] ^ s[a]).rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_left(7);
}

#[inline]
fn u32_le(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

pub fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let state = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574,
        u32_le(&key[0..4]), u32_le(&key[4..8]), u32_le(&key[8..12]), u32_le(&key[12..16]),
        u32_le(&key[16..20]), u32_le(&key[20..24]), u32_le(&key[24..28]), u32_le(&key[28..32]),
        counter,
        u32_le(&nonce[0..4]), u32_le(&nonce[4..8]), u32_le(&nonce[8..12]),
    ];
    let mut w = state;
    for _ in 0..10 {
        quarter_round(&mut w, 0, 4, 8, 12);
        quarter_round(&mut w, 1, 5, 9, 13);
        quarter_round(&mut w, 2, 6, 10, 14);
        quarter_round(&mut w, 3, 7, 11, 15);
        quarter_round(&mut w, 0, 5, 10, 15);
        quarter_round(&mut w, 1, 6, 11, 12);
        quarter_round(&mut w, 2, 7, 8, 13);
        quarter_round(&mut w, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        out[i * 4..(i + 1) * 4].copy_from_slice(&w[i].wrapping_add(state[i]).to_le_bytes());
    }
    out
}

pub fn chacha20_xor(key: &[u8; 32], counter: u32, nonce: &[u8; 12], buf: &mut [u8]) {
    let mut offset = 0usize;
    let mut blk_ctr = counter;
    while offset < buf.len() {
        let stream = chacha20_block(key, blk_ctr, nonce);
        let take = (buf.len() - offset).min(64);
        for j in 0..take {
            buf[offset + j] ^= stream[j];
        }
        offset += take;
        blk_ctr = blk_ctr.wrapping_add(1);
    }
}

struct Poly1305 {
    r: [u64; 5],
    s: [u64; 5],
    h: [u64; 5],
    pad: [u64; 4],
    buf: [u8; 16],
    buf_len: usize,
}

impl Poly1305 {
    fn new(key: &[u8; 32]) -> Self {
        let t0 = u32_le(&key[0..4]) as u64;
        let t1 = u32_le(&key[4..8]) as u64;
        let t2 = u32_le(&key[8..12]) as u64;
        let t3 = u32_le(&key[12..16]) as u64;
        let r0 = t0 & 0x3FF_FFFF;
        let r1 = ((t0 >> 26) | (t1 << 6)) & 0x3FF_FF03;
        let r2 = ((t1 >> 20) | (t2 << 12)) & 0x3FF_C0FF;
        let r3 = ((t2 >> 14) | (t3 << 18)) & 0x3F0_3FFF;
        let r4 = (t3 >> 8) & 0x00F_FFFF;
        Self {
            r: [r0, r1, r2, r3, r4],
            s: [0, r1 * 5, r2 * 5, r3 * 5, r4 * 5],
            h: [0; 5],
            pad: [
                u32_le(&key[16..20]) as u64,
                u32_le(&key[20..24]) as u64,
                u32_le(&key[24..28]) as u64,
                u32_le(&key[28..32]) as u64,
            ],
            buf: [0u8; 16],
            buf_len: 0,
        }
    }

    fn process_block(&mut self, block: &[u8], _is_final_partial: bool) {
        let mut padded = [0u8; 17];
        padded[..block.len()].copy_from_slice(block);
        padded[block.len()] = 1;
        let w0 = u32_le(&padded[0..4]) as u64;
        let w1 = u32_le(&padded[4..8]) as u64;
        let w2 = u32_le(&padded[8..12]) as u64;
        let w3 = u32_le(&padded[12..16]) as u64;
        let hib = padded[16] as u64;

        self.h[0] += w0 & 0x3FF_FFFF;
        self.h[1] += ((w0 >> 26) | (w1 << 6)) & 0x3FF_FFFF;
        self.h[2] += ((w1 >> 20) | (w2 << 12)) & 0x3FF_FFFF;
        self.h[3] += ((w2 >> 14) | (w3 << 18)) & 0x3FF_FFFF;
        self.h[4] += (w3 >> 8) | (hib << 24);

        let (h0, h1, h2, h3, h4) = (self.h[0], self.h[1], self.h[2], self.h[3], self.h[4]);
        let (r0, r1, r2, r3, r4) = (self.r[0], self.r[1], self.r[2], self.r[3], self.r[4]);
        let (s1, s2, s3, s4) = (self.s[1], self.s[2], self.s[3], self.s[4]);

        let d0 = h0 * r0 + h1 * s4 + h2 * s3 + h3 * s2 + h4 * s1;
        let mut d1 = h0 * r1 + h1 * r0 + h2 * s4 + h3 * s3 + h4 * s2;
        let mut d2 = h0 * r2 + h1 * r1 + h2 * r0 + h3 * s4 + h4 * s3;
        let mut d3 = h0 * r3 + h1 * r2 + h2 * r1 + h3 * r0 + h4 * s4;
        let mut d4 = h0 * r4 + h1 * r3 + h2 * r2 + h3 * r1 + h4 * r0;

        let mut c = d0 >> 26;
        self.h[0] = d0 & 0x3FF_FFFF;
        d1 += c; c = d1 >> 26; self.h[1] = d1 & 0x3FF_FFFF;
        d2 += c; c = d2 >> 26; self.h[2] = d2 & 0x3FF_FFFF;
        d3 += c; c = d3 >> 26; self.h[3] = d3 & 0x3FF_FFFF;
        d4 += c; c = d4 >> 26; self.h[4] = d4 & 0x3FF_FFFF;
        self.h[0] += c * 5;
        c = self.h[0] >> 26;
        self.h[0] &= 0x3FF_FFFF;
        self.h[1] += c;
    }

    fn update(&mut self, data: &[u8]) {
        let mut idx = 0;
        if self.buf_len > 0 {
            let need = 16 - self.buf_len;
            let take = data.len().min(need);
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            idx += take;
            if self.buf_len == 16 {
                let b = self.buf;
                self.process_block(&b, false);
                self.buf_len = 0;
            }
        }
        while idx + 16 <= data.len() {
            self.process_block(&data[idx..idx + 16], false);
            idx += 16;
        }
        if idx < data.len() {
            let rem = data.len() - idx;
            self.buf[..rem].copy_from_slice(&data[idx..]);
            self.buf_len = rem;
        }
    }

    fn update_pad16(&mut self, len: usize) {
        let rem = len % 16;
        if rem != 0 {
            let zeros = [0u8; 16];
            self.update(&zeros[..16 - rem]);
        }
    }

    fn finish(mut self) -> [u8; 16] {
        if self.buf_len > 0 {
            let b = self.buf;
            let n = self.buf_len;
            self.process_block(&b[..n], true);
        }
        let mut c = self.h[1] >> 26; self.h[1] &= 0x3FF_FFFF; self.h[2] += c;
        c = self.h[2] >> 26; self.h[2] &= 0x3FF_FFFF; self.h[3] += c;
        c = self.h[3] >> 26; self.h[3] &= 0x3FF_FFFF; self.h[4] += c;
        c = self.h[4] >> 26; self.h[4] &= 0x3FF_FFFF; self.h[0] += c * 5;
        c = self.h[0] >> 26; self.h[0] &= 0x3FF_FFFF; self.h[1] += c;

        let mut g0 = self.h[0] + 5; c = g0 >> 26; g0 &= 0x3FF_FFFF;
        let mut g1 = self.h[1] + c; c = g1 >> 26; g1 &= 0x3FF_FFFF;
        let mut g2 = self.h[2] + c; c = g2 >> 26; g2 &= 0x3FF_FFFF;
        let mut g3 = self.h[3] + c; c = g3 >> 26; g3 &= 0x3FF_FFFF;
        let g4 = (self.h[4] + c) as i64 - (1i64 << 26);

        if g4 >= 0 {
            self.h = [g0, g1, g2, g3, g4 as u64];
        }

        let mut f0 = (self.h[0] | (self.h[1] << 26)) & 0xFFFF_FFFF;
        let mut f1 = ((self.h[1] >> 6) | (self.h[2] << 20)) & 0xFFFF_FFFF;
        let mut f2 = ((self.h[2] >> 12) | (self.h[3] << 14)) & 0xFFFF_FFFF;
        let mut f3 = ((self.h[3] >> 18) | (self.h[4] << 8)) & 0xFFFF_FFFF;

        f0 += self.pad[0];
        f1 += (f0 >> 32) + self.pad[1]; f0 &= 0xFFFF_FFFF;
        f2 += (f1 >> 32) + self.pad[2]; f1 &= 0xFFFF_FFFF;
        f3 += (f2 >> 32) + self.pad[3]; f2 &= 0xFFFF_FFFF;
        f3 &= 0xFFFF_FFFF;

        let mut tag = [0u8; 16];
        tag[0..4].copy_from_slice(&(f0 as u32).to_le_bytes());
        tag[4..8].copy_from_slice(&(f1 as u32).to_le_bytes());
        tag[8..12].copy_from_slice(&(f2 as u32).to_le_bytes());
        tag[12..16].copy_from_slice(&(f3 as u32).to_le_bytes());
        tag
    }
}

pub fn aead_chacha20_poly1305_encrypt(
    key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    data: &mut [u8],
) -> [u8; 16] {
    let otk_block = chacha20_block(key, 0, nonce);
    let mut otk = [0u8; 32];
    otk.copy_from_slice(&otk_block[..32]);

    chacha20_xor(key, 1, nonce, data);

    let mut mac = Poly1305::new(&otk);
    mac.update(aad);
    mac.update_pad16(aad.len());
    mac.update(data);
    mac.update_pad16(data.len());
    mac.update(&(aad.len() as u64).to_le_bytes());
    mac.update(&(data.len() as u64).to_le_bytes());
    mac.finish()
}

pub fn aead_chacha20_poly1305_decrypt(
    key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    data: &mut [u8],
    tag: &[u8; 16],
) -> Result<(), BlockError> {
    let otk_block = chacha20_block(key, 0, nonce);
    let mut otk = [0u8; 32];
    otk.copy_from_slice(&otk_block[..32]);

    let mut mac = Poly1305::new(&otk);
    mac.update(aad);
    mac.update_pad16(aad.len());
    mac.update(data);
    mac.update_pad16(data.len());
    mac.update(&(aad.len() as u64).to_le_bytes());
    mac.update(&(data.len() as u64).to_le_bytes());
    let computed = mac.finish();

    let mut diff = 0u8;
    for i in 0..16 {
        diff |= computed[i] ^ tag[i];
    }
    if diff != 0 {
        return Err(BlockError::AuthenticationFailed);
    }

    chacha20_xor(key, 1, nonce, data);
    Ok(())
}

/// 400-Year Key-Rotation Chain Record (2026-2426 CE)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyRotationRecord {
    pub generation: u32,
    pub year_ce: u32,
    pub key_digest: [u8; 32],
    pub chain_mac: [u8; 32],
}

pub struct QuantumSecurityEngine {
    suite_mask: u32,
    root_secret: [u8; 32],
    generation: u32,
    chain_mac: [u8; 32],
}

impl QuantumSecurityEngine {
    pub const fn new(root_secret: [u8; 32]) -> Self {
        Self {
            suite_mask: PQC_SUITE_ML_DSA_87_SLH_DSA,
            root_secret,
            generation: 0,
            chain_mac: [0u8; 32],
        }
    }

    pub fn suite_mask(&self) -> u32 {
        self.suite_mask
    }

    pub fn current_key(&self) -> &[u8; 32] {
        &self.root_secret
    }

    pub fn sign_epoch_tag(&self, epoch_seq: u64, payload: &[u8; 512]) -> u64 {
        let mut msg = [0u8; 32 + 8 + 512];
        msg[0..32].copy_from_slice(&self.root_secret);
        msg[32..40].copy_from_slice(&epoch_seq.to_le_bytes());
        msg[40..552].copy_from_slice(payload);
        let mac = sha3_256(&msg);
        u64::from_le_bytes([mac[0], mac[1], mac[2], mac[3], mac[4], mac[5], mac[6], mac[7]])
    }

    pub fn verify_epoch_tag(&self, epoch_seq: u64, payload: &[u8; 512], tag: u64) -> bool {
        self.sign_epoch_tag(epoch_seq, payload) == tag
    }

    /// Rotates storage encryption key forward across multi-century epochs (up to 2426 CE).
    pub fn rotate_key_for_year(&mut self, year_ce: u32) -> Result<KeyRotationRecord, BlockError> {
        if !(2026..=crate::AFS_V24_ETERNITY_HORIZON).contains(&year_ce) {
            return Err(BlockError::HorizonExpired);
        }
        let mut input = [0u8; 68];
        input[0..32].copy_from_slice(&self.root_secret);
        input[32..64].copy_from_slice(&self.chain_mac);
        input[64..68].copy_from_slice(&year_ce.to_le_bytes());
        let next_key = sha3_256(&input);

        let mut mac_in = [0u8; 64];
        mac_in[0..32].copy_from_slice(&self.chain_mac);
        mac_in[32..64].copy_from_slice(&next_key);
        let next_mac = sha3_256(&mac_in);

        self.root_secret = next_key;
        self.chain_mac = next_mac;
        self.generation += 1;

        Ok(KeyRotationRecord {
            generation: self.generation,
            year_ce,
            key_digest: sha3_256(&next_key),
            chain_mac: next_mac,
        })
    }

    pub fn seal_sector_aead(&self, lba: u64, payload_496: &[u8; 496]) -> [u8; 512] {
        let mut nonce = [0u8; 12];
        nonce[0..4].copy_from_slice(&self.generation.to_le_bytes());
        nonce[4..12].copy_from_slice(&lba.to_le_bytes());
        let mut sector = [0u8; 512];
        sector[..496].copy_from_slice(payload_496);
        let tag = aead_chacha20_poly1305_encrypt(
            &self.root_secret,
            &nonce,
            &lba.to_le_bytes(),
            &mut sector[..496],
        );
        sector[496..512].copy_from_slice(&tag);
        sector
    }

    pub fn open_sector_aead(&self, lba: u64, sector: &[u8; 512]) -> Result<[u8; 496], BlockError> {
        let mut nonce = [0u8; 12];
        nonce[0..4].copy_from_slice(&self.generation.to_le_bytes());
        nonce[4..12].copy_from_slice(&lba.to_le_bytes());
        let mut out = [0u8; 496];
        out.copy_from_slice(&sector[..496]);
        let mut tag = [0u8; 16];
        tag.copy_from_slice(&sector[496..512]);
        aead_chacha20_poly1305_decrypt(&self.root_secret, &nonce, &lba.to_le_bytes(), &mut out, &tag)?;
        Ok(out)
    }
}
