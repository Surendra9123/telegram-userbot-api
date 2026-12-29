// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod big;
pub mod ctr;

#[cfg(target_arch = "x86_64")]
mod fast;
mod plain;

#[cfg(target_arch = "x86_64")]
fn quick() -> bool {
    #[cfg(feature = "fake")]
    if std::env::var_os("PLAIN_CRYPT").is_some() {
        return false;
    }
    fast::possible()
}

#[cfg(target_arch = "x86_64")]
macro_rules! best {
    ($name:ident($($given:expr),*)) => {
        if quick() { fast::$name($($given),*) } else { plain::$name($($given),*) }
    };
}

#[cfg(not(target_arch = "x86_64"))]
macro_rules! best {
    ($name:ident($($given:expr),*)) => {
        plain::$name($($given),*)
    };
}

pub struct Key {
    pub id: [u8; 8],
    whole: [u8; 256],
}

impl Key {
    pub fn new(whole: [u8; 256]) -> Self {
        Key { id: part(&sha1(&whole), 12), whole }
    }

    pub fn bytes(&self) -> [u8; 256] {
        self.whole
    }

    pub fn encrypt(&self, plain: &mut [u8]) -> [u8; 16] {
        best!(seal(&self.whole, plain))
    }

    pub fn decrypt<'a>(&self, packet: &'a mut [u8]) -> Option<&'a [u8]> {
        if packet.len() < 56 || packet.len() % 16 != 8 || packet[..8] != self.id {
            return None;
        }
        let (head, data) = packet.split_at_mut(24);
        best!(open(&self.whole, &part(head, 8), data)).then_some(data)
    }
}

fn part<const N: usize>(whole: &[u8], at: usize) -> [u8; N] {
    let mut out = [0; N];
    out.copy_from_slice(&whole[at..at + N]);
    out
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    best!(sha256(data))
}

pub fn lock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    best!(lock(data, key, iv))
}

pub fn unlock(data: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    best!(unlock(data, key, iv))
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

#[cfg(all(feature = "fake", target_arch = "x86_64"))]
pub fn both_ways_agree() -> bool {
    use crate::utils::random;
    (0..2000).all(|n| {
        let (whole, key, iv) = ([random::<128>(), random()].concat().try_into().unwrap_or([0; 256]), random(), random());
        let given: Vec<u8> = random::<4096>()[..32 + n % 254 * 16].to_vec();
        let run = |quick: bool| {
            let (mut sealed, mut locked) = (given.clone(), given.clone());
            let msg_key = if quick { fast::seal(&whole, &mut sealed) } else { plain::seal(&whole, &mut sealed) };
            if quick { fast::lock(&mut locked, &key, &iv) } else { plain::lock(&mut locked, &key, &iv) }
            let mut opened = locked.clone();
            if quick { fast::unlock(&mut opened, &key, &iv) } else { plain::unlock(&mut opened, &key, &iv) }
            let mut other = given.clone();
            let found = if quick { fast::open(&whole, &key[..16].try_into().unwrap_or([0; 16]), &mut other) } else { plain::open(&whole, &key[..16].try_into().unwrap_or([0; 16]), &mut other) };
            let hash = if quick { fast::sha256(&given[n % 32..]) } else { plain::sha256(&given[n % 32..]) };
            (msg_key, sealed, locked, opened == given, other, found, hash)
        };
        let (a, b) = (run(true), run(false));
        a.3 && a == b
    })
}
