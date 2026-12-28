// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::engine::big::{self, Modulus};
use crate::engine::crypt::sha256;
use crate::engine::keys::good_group;
use crate::schema::encode::from_base64;
use serde_json::Value;
use sha2::Sha512;

const ROUNDS: u32 = 100_000;
const MARGIN_BIT: usize = 2048 - 64;

pub struct Proof {
    pub ours: [u8; 256],
    pub check: [u8; 32],
}

fn joined(parts: &[&[u8]]) -> [u8; 32] {
    sha256(&parts.concat())
}

fn stretched(password: &str, salt1: &[u8], salt2: &[u8]) -> [u8; 32] {
    let salted = |data: &[u8], salt: &[u8]| joined(&[salt, data, salt]);
    let first = salted(&salted(password.as_bytes(), salt1), salt2);
    let mut long = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<Sha512>(&first, salt1, ROUNDS, &mut long);
    salted(&long, salt2)
}

pub fn prove(password: &str, algo: &Value, theirs: &Value, ours: [u8; 256]) -> Result<Proof, String> {
    let bytes = |v: &Value| v.as_str().and_then(from_base64).ok_or("Telegram's password question cannot be read");
    if !algo["_"].as_str().is_some_and(|n| n.ends_with("SHA512iter100000SHA256ModPow")) {
        return Err("Telegram uses a password check that is not known here".into());
    }
    let (salt1, salt2) = (bytes(&algo["salt1"])?, bytes(&algo["salt2"])?);
    let g = algo["g"].as_i64().and_then(|g| i32::try_from(g).ok()).unwrap_or(0);
    let unsafe_numbers = "Telegram's password question has unsafe numbers";
    let prime = big::from_bytes(&bytes(&algo["p"])?).filter(|p| good_group(p, g)).ok_or(unsafe_numbers)?;
    let modulus = Modulus::new(&prime).ok_or(unsafe_numbers)?;
    let base = big::from_bytes(&g.to_be_bytes()).ok_or(unsafe_numbers)?;
    let theirs = big::from_bytes(&bytes(theirs)?).ok_or(unsafe_numbers)?;
    let low = big::power_of_two(MARGIN_BIT);
    let high = big::minus(&prime, &low);
    let half = modulus.power(&base, &ours);
    if [&theirs, &half].iter().any(|n| big::less(n, &low) || big::less(&high, n)) {
        return Err(unsafe_numbers.into());
    }
    let (p, g) = (big::to_bytes(&prime), big::to_bytes(&base));
    let (half_bytes, their_bytes) = (big::to_bytes(&half), big::to_bytes(&theirs));
    let k = big::from_bytes(&joined(&[&p, &g])).ok_or(unsafe_numbers)?;
    let u = joined(&[&half_bytes, &their_bytes]);
    let x = stretched(password, &salt1, &salt2);
    let hidden = modulus.product(&k, &modulus.power(&base, &x));
    let t = modulus.difference(&theirs, &hidden);
    let shared = modulus.product(&modulus.power(&t, &ours), &modulus.power(&modulus.power(&t, &u), &x));
    let mut mixed = sha256(&p);
    mixed.iter_mut().zip(sha256(&g)).for_each(|(a, b)| *a ^= b);
    let check = joined(&[&mixed, &sha256(&salt1), &sha256(&salt2), &half_bytes, &their_bytes, &sha256(&big::to_bytes(&shared))]);
    Ok(Proof { ours: half_bytes, check })
}
