// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::big::{self, Modulus, Num};
use super::crypt::{lock, sha1, sha256, unlock};
use super::{addresses, i32_at, open_stream, within, Address, Failure};
use crate::util;
use grammers_tl_types as tl;
use std::sync::{Arc, Mutex};
use tl::{Cursor, Deserializable, Serializable};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const SERVER_KEY: &str = "6LszBcC1LGzyr992NzE0ieY+BSaOW622Aa9Bd4ZHLl+TuFQ4lo4g5nKaMBwK/BIb9xUfg0Q29/2mgIR6Zr9krM7HjuIcCzFvDtr+L0GQjae9H0pRB2OO62cECs5HKhT5DZ98K33vmWiLowc621dQuwKWSQKjWf50XYFw42h21P2KXUGyp2y/+aEyZ+uVgLLQbRA1dEjSDZ2iGRy12Mk5gpYc397aYp438fsJoHIgJ2lgMv5h7WY9t6N/byY9Nw9p21Og3AoXSL2q/2IJ1WRUhebgAdGVMlV1fkuOQoEzR7EdpqtQD9Cs5+bfo3Nhmcyvk5ftB0WkJ9z6bNZ7yxrP8w==";
const EXPONENT: [u8; 3] = [1, 0, 1];
const USUAL_PRIME: &str = "xxyuucaxyQSObFIvcPE/c5gNQCOOPiHBSTTQN1Y9kw9IGYoKp8FAWCKUk9IlMPTb+jNvbgrJJROVQ67UTM58NyD9UfaUWHBaxozU/mtrE6vcl0ZRKWkyhFTxj6+MWV9kJHf+lrsqlB1bzR1KyMxJiAcI+ps3jjxPOpBgvuZ8+aSkppWBEFGQfhYnU7VrD2tBDbp02KhLKhSzFE4O8ShHVP0X7ZUNWWW0ud1GWC2xF40WnGvEZbDW/5yjko/vW5rk5Bj8Feg+vqD4f6n/Xu1wBQ3tKEn0e/lZ2VaFDOkphR8NgRX2NbEF7i5OFdBLJFS/b0+t8DSxBAMRnNjjuS/MWw==";
const MARGIN_BIT: usize = 2048 - 64;
const KEY_LIMIT: f64 = 10.0;
const KEY_TRIES: usize = 4;

static GOOD_PRIME: Mutex<Option<Num>> = Mutex::new(None);

pub struct Made {
    pub key: [u8; 256],
    pub salt: i64,
}

async fn talk<T: Deserializable>(stream: &mut TcpStream, query: &impl Serializable) -> Result<T, Failure> {
    let lost = |e: std::io::Error| Failure::down(e.to_string());
    let body = query.to_bytes();
    let mut packet = vec![0u8; 8];
    let ns = util::mono_ns() + util::wall_offset_ns();
    let msg_id = ((ns / 1_000_000_000) << 32 | ((ns % 1_000_000_000) << 32) / 1_000_000_000) as i64 & !3;
    packet.extend_from_slice(&msg_id.to_le_bytes());
    packet.extend_from_slice(&(body.len() as u32).to_le_bytes());
    packet.extend_from_slice(&body);
    let words = packet.len() / 4;
    let mut out = if words < 127 { vec![words as u8] } else { ((words as u32) << 8 | 127).to_le_bytes().to_vec() };
    out.extend_from_slice(&packet);
    stream.write_all(&out).await.map_err(lost)?;
    let mut size = stream.read_u8().await.map_err(lost)? as usize;
    if size == 127 {
        let mut more = [0u8; 4];
        stream.read_exact(&mut more[..3]).await.map_err(lost)?;
        size = u32::from_le_bytes(more) as usize;
    }
    if size * 4 > 65536 {
        return Err(Failure::down("damaged packet"));
    }
    let mut answer = vec![0u8; size * 4];
    stream.read_exact(&mut answer).await.map_err(lost)?;
    if answer.len() < 24 {
        let code = i32_at(&answer, 0).unwrap_or(0);
        let text = format!("Telegram refused the connection with code {code}");
        return Err(if code == -429 { Failure::TooMany(text) } else { Failure::Down(text) });
    }
    T::from_bytes(&answer[20..]).map_err(|e| Failure::down(format!("unreadable login answer ({e})")))
}

fn damaged(what: &str) -> Failure {
    Failure::down(format!("login failed ({what})"))
}

pub fn secret<const N: usize>() -> Result<[u8; N], Failure> {
    let mut out = [0; N];
    getrandom::fill(&mut out).map_err(|e| damaged(&format!("no random numbers: {e}")))?;
    Ok(out)
}

fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

fn server_keys() -> Vec<Num> {
    let keys = number_in(SERVER_KEY).into_iter();
    #[cfg(feature = "fake")]
    let keys = keys.chain(std::env::var("TRUST_KEY").ok().and_then(|k| number_in(&k)));
    keys.collect()
}

fn number_in(text: &str) -> Option<Num> {
    use base64::Engine;
    big::from_bytes(&base64::engine::general_purpose::STANDARD.decode(text).ok()?)
}

fn fingerprint(key: &Num) -> i64 {
    let mut whole = big::to_bytes(key).to_vec().to_bytes();
    whole.extend(EXPONENT.to_vec().to_bytes());
    let hash = sha1(&whole);
    i64::from_le_bytes(std::array::from_fn(|i| hash[12 + i]))
}

fn seal_for(key: &Num, data: &[u8]) -> Result<Vec<u8>, Failure> {
    let modulus = Modulus::new(key).ok_or_else(|| damaged("unusable server key"))?;
    let mut padded = data.to_vec();
    padded.extend_from_slice(&secret::<192>()?);
    padded.truncate(192);
    loop {
        let pass = secret::<32>()?;
        let mut body: Vec<u8> = padded.iter().rev().copied().collect();
        body.extend_from_slice(&sha256(&joined(&[&pass, &padded])));
        lock(&mut body, &pass, &[0; 32]);
        let mut whole: Vec<u8> = pass.iter().zip(sha256(&body)).map(|(a, b)| a ^ b).collect();
        whole.extend_from_slice(&body);
        if let Some(number) = big::from_bytes(&whole).filter(|n| big::less(n, key)) {
            return Ok(big::to_bytes(&modulus.power(&number, &EXPONENT)).to_vec());
        }
    }
}

fn short(n: u64) -> Vec<u8> {
    n.to_be_bytes().into_iter().skip_while(|b| *b == 0).collect()
}

pub fn good_group(prime: &Num, g: i32) -> bool {
    let left = |by: u64| big::rest(prime, by);
    let fits = match g {
        2 => left(8) == 7,
        3 => left(3) == 2,
        4 => true,
        5 => matches!(left(5), 1 | 4),
        6 => matches!(left(24), 19 | 23),
        7 => matches!(left(7), 3 | 5 | 6),
        _ => false,
    };
    if !fits || prime[prime.len() - 1] >> 63 == 0 {
        return false;
    }
    if number_in(USUAL_PRIME).as_ref() == Some(prime) || GOOD_PRIME.lock().is_ok_and(|p| p.as_ref() == Some(prime)) {
        return true;
    }
    let good = big::is_safe_prime(prime);
    if good {
        if let Ok(mut known) = GOOD_PRIME.lock() {
            *known = Some(*prime);
        }
    }
    good
}

struct Exchange {
    nonce: [u8; 16],
    server: [u8; 16],
    fresh: [u8; 32],
}

impl Exchange {
    fn same(&self, nonce: &[u8; 16], server: &[u8; 16]) -> Result<(), Failure> {
        if *nonce == self.nonce && *server == self.server { Ok(()) } else { Err(damaged("the answer belongs to another login")) }
    }

    fn pass(&self) -> ([u8; 32], [u8; 32]) {
        let a = sha1(&joined(&[&self.fresh, &self.server]));
        let b = sha1(&joined(&[&self.server, &self.fresh]));
        let c = sha1(&joined(&[&self.fresh, &self.fresh]));
        let whole = joined(&[&a, &b, &c, &self.fresh[..4]]);
        (std::array::from_fn(|i| whole[i]), std::array::from_fn(|i| whole[32 + i]))
    }

    fn proof(&self, key: &[u8; 256], number: u8) -> [u8; 16] {
        let hash = sha1(&joined(&[&self.fresh, &[number], &sha1(key)[..8]]));
        std::array::from_fn(|i| hash[4 + i])
    }

    fn ask_for_group(&self, dc: i32, offer: &tl::types::ResPq) -> Result<tl::functions::ReqDhParams, Failure> {
        let known: Vec<(i64, Num)> = server_keys().into_iter().map(|k| (fingerprint(&k), k)).collect();
        let (name, key) = known.iter().find(|(f, _)| offer.server_public_key_fingerprints.contains(f)).ok_or_else(|| damaged("the server has an unknown key"))?;
        let pq = big::from_bytes(&offer.pq).filter(|n| n[1..].iter().all(|x| *x == 0)).map_or(0, |n| n[0]);
        let (p, q) = Some(pq).filter(|n| *n > 1).and_then(big::factors).ok_or_else(|| damaged("no factors found"))?;
        let inner = tl::types::PQInnerDataDc { pq: offer.pq.clone(), p: short(p), q: short(q), nonce: self.nonce, server_nonce: self.server, new_nonce: self.fresh, dc };
        let encrypted_data = seal_for(key, &tl::enums::PQInnerData::Dc(inner).to_bytes())?;
        Ok(tl::functions::ReqDhParams { nonce: self.nonce, server_nonce: self.server, p: short(p), q: short(q), public_key_fingerprint: *name, encrypted_data })
    }

    fn our_half(&self, answer: tl::enums::ServerDhParams) -> Result<(tl::functions::SetClientDhParams, [u8; 256]), Failure> {
        let tl::enums::ServerDhParams::Ok(answer) = answer else { return Err(damaged("refused by the server")) };
        self.same(&answer.nonce, &answer.server_nonce)?;
        let mut plain = answer.encrypted_answer;
        if plain.len() < 32 || plain.len() % 16 != 0 {
            return Err(damaged("wrong length"));
        }
        let (key, iv) = self.pass();
        unlock(&mut plain, &key, &iv);
        let mut from = Cursor::from_slice(&plain[20..]);
        let tl::enums::ServerDhInnerData::Data(group) = tl::enums::ServerDhInnerData::deserialize(&mut from).map_err(|e| damaged(&e.to_string()))?;
        if sha1(&plain[20..20 + from.pos()]) != plain[..20] {
            return Err(damaged("wrong checksum"));
        }
        self.same(&group.nonce, &group.server_nonce)?;
        let prime = big::from_bytes(&group.dh_prime).filter(|p| good_group(p, group.g)).ok_or_else(|| damaged("unsafe prime number"))?;
        let modulus = Modulus::new(&prime).ok_or_else(|| damaged("unsafe prime number"))?;
        let theirs = big::from_bytes(&group.g_a).ok_or_else(|| damaged("wrong number"))?;
        let ours = secret::<256>()?;
        let g = big::from_bytes(&group.g.to_be_bytes()).ok_or_else(|| damaged("wrong number"))?;
        let half = modulus.power(&g, &ours);
        let low = big::power_of_two(MARGIN_BIT);
        let high = big::minus(&prime, &low);
        if [&theirs, &half].iter().any(|n| big::less(n, &low) || big::less(&high, n)) {
            return Err(damaged("number out of range"));
        }
        let inner = tl::types::ClientDhInnerData { nonce: self.nonce, server_nonce: self.server, retry_id: 0, g_b: big::to_bytes(&half).to_vec() };
        let inner = tl::enums::ClientDhInnerData::Data(inner).to_bytes();
        let mut data = joined(&[&sha1(&inner), &inner]);
        let gap = data.len().wrapping_neg() % 16;
        data.extend_from_slice(&secret::<16>()?[..gap]);
        lock(&mut data, &key, &iv);
        let query = tl::functions::SetClientDhParams { nonce: self.nonce, server_nonce: self.server, encrypted_data: data };
        Ok((query, big::to_bytes(&modulus.power(&theirs, &ours))))
    }

    fn finish(&self, answer: tl::enums::SetClientDhParamsAnswer, key: [u8; 256]) -> Result<Made, Failure> {
        let tl::enums::SetClientDhParamsAnswer::DhGenOk(answer) = answer else { return Err(damaged("the server wants a new try")) };
        self.same(&answer.nonce, &answer.server_nonce)?;
        if answer.new_nonce_hash1 != self.proof(&key, 1) {
            return Err(damaged("the server has another key"));
        }
        Ok(Made { key, salt: i64::from_le_bytes(std::array::from_fn(|i| self.fresh[i] ^ self.server[i])) })
    }
}

async fn think<T: Send + 'static>(work: impl FnOnce() -> Result<T, Failure> + Send + 'static) -> Result<T, Failure> {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|_| Err(damaged("internal error")))
}

pub async fn new_key(dc: i32) -> Result<Made, Failure> {
    let mut last = Failure::Timeout;
    for address in addresses(dc).iter().take(KEY_TRIES) {
        match within(KEY_LIMIT, make_key(address, dc)).await {
            Ok(made) => {
                super::way::of(super::crypt::Key::new(made.key).id, address.0.contains(':'));
                return Ok(made);
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

async fn make_key(address: &Address, dc: i32) -> Result<Made, Failure> {
    let mut stream = open_stream(address).await?;
    stream.write_all(&[0xef]).await.map_err(|e| Failure::down(e.to_string()))?;
    let nonce = secret()?;
    let tl::enums::ResPq::Pq(offer) = talk(&mut stream, &tl::functions::ReqPqMulti { nonce }).await?;
    let way = Arc::new(Exchange { nonce, server: offer.server_nonce, fresh: secret()? });
    way.same(&offer.nonce, &offer.server_nonce)?;
    let me = way.clone();
    let query = think(move || me.ask_for_group(dc, &offer)).await?;
    let answer = talk(&mut stream, &query).await?;
    let me = way.clone();
    let (query, key) = think(move || me.our_half(answer)).await?;
    let answer = talk(&mut stream, &query).await?;
    way.finish(answer, key)
}
