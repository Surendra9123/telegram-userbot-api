// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::constants::telegram::{MARGIN_BIT, PASSWORD_ROUNDS};
use crate::constants::texts::UNSAFE_PASSWORD_QUESTION;
use crate::engine::crypto::big::{self, Modulus, Num};
use crate::engine::crypto::sha256;
use crate::engine::keys::good_group;
use crate::schema::decode::base64_of;
use crate::schema::encode::from_base64;
use serde_json::{json, Value};
use sha2::Sha512;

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
    pbkdf2::pbkdf2_hmac::<Sha512>(&first, salt1, PASSWORD_ROUNDS, &mut long);
    salted(&long, salt2)
}

fn bytes(v: &Value) -> Result<Vec<u8>, String> {
    v.as_str().and_then(from_base64).ok_or_else(|| "Telegram's password question cannot be read.".into())
}

fn group(algo: &Value) -> Result<(Num, Num, Modulus), String> {
    if !algo["_"].as_str().is_some_and(|n| n.ends_with("SHA512iter100000SHA256ModPow")) {
        return Err("Telegram uses a password check that is not known here.".into());
    }
    let g = algo["g"].as_i64().and_then(|g| i32::try_from(g).ok()).unwrap_or(0);
    let prime = big::from_bytes(&bytes(&algo["p"])?).filter(|p| good_group(p, g)).ok_or(UNSAFE_PASSWORD_QUESTION)?;
    let modulus = Modulus::new(&prime).ok_or(UNSAFE_PASSWORD_QUESTION)?;
    Ok((prime, big::from_bytes(&g.to_be_bytes()).ok_or(UNSAFE_PASSWORD_QUESTION)?, modulus))
}

pub fn fresh(password: &str, algo: &Value, random: &[u8; 32]) -> Result<Value, String> {
    let (_, base, modulus) = group(algo)?;
    let mut salt1 = bytes(&algo["salt1"])?;
    salt1.extend_from_slice(random);
    let x = stretched(password, &salt1, &bytes(&algo["salt2"])?);
    let mut algo = algo.clone();
    algo["salt1"] = base64_of(&salt1).into();
    Ok(json!({ "_": "account.passwordInputSettings", "new_algo": algo, "new_password_hash": base64_of(&big::to_bytes(&modulus.power(&base, &x))), "hint": "" }))
}

pub fn prove(password: &str, algo: &Value, theirs: &Value, ours: [u8; 256]) -> Result<Proof, String> {
    let unsafe_numbers = UNSAFE_PASSWORD_QUESTION;
    let (prime, base, modulus) = group(algo)?;
    let (salt1, salt2) = (bytes(&algo["salt1"])?, bytes(&algo["salt2"])?);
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
