// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use std::arch::x86_64::*;

const START: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];

#[repr(align(16))]
struct Rounds([u32; 64]);

static K: Rounds = Rounds([
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be,
    0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
    0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85,
    0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f,
    0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

pub fn possible() -> bool {
    is_x86_feature_detected!("aes") && is_x86_feature_detected!("sha") && is_x86_feature_detected!("avx")
}

pub struct Key {
    pub id: [u8; 8],
    whole: [u8; 256],
}

type State = [__m128i; 2];

impl Key {
    pub fn new(whole: [u8; 256]) -> Self {
        assert!(possible(), "this processor has no AES and SHA instructions");
        Key { id: part(&sha1(&whole), 12), whole }
    }

    pub fn bytes(&self) -> [u8; 256] {
        self.whole
    }

    pub fn encrypt(&self, plain: &mut [u8]) -> [u8; 16] {
        unsafe {
            let msg_key = msg_keys([self], [plain], 0)[0];
            let (rk, iv) = self.derive(&msg_key, 0);
            ige_encrypt(plain, &rk, &iv);
            msg_key
        }
    }

    pub fn decrypt<'a>(&self, packet: &'a mut [u8]) -> Option<&'a [u8]> {
        if packet.len() < 56 || packet.len() % 16 != 8 || packet[..8] != self.id {
            return None;
        }
        let (head, data) = packet.split_at_mut(24);
        let msg_key: [u8; 16] = part(head, 8);
        unsafe {
            let (rk, iv) = self.derive(&msg_key, 8);
            ige_decrypt(data, &rk, &iv);
            (msg_keys([self], [data], 8)[0] == msg_key).then_some(data)
        }
    }

    #[target_feature(enable = "aes,sha,avx")]
    unsafe fn derive(&self, msg_key: &[u8; 16], side: usize) -> ([__m128i; 15], [u8; 32]) {
        let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
        a[..16].copy_from_slice(msg_key);
        a[16..52].copy_from_slice(&self.whole[side..side + 36]);
        b[..36].copy_from_slice(&self.whole[40 + side..76 + side]);
        b[36..52].copy_from_slice(msg_key);
        for x in [&mut a, &mut b] {
            x[52] = 0x80;
            x[62..].copy_from_slice(&(52u16 * 8).to_be_bytes());
        }
        let mut states = [begin(); 2];
        compress(&mut states, [a.as_ptr(), b.as_ptr()], 1);
        let [a, b] = states.map(|s| finish(s));
        let (mut key, mut iv) = ([0; 32], [0; 32]);
        key[..8].copy_from_slice(&a[..8]);
        key[8..24].copy_from_slice(&b[8..24]);
        key[24..].copy_from_slice(&a[24..]);
        iv[..8].copy_from_slice(&b[..8]);
        iv[8..24].copy_from_slice(&a[8..24]);
        iv[24..].copy_from_slice(&b[24..]);
        (expand(&key), iv)
    }
}

fn part<const N: usize>(whole: &[u8], at: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&whole[at..at + N]);
    out
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    assert!(possible(), "this processor has no AES and SHA instructions");
    let whole = data.len() / 64;
    let rest = &data[whole * 64..];
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let blocks = if rest.len() < 56 { 1 } else { 2 };
    tail[blocks * 64 - 8..blocks * 64].copy_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    unsafe {
        let mut state = [begin()];
        compress(&mut state, [data.as_ptr()], whole);
        compress(&mut state, [tail.as_ptr()], blocks);
        finish(state[0])
    }
}

pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut whole = data.to_vec();
    whole.push(0x80);
    whole.resize((data.len() + 72) / 64 * 64 - 8, 0);
    whole.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in whole.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (x, b) in w.iter_mut().zip(block.chunks_exact(4)) {
            *x = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, x) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5a827999),
                1 => (b ^ c ^ d, 0x6ed9eba1),
                2 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdcu32),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let next = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*x);
            (a, b, c, d, e) = (next, a, b.rotate_left(30), c, d);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0; 20];
    for (x, y) in out.chunks_exact_mut(4).zip(h) {
        x.copy_from_slice(&y.to_be_bytes());
    }
    out
}

pub fn lock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    assert!(possible(), "this processor has no AES and SHA instructions");
    unsafe { ige_encrypt(data, &expand(key), iv) }
}

pub fn unlock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    assert!(possible(), "this processor has no AES and SHA instructions");
    unsafe { ige_decrypt(data, &expand(key), iv) }
}

#[target_feature(enable = "sha,avx")]
unsafe fn msg_keys<const N: usize>(keys: [&Key; N], data: [&[u8]; N], side: usize) -> [[u8; 16]; N] {
    let mut heads = [[0u8; 64]; N];
    let mut tails = [[0u8; 64]; N];
    let mut mid = [0usize; N];
    for i in 0..N {
        let d = data[i];
        assert!(d.len() >= 32 && d.len() % 16 == 0);
        heads[i][..32].copy_from_slice(&keys[i].whole[88 + side..120 + side]);
        heads[i][32..].copy_from_slice(&d[..32]);
        mid[i] = (d.len() - 32) / 64;
        let rest = &d[32 + mid[i] * 64..];
        tails[i][..rest.len()].copy_from_slice(rest);
        tails[i][rest.len()] = 0x80;
        tails[i][56..].copy_from_slice(&((d.len() as u64 + 32) * 8).to_be_bytes());
    }
    let mut states = [begin(); N];
    compress(&mut states, std::array::from_fn(|i| heads[i].as_ptr()), 1);
    let both = mid.iter().copied().min().unwrap_or(0);
    compress(&mut states, std::array::from_fn(|i| data[i].as_ptr().add(32)), both);
    for i in 0..N {
        let mut one = [states[i]];
        compress(&mut one, [data[i].as_ptr().add(32 + both * 64)], mid[i] - both);
        states[i] = one[0];
    }
    compress(&mut states, std::array::from_fn(|i| tails[i].as_ptr()), 1);
    let mut out = [[0; 16]; N];
    for i in 0..N {
        out[i] = part(&finish(states[i]), 8);
    }
    out
}

#[target_feature(enable = "sha,avx")]
unsafe fn begin() -> State {
    let [a, b, c, d, e, f, g, h] = START.map(|n| n as i32);
    [_mm_set_epi32(a, b, e, f), _mm_set_epi32(c, d, g, h)]
}

#[target_feature(enable = "sha,avx")]
unsafe fn finish(s: State) -> [u8; 32] {
    let flip = _mm_set_epi64x(0x0c0d0e0f08090a0b, 0x0405060700010203);
    let (feba, dchg) = (_mm_shuffle_epi32(s[0], 0x1b), _mm_shuffle_epi32(s[1], 0xb1));
    let mut out = [0u8; 32];
    _mm_storeu_si128(out.as_mut_ptr().cast(), _mm_shuffle_epi8(_mm_blend_epi16(feba, dchg, 0xf0), flip));
    _mm_storeu_si128(out.as_mut_ptr().add(16).cast(), _mm_shuffle_epi8(_mm_alignr_epi8(dchg, feba, 8), flip));
    out
}

#[target_feature(enable = "sha,avx")]
unsafe fn compress<const N: usize>(states: &mut [State; N], mut at: [*const u8; N], blocks: usize) {
    let flip = _mm_set_epi64x(0x0c0d0e0f08090a0b, 0x0405060700010203);
    let zero = _mm_setzero_si128();
    for _ in 0..blocks {
        let old = *states;
        let mut w = [[zero; 4]; N];
        for i in 0..N {
            for (j, x) in w[i].iter_mut().enumerate() {
                *x = _mm_shuffle_epi8(_mm_loadu_si128(at[i].add(16 * j).cast()), flip);
            }
            at[i] = at[i].add(64);
        }
        macro_rules! four {
            ($r:expr) => {
                let k = _mm_load_si128(K.0.as_ptr().add(4 * $r).cast());
                for i in 0..N {
                    let now = w[i][$r % 4];
                    let x = _mm_add_epi32(now, k);
                    states[i][1] = _mm_sha256rnds2_epu32(states[i][1], states[i][0], x);
                    states[i][0] = _mm_sha256rnds2_epu32(states[i][0], states[i][1], _mm_shuffle_epi32(x, 0x0e));
                    if $r < 12 {
                        let sum = _mm_add_epi32(_mm_sha256msg1_epu32(now, w[i][($r + 1) % 4]), _mm_alignr_epi8(w[i][($r + 3) % 4], w[i][($r + 2) % 4], 4));
                        w[i][$r % 4] = _mm_sha256msg2_epu32(sum, w[i][($r + 3) % 4]);
                    }
                }
            };
        }
        four!(0);
        four!(1);
        four!(2);
        four!(3);
        four!(4);
        four!(5);
        four!(6);
        four!(7);
        four!(8);
        four!(9);
        four!(10);
        four!(11);
        four!(12);
        four!(13);
        four!(14);
        four!(15);
        for i in 0..N {
            states[i][0] = _mm_add_epi32(states[i][0], old[i][0]);
            states[i][1] = _mm_add_epi32(states[i][1], old[i][1]);
        }
    }
}

#[target_feature(enable = "aes,avx")]
unsafe fn expand(key: &[u8; 32]) -> [__m128i; 15] {
    let mut out = [_mm_setzero_si128(); 15];
    let mut a = _mm_loadu_si128(key.as_ptr().cast());
    let mut b = _mm_loadu_si128(key.as_ptr().add(16).cast());
    out[0] = a;
    out[1] = b;
    let spread = |mut x: __m128i| {
        x = _mm_xor_si128(x, _mm_slli_si128(x, 4));
        _mm_xor_si128(x, _mm_slli_si128(x, 8))
    };
    macro_rules! two {
        ($i:expr, $rcon:expr) => {
            a = _mm_xor_si128(spread(a), _mm_shuffle_epi32(_mm_aeskeygenassist_si128(b, $rcon), 0xff));
            out[$i] = a;
            if $i < 14 {
                b = _mm_xor_si128(spread(b), _mm_shuffle_epi32(_mm_aeskeygenassist_si128(a, 0), 0xaa));
                out[$i + 1] = b;
            }
        };
    }
    two!(2, 1);
    two!(4, 2);
    two!(6, 4);
    two!(8, 8);
    two!(10, 16);
    two!(12, 32);
    two!(14, 64);
    let _ = b;
    out
}

#[target_feature(enable = "aes,avx")]
unsafe fn ige_encrypt(data: &mut [u8], rk: &[__m128i; 15], iv: &[u8; 32]) {
    assert_eq!(data.len() % 16, 0);
    let mut cipher = _mm_loadu_si128(iv.as_ptr().cast());
    let mut plain = _mm_loadu_si128(iv.as_ptr().add(16).cast());
    for block in data.chunks_exact_mut(16) {
        let p = _mm_loadu_si128(block.as_ptr().cast());
        let mut x = _mm_xor_si128(_mm_xor_si128(p, rk[0]), cipher);
        for k in &rk[1..14] {
            x = _mm_aesenc_si128(x, *k);
        }
        cipher = _mm_aesenclast_si128(x, _mm_xor_si128(rk[14], plain));
        plain = p;
        _mm_storeu_si128(block.as_mut_ptr().cast(), cipher);
    }
}

#[target_feature(enable = "aes,avx")]
unsafe fn ige_decrypt(data: &mut [u8], rk: &[__m128i; 15], iv: &[u8; 32]) {
    assert_eq!(data.len() % 16, 0);
    let mut dk = [_mm_setzero_si128(); 15];
    dk[0] = rk[14];
    for i in 1..14 {
        dk[i] = _mm_aesimc_si128(rk[14 - i]);
    }
    dk[14] = rk[0];
    let mut cipher = _mm_loadu_si128(iv.as_ptr().cast());
    let mut plain = _mm_loadu_si128(iv.as_ptr().add(16).cast());
    for block in data.chunks_exact_mut(16) {
        let c = _mm_loadu_si128(block.as_ptr().cast());
        let mut x = _mm_xor_si128(_mm_xor_si128(c, dk[0]), plain);
        for k in &dk[1..14] {
            x = _mm_aesdec_si128(x, *k);
        }
        plain = _mm_aesdeclast_si128(x, _mm_xor_si128(dk[14], cipher));
        cipher = c;
        _mm_storeu_si128(block.as_mut_ptr().cast(), plain);
    }
}
