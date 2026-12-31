// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::constants::network::{SECRET_IN_DOUBT, TLS_ANSWER, TLS_CIPHERS, TLS_CURVE, TLS_FIELD, TLS_HYBRID, TLS_RANDOM_AT, TLS_SIGNATURES};
use crate::engine::clock::telegram_time;
use crate::engine::Failure;
use crate::utils;
use ring::agreement::{EphemeralPrivateKey, X25519};
use ring::hmac;
use ring::rand::SystemRandom;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn words(all: &[u16]) -> Vec<u8> {
    all.iter().flat_map(|w| w.to_be_bytes()).collect()
}

fn sized(body: &[u8]) -> Vec<u8> {
    [&(body.len() as u16).to_be_bytes()[..], body].concat()
}

fn extension(kind: u16, body: &[u8]) -> Vec<u8> {
    [&kind.to_be_bytes()[..], &sized(body)].concat()
}

fn grease<const N: usize>() -> [u16; N] {
    let mut out = utils::random::<N>().map(|b| u16::from(b >> 4) * 0x1010 + 0x0a0a);
    for i in 1..N {
        if out[i] == out[i - 1] {
            out[i] ^= 0x1010;
        }
    }
    out
}

fn curve_key() -> Result<Vec<u8>, Failure> {
    let made = EphemeralPrivateKey::generate(&X25519, &SystemRandom::new()).and_then(|k| k.compute_public_key());
    made.map(|k| k.as_ref().to_vec()).map_err(|_| Failure::down("no random numbers"))
}

fn lattice_key() -> Vec<u8> {
    let mut out = Vec::with_capacity(1184);
    for _ in 0..384 {
        let [a, b] = [(); 2].map(|_| u32::from_le_bytes(utils::random()) % TLS_FIELD);
        out.extend_from_slice(&[a as u8, (a >> 8) as u8 | ((b & 15) << 4) as u8, (b >> 4) as u8]);
    }
    out.extend_from_slice(&utils::random::<32>());
    out
}

fn shuffle(all: &mut [Vec<u8>]) {
    for i in (1..all.len()).rev() {
        all.swap(i, u32::from_le_bytes(utils::random()) as usize % (i + 1));
    }
}

fn hello(domain: &str) -> Result<Vec<u8>, Failure> {
    let [first, group, version, front, back] = grease();
    let hybrid = [lattice_key(), curve_key()?].concat();
    let shares = [&words(&[group, 1])[..], &[0], &words(&[TLS_HYBRID]), &sized(&hybrid), &words(&[TLS_CURVE]), &sized(&curve_key()?)].concat();
    let name = [&[0][..], &sized(domain.as_bytes())].concat();
    let cover = vec![0u8; 144 + 32 * (utils::random::<1>()[0] & 3) as usize].iter().map(|_| utils::random::<1>()[0]).collect::<Vec<u8>>();
    let outer = [&[0, 0, 1, 0, 1][..], &utils::random::<1>(), &sized(&curve_key()?), &sized(&cover)].concat();
    let mut all = vec![
        extension(0, &sized(&name)),
        extension(5, &[1, 0, 0, 0, 0]),
        extension(10, &sized(&words(&[group, TLS_HYBRID, TLS_CURVE, 0x17, 0x18]))),
        extension(11, &[1, 0]),
        extension(13, &sized(&words(&TLS_SIGNATURES))),
        extension(16, &sized(b"\x02h2\x08http/1.1")),
        extension(18, &[]),
        extension(23, &[]),
        extension(27, &[2, 0, 2]),
        extension(35, &[]),
        extension(43, &[&[6][..], &words(&[version, 0x0304, 0x0303])].concat()),
        extension(45, &[1, 1]),
        extension(51, &sized(&shares)),
        extension(0x44cd, &sized(b"\x02h2")),
        extension(0xfe0d, &outer),
        extension(0xff01, &[0]),
    ];
    shuffle(&mut all);
    let extensions = [extension(front, &[]), all.concat(), extension(back, &[0])].concat();
    let ciphers = [&words(&[first])[..], &words(&TLS_CIPHERS)].concat();
    let body = [&[3, 3][..], &[0; 32], &[32], &utils::random::<32>(), &sized(&ciphers), &[1, 0], &sized(&extensions)].concat();
    let message = [&[1, 0][..], &sized(&body)].concat();
    Ok([&[0x16, 3, 1][..], &sized(&message)].concat())
}

fn sign(secret: &[u8; 16], parts: &[&[u8]]) -> [u8; 32] {
    let mut work = hmac::Context::with_key(&hmac::Key::new(hmac::HMAC_SHA256, secret));
    parts.iter().for_each(|p| work.update(p));
    let mut out = [0; 32];
    out.copy_from_slice(work.sign().as_ref());
    out
}

pub async fn greet(stream: &mut TcpStream, domain: &str, secret: &[u8; 16]) -> Result<(), Failure> {
    let lost = |e: std::io::Error| Failure::Barred(format!("the proxy did not answer the greeting ({e}); {SECRET_IN_DOUBT}"), false);
    let mut whole = hello(domain)?;
    let mut random = sign(secret, &[&whole]);
    let now = (telegram_time() as u32).to_le_bytes();
    random[28..].iter_mut().zip(now).for_each(|(a, b)| *a ^= b);
    whole[TLS_RANDOM_AT..TLS_RANDOM_AT + 32].copy_from_slice(&random);
    stream.write_all(&whole).await.map_err(lost)?;
    let mut answer = Vec::new();
    for start in TLS_ANSWER {
        let at = answer.len();
        answer.resize(at + start.len() + 2, 0);
        stream.read_exact(&mut answer[at..]).await.map_err(lost)?;
        if &answer[at..at + start.len()] != start {
            return Err(Failure::Barred(format!("the proxy did not answer the greeting as expected; {SECRET_IN_DOUBT}"), true));
        }
        let size = u16::from_be_bytes([answer[answer.len() - 2], answer[answer.len() - 1]]) as usize;
        let at = answer.len();
        answer.resize(at + size, 0);
        stream.read_exact(&mut answer[at..]).await.map_err(lost)?;
    }
    if answer.len() < TLS_RANDOM_AT + 32 {
        return Err(Failure::down("the proxy answered the greeting too briefly"));
    }
    let theirs: [u8; 32] = std::array::from_fn(|i| std::mem::take(&mut answer[TLS_RANDOM_AT + i]));
    if sign(secret, &[&random, &answer]) != theirs {
        return Err(Failure::Barred("the proxy does not know the secret".into(), true));
    }
    Ok(())
}
