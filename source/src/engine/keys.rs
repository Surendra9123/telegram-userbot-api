// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::crypto::big::{self, Modulus, Num};
use super::crypto::{lock, sha1, sha256, unlock, Key};
use super::network::talk::Talk;
use super::network::{way, Network};
use super::{within, Failure, TEST};
use crate::utils;
use grammers_tl_types as tl;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use tl::{Cursor, Deserializable, Serializable};

const SERVER_KEY: &str = "6LszBcC1LGzyr992NzE0ieY+BSaOW622Aa9Bd4ZHLl+TuFQ4lo4g5nKaMBwK/BIb9xUfg0Q29/2mgIR6Zr9krM7HjuIcCzFvDtr+L0GQjae9H0pRB2OO62cECs5HKhT5DZ98K33vmWiLowc621dQuwKWSQKjWf50XYFw42h21P2KXUGyp2y/+aEyZ+uVgLLQbRA1dEjSDZ2iGRy12Mk5gpYc397aYp438fsJoHIgJ2lgMv5h7WY9t6N/byY9Nw9p21Og3AoXSL2q/2IJ1WRUhebgAdGVMlV1fkuOQoEzR7EdpqtQD9Cs5+bfo3Nhmcyvk5ftB0WkJ9z6bNZ7yxrP8w==";
const TEST_KEY: &str = "yMEdY1aR+sCR3ZSJrtztKTKqigvO/vBfqACJLZtS7QMgCGXJ6XIRyy7mx66W0/sOFa7/1mAZtEoIokDP3ShoqF4fVNb6XeqgQfaUHd8wJpDWHcR2OFwvplUUI1PLTktZ9uW2WE23b+ixNwJjJGwBDJPQEQFBE+vfmH0JP503wr5INS1poWg/j25sIWeYPHYeOrFp/eXaqhISP6G+q2IeTaWTXpwZj4LzXq5YOpk4bYEQ6mvRq7D1aHWfYmlEGepfaYR8Q0YqvvhYtMte3ITnuSJs171+GDqpdKcSwHnd6FudwGO4pcCOj4WcDuXc2CTHgH8gFTNhp/Y8/SpDOhvn9Q==";
const EXPONENT: [u8; 3] = [1, 0, 1];
const USUAL_PRIME: &str = "xxyuucaxyQSObFIvcPE/c5gNQCOOPiHBSTTQN1Y9kw9IGYoKp8FAWCKUk9IlMPTb+jNvbgrJJROVQ67UTM58NyD9UfaUWHBaxozU/mtrE6vcl0ZRKWkyhFTxj6+MWV9kJHf+lrsqlB1bzR1KyMxJiAcI+ps3jjxPOpBgvuZ8+aSkppWBEFGQfhYnU7VrD2tBDbp02KhLKhSzFE4O8ShHVP0X7ZUNWWW0ud1GWC2xF40WnGvEZbDW/5yjko/vW5rk5Bj8Feg+vqD4f6n/Xu1wBQ3tKEn0e/lZ2VaFDOkphR8NgRX2NbEF7i5OFdBLJFS/b0+t8DSxBAMRnNjjuS/MWw==";
const MARGIN_BIT: usize = 2048 - 64;
const KEY_LIMIT: f64 = 10.0;

static GOOD_PRIME: Mutex<Option<Num>> = Mutex::new(None);

pub struct Made {
    pub key: [u8; 256],
    pub salt: i64,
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

fn server_keys(dc: i32) -> Vec<Num> {
    let keys = number_in(if dc > TEST { TEST_KEY } else { SERVER_KEY }).into_iter();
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
        let known: Vec<(i64, Num)> = server_keys(dc).into_iter().map(|k| (fingerprint(&k), k)).collect();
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

pub async fn new_key(who: &str, net: &Rc<Network>, dc: i32) -> Result<Made, Failure> {
    net.settle(dc).await;
    let mut last = Failure::Timeout;
    for road in net.attempts() {
        let began = utils::now();
        match within(KEY_LIMIT, make_key(net, road, dc)).await {
            Ok(made) => {
                crate::info!("[{who}] a new login key was made with data center {dc} over {} in {:.0} ms", net.name(road), (utils::now() - began) * 1000.0);
                net.worked(road);
                way::of(Key::new(made.key).id, net);
                return Ok(made);
            }
            Err(e) => {
                crate::info!("[{who}] no login key could be made with data center {dc} over {}: {e}", net.name(road));
                last = e;
            }
        }
    }
    Err(last)
}

async fn make_key(net: &Rc<Network>, road: usize, dc: i32) -> Result<Made, Failure> {
    let mut talk = Talk::open(net, road, dc).await?;
    let nonce = secret()?;
    let tl::enums::ResPq::Pq(offer) = talk.ask(&tl::functions::ReqPqMulti { nonce }).await?;
    let way = Arc::new(Exchange { nonce, server: offer.server_nonce, fresh: secret()? });
    way.same(&offer.nonce, &offer.server_nonce)?;
    let me = way.clone();
    let query = think(move || me.ask_for_group(dc, &offer)).await?;
    let answer = talk.ask(&query).await?;
    let me = way.clone();
    let (query, key) = think(move || me.our_half(answer)).await?;
    let answer = talk.ask(&query).await?;
    way.finish(answer, key)
}
