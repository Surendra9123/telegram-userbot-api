// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::part;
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

type State = [__m128i; 2];

pub fn possible() -> bool {
    is_x86_feature_detected!("aes") && is_x86_feature_detected!("sha") && is_x86_feature_detected!("avx")
}

pub fn seal(whole: &[u8; 256], plain: &mut [u8]) -> [u8; 16] {
    unsafe {
        let msg_key = msg_key_of(whole, plain);
        let (rk, iv) = derive(whole, &msg_key, 0);
        ige_encrypt(plain, &rk, &iv);
        msg_key
    }
}

pub fn open(whole: &[u8; 256], msg_key: &[u8; 16], data: &mut [u8]) -> bool {
    unsafe {
        let (rk, iv) = derive(whole, msg_key, 8);
        decrypt_and_hash(whole, data, &rk, &iv) == *msg_key
    }
}

pub fn lock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    unsafe { ige_encrypt(data, &expand(key), iv) }
}

pub fn unlock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    unsafe { ige_decrypt(data, &expand(key), iv) }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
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

#[target_feature(enable = "aes,sha,avx")]
unsafe fn derive(whole: &[u8; 256], msg_key: &[u8; 16], side: usize) -> ([__m128i; 15], [u8; 32]) {
    let (mut a, mut b) = ([0u8; 64], [0u8; 64]);
    a[..16].copy_from_slice(msg_key);
    a[16..52].copy_from_slice(&whole[side..side + 36]);
    b[..36].copy_from_slice(&whole[40 + side..76 + side]);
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

#[target_feature(enable = "sha,avx")]
unsafe fn first_state(whole: &[u8; 256], data: &[u8], side: usize) -> [State; 1] {
    let mut head = [0u8; 64];
    head[..32].copy_from_slice(&whole[88 + side..120 + side]);
    head[32..].copy_from_slice(&data[..32]);
    let mut state = [begin()];
    compress(&mut state, [head.as_ptr()], 1);
    state
}

#[target_feature(enable = "sha,avx")]
unsafe fn last_state(mut state: [State; 1], rest: &[u8], size: usize) -> [u8; 16] {
    let mut tail = [0u8; 64];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    tail[56..].copy_from_slice(&((size as u64 + 32) * 8).to_be_bytes());
    compress(&mut state, [tail.as_ptr()], 1);
    part(&finish(state[0]), 8)
}

#[target_feature(enable = "sha,avx")]
unsafe fn msg_key_of(whole: &[u8; 256], data: &[u8]) -> [u8; 16] {
    assert!(data.len() >= 32 && data.len().is_multiple_of(16));
    let mut state = first_state(whole, data, 0);
    let blocks = (data.len() - 32) / 64;
    compress(&mut state, [data.as_ptr().add(32)], blocks);
    last_state(state, &data[32 + blocks * 64..], data.len())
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
#[inline]
unsafe fn words(at: *const u8, flip: __m128i) -> [__m128i; 4] {
    std::array::from_fn(|i| _mm_shuffle_epi8(_mm_loadu_si128(at.add(16 * i).cast()), flip))
}

macro_rules! four_rounds {
    ($state:expr, $w:expr, $r:expr) => {{
        let now = $w[$r % 4];
        let x = _mm_add_epi32(now, _mm_load_si128(K.0.as_ptr().add(4 * $r).cast()));
        $state[1] = _mm_sha256rnds2_epu32($state[1], $state[0], x);
        $state[0] = _mm_sha256rnds2_epu32($state[0], $state[1], _mm_shuffle_epi32(x, 0x0e));
        if $r < 12 {
            let sum = _mm_add_epi32(_mm_sha256msg1_epu32(now, $w[($r + 1) % 4]), _mm_alignr_epi8($w[($r + 3) % 4], $w[($r + 2) % 4], 4));
            $w[$r % 4] = _mm_sha256msg2_epu32(sum, $w[($r + 3) % 4]);
        }
    }};
}

#[target_feature(enable = "sha,avx")]
unsafe fn compress<const N: usize>(states: &mut [State; N], mut at: [*const u8; N], blocks: usize) {
    let flip = _mm_set_epi64x(0x0c0d0e0f08090a0b, 0x0405060700010203);
    let zero = _mm_setzero_si128();
    for _ in 0..blocks {
        let old = *states;
        let mut w = [[zero; 4]; N];
        for i in 0..N {
            w[i] = words(at[i], flip);
            at[i] = at[i].add(64);
        }
        macro_rules! all {
            ($($r:expr),*) => { $(for i in 0..N { four_rounds!(states[i], w[i], $r); })* };
        }
        all!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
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
unsafe fn turned(rk: &[__m128i; 15]) -> [__m128i; 15] {
    let mut dk = [rk[14]; 15];
    for i in 1..14 {
        dk[i] = _mm_aesimc_si128(rk[14 - i]);
    }
    dk[14] = rk[0];
    dk
}

struct Chain {
    dk: [__m128i; 15],
    cipher: __m128i,
    plain: __m128i,
}

impl Chain {
    #[target_feature(enable = "aes,avx")]
    unsafe fn new(rk: &[__m128i; 15], iv: &[u8; 32]) -> Self {
        Chain { dk: turned(rk), cipher: _mm_loadu_si128(iv.as_ptr().cast()), plain: _mm_loadu_si128(iv.as_ptr().add(16).cast()) }
    }

    #[target_feature(enable = "aes,avx")]
    #[inline]
    unsafe fn begin(&self, at: *const u8) -> (__m128i, __m128i) {
        let cipher = _mm_loadu_si128(at.cast());
        (cipher, _mm_xor_si128(_mm_xor_si128(cipher, self.dk[0]), self.plain))
    }

    #[target_feature(enable = "aes,avx")]
    #[inline]
    unsafe fn rounds<const FROM: usize, const TO: usize>(&self, mut x: __m128i) -> __m128i {
        for k in &self.dk[FROM..TO] {
            x = _mm_aesdec_si128(x, *k);
        }
        x
    }

    #[target_feature(enable = "aes,avx")]
    #[inline]
    unsafe fn end(&mut self, at: *mut u8, cipher: __m128i, x: __m128i) {
        self.plain = _mm_aesdeclast_si128(x, _mm_xor_si128(self.dk[14], self.cipher));
        self.cipher = cipher;
        _mm_storeu_si128(at.cast(), self.plain);
    }

    #[target_feature(enable = "aes,avx")]
    unsafe fn decrypt(&mut self, data: &mut [u8]) {
        for block in data.chunks_exact_mut(16) {
            let (cipher, x) = self.begin(block.as_ptr());
            let x = self.rounds::<1, 14>(x);
            self.end(block.as_mut_ptr(), cipher, x);
        }
    }
}

#[target_feature(enable = "aes,avx")]
unsafe fn ige_decrypt(data: &mut [u8], rk: &[__m128i; 15], iv: &[u8; 32]) {
    assert_eq!(data.len() % 16, 0);
    Chain::new(rk, iv).decrypt(data);
}

#[target_feature(enable = "aes,sha,avx")]
unsafe fn decrypt_and_hash(whole: &[u8; 256], data: &mut [u8], rk: &[__m128i; 15], iv: &[u8; 32]) -> [u8; 16] {
    let size = data.len();
    assert!(size >= 32 && size.is_multiple_of(16));
    let mut chain = Chain::new(rk, iv);
    let (head, rest) = data.split_at_mut(32);
    chain.decrypt(head);
    let mut state = first_state(whole, head, 8);
    let blocks = rest.len() / 64;
    let (middle, tail) = rest.split_at_mut(blocks * 64);
    if blocks > 0 {
        chain.decrypt(&mut middle[..64]);
        let flip = _mm_set_epi64x(0x0c0d0e0f08090a0b, 0x0405060700010203);
        for n in 1..blocks {
            let next = middle.as_mut_ptr().add(64 * n);
            let (mut now, mut w) = (state[0], words(next.sub(64), flip));
            macro_rules! quarter {
                ($q:expr) => {
                    let at = next.add(16 * $q);
                    let (cipher, x) = chain.begin(at);
                    four_rounds!(now, w, 4 * $q);
                    let x = chain.rounds::<1, 4>(x);
                    four_rounds!(now, w, 4 * $q + 1);
                    let x = chain.rounds::<4, 8>(x);
                    four_rounds!(now, w, 4 * $q + 2);
                    let x = chain.rounds::<8, 11>(x);
                    four_rounds!(now, w, 4 * $q + 3);
                    let x = chain.rounds::<11, 14>(x);
                    chain.end(at, cipher, x);
                };
            }
            quarter!(0);
            quarter!(1);
            quarter!(2);
            quarter!(3);
            let _ = w;
            state[0] = [_mm_add_epi32(now[0], state[0][0]), _mm_add_epi32(now[1], state[0][1])];
        }
        compress(&mut state, [middle.as_ptr().add(64 * (blocks - 1))], 1);
    }
    chain.decrypt(tail);
    last_state(state, tail, size)
}
