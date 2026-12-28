// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::crypt::sha256;
use crate::util::random;

pub const SIZE: usize = 256;
const LIMBS: usize = SIZE / 8;
const ROUNDS: usize = 40;
const FACTOR_TRIES: u64 = 20;
const FACTOR_STEPS: u32 = 1 << 13;
const FACTOR_BATCH: u32 = 128;

pub type Num = [u64; LIMBS];

pub fn from_bytes(bytes: &[u8]) -> Option<Num> {
    let bytes = &bytes[bytes.iter().position(|b| *b != 0).unwrap_or(bytes.len())..];
    if bytes.len() > SIZE {
        return None;
    }
    let mut out = [0; LIMBS];
    for (i, b) in bytes.iter().rev().enumerate() {
        out[i / 8] |= (*b as u64) << (8 * (i % 8));
    }
    Some(out)
}

pub fn to_bytes(n: &Num) -> [u8; SIZE] {
    let mut out = [0; SIZE];
    for (x, limb) in out.chunks_exact_mut(8).zip(n.iter().rev()) {
        x.copy_from_slice(&limb.to_be_bytes());
    }
    out
}

pub fn less(a: &Num, b: &Num) -> bool {
    a.iter().rev().lt(b.iter().rev())
}

pub fn minus(a: &Num, b: &Num) -> Num {
    subtract(a, b).0
}

pub fn power_of_two(bit: usize) -> Num {
    let mut out = [0; LIMBS];
    out[bit / 64] = 1 << (bit % 64);
    out
}

fn small(n: u64) -> Num {
    let mut out = [0; LIMBS];
    out[0] = n;
    out
}

fn subtract(a: &Num, b: &Num) -> (Num, bool) {
    let (mut out, mut borrow) = ([0; LIMBS], false);
    for i in 0..LIMBS {
        let (x, first) = a[i].overflowing_sub(b[i]);
        let (x, second) = x.overflowing_sub(borrow as u64);
        out[i] = x;
        borrow = first | second;
    }
    (out, borrow)
}

fn half(n: &Num) -> Num {
    std::array::from_fn(|i| n[i] >> 1 | n.get(i + 1).map_or(0, |next| next << 63))
}

pub fn rest(n: &Num, by: u64) -> u64 {
    n.iter().rev().fold(0, |rest, limb| (((rest as u128) << 64 | *limb as u128) % by as u128) as u64)
}

pub struct Modulus {
    n: Num,
    inverse: u64,
    one: Num,
    square: Num,
}

impl Modulus {
    pub fn new(n: &Num) -> Option<Self> {
        if n[0] & 1 == 0 || *n == small(1) {
            return None;
        }
        let mut inverse = 1u64;
        for _ in 0..6 {
            inverse = inverse.wrapping_mul(2u64.wrapping_sub(n[0].wrapping_mul(inverse)));
        }
        let mut out = Modulus { n: *n, inverse: inverse.wrapping_neg(), one: small(1), square: small(1) };
        for i in 0..4096 {
            if i == 2048 {
                out.one = out.square;
            }
            out.square = out.double(&out.square);
        }
        Some(out)
    }

    fn reduce(&self, n: &Num, over: bool) -> Num {
        let (less, borrow) = subtract(n, &self.n);
        let keep = ((borrow & !over) as u64).wrapping_neg();
        std::array::from_fn(|i| n[i] & keep | less[i] & !keep)
    }

    fn double(&self, n: &Num) -> Num {
        let twice = std::array::from_fn(|i| n[i] << 1 | if i > 0 { n[i - 1] >> 63 } else { 0 });
        self.reduce(&twice, n[LIMBS - 1] >> 63 == 1)
    }

    fn times(&self, a: &Num, b: &Num) -> Num {
        let mut sum = [0u64; LIMBS + 2];
        let step = |sum: u64, x: u64, y: u64, carry: u64| {
            let all = x as u128 * y as u128 + sum as u128 + carry as u128;
            (all as u64, (all >> 64) as u64)
        };
        for x in a {
            let mut carry = 0;
            for i in 0..LIMBS {
                (sum[i], carry) = step(sum[i], *x, b[i], carry);
            }
            let (top, over) = sum[LIMBS].overflowing_add(carry);
            (sum[LIMBS], sum[LIMBS + 1]) = (top, over as u64);
            let m = sum[0].wrapping_mul(self.inverse);
            let (_, mut carry) = step(sum[0], m, self.n[0], 0);
            for i in 1..LIMBS {
                (sum[i - 1], carry) = step(sum[i], m, self.n[i], carry);
            }
            let (top, over) = sum[LIMBS].overflowing_add(carry);
            (sum[LIMBS - 1], sum[LIMBS]) = (top, sum[LIMBS + 1] + over as u64);
        }
        self.reduce(&std::array::from_fn(|i| sum[i]), sum[LIMBS] == 1)
    }

    fn raise(&self, base: &Num, exponent: &[u8]) -> Num {
        let mut table = [self.one; 16];
        for i in 1..16 {
            table[i] = self.times(&table[i - 1], base);
        }
        let mut out = self.one;
        for digit in exponent.iter().flat_map(|b| [b >> 4, b & 15]) {
            for _ in 0..4 {
                out = self.times(&out, &out);
            }
            let mut factor = [0; LIMBS];
            for (i, row) in table.iter().enumerate() {
                let pick = ((i as u8 == digit) as u64).wrapping_neg();
                factor.iter_mut().zip(row).for_each(|(f, r)| *f |= r & pick);
            }
            out = self.times(&out, &factor);
        }
        out
    }

    pub fn product(&self, a: &Num, b: &Num) -> Num {
        self.times(&self.times(a, &self.square), b)
    }

    pub fn difference(&self, a: &Num, b: &Num) -> Num {
        let (rest, borrow) = subtract(a, b);
        if !borrow {
            return rest;
        }
        let missing = subtract(b, a).0;
        subtract(&self.n, &missing).0
    }

    pub fn power(&self, base: &Num, exponent: &[u8]) -> Num {
        let base = self.times(base, &self.square);
        self.times(&self.raise(&base, exponent), &small(1))
    }
}

pub fn is_prime(n: &Num) -> bool {
    let Some(modulus) = Modulus::new(n).filter(|_| n[4..].iter().any(|x| *x != 0)) else { return false };
    let (mut odd, mut halves) = (minus(n, &small(1)), 0);
    while odd[0] & 1 == 0 {
        odd = half(&odd);
        halves += 1;
    }
    let (odd, last) = (to_bytes(&odd), minus(n, &modulus.one));
    (0..ROUNDS).all(|_| {
        let mut seed = to_bytes(n).to_vec();
        seed.extend_from_slice(&random::<32>());
        let mut base = [0; LIMBS];
        for (x, b) in base.iter_mut().zip(sha256(&seed).chunks_exact(8)) {
            *x = b.iter().fold(0, |n, b| n << 8 | *b as u64);
        }
        let mut x = modulus.raise(&modulus.times(&base, &modulus.square), &odd);
        x == modulus.one
            || x == last
            || (1..halves).any(|_| {
                x = modulus.times(&x, &x);
                x == last
            })
    })
}

pub fn is_safe_prime(n: &Num) -> bool {
    is_prime(n) && is_prime(&half(n))
}

pub fn factors(n: u64) -> Option<(u64, u64)> {
    let times = |a: u64, b: u64| (a as u128 * b as u128 % n as u128) as u64;
    for c in 1..=FACTOR_TRIES {
        let next = |x: u64| ((x as u128 * x as u128 + c as u128) % n as u128) as u64;
        let (mut slow, mut fast) = (2, 2);
        for _ in 0..FACTOR_STEPS {
            let mut all = 1;
            for _ in 0..FACTOR_BATCH {
                slow = next(slow);
                fast = next(next(fast));
                all = times(all, slow.abs_diff(fast));
            }
            let found = common(all, n);
            if found == n {
                break;
            }
            if found > 1 {
                let other = n / found;
                return Some((found.min(other), found.max(other)));
            }
        }
    }
    None
}

fn common(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
