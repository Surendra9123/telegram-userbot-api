// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::utils;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::hmac;

pub struct Safe {
    lock: LessSafeKey,
    names: hmac::Key,
}

impl Safe {
    pub fn new(master: &[u8; 32], account: i64) -> Self {
        let master = hmac::Key::new(hmac::HMAC_SHA256, master);
        let part = |what: &str| hmac::sign(&master, format!("{what} {account}").as_bytes());
        let lock = UnboundKey::new(&AES_256_GCM, part("data").as_ref()).expect("a key of 32 bytes");
        Safe { lock: LessSafeKey::new(lock), names: hmac::Key::new(hmac::HMAC_SHA256, part("names").as_ref()) }
    }

    pub fn place(&self, kind: u8, id: i64) -> i64 {
        let mut name = vec![kind];
        name.extend_from_slice(&id.to_le_bytes());
        i64::from_le_bytes(hmac::sign(&self.names, &name).as_ref()[..8].try_into().unwrap_or_default())
    }

    pub fn close(&self, place: i64, data: &[u8]) -> Vec<u8> {
        let nonce: [u8; NONCE_LEN] = utils::random();
        let mut out = Vec::with_capacity(data.len() + 28);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(data);
        let about = Aad::from(place.to_le_bytes());
        let tag = self.lock.seal_in_place_separate_tag(Nonce::assume_unique_for_key(nonce), about, &mut out[NONCE_LEN..]).expect("a small text");
        out.extend_from_slice(tag.as_ref());
        out
    }

    pub fn open(&self, place: i64, mut data: Vec<u8>) -> Option<Vec<u8>> {
        let nonce: [u8; NONCE_LEN] = data.get(..NONCE_LEN)?.try_into().ok()?;
        let about = Aad::from(place.to_le_bytes());
        let size = self.lock.open_within(Nonce::assume_unique_for_key(nonce), about, &mut data, NONCE_LEN..).ok()?.len();
        data.truncate(size);
        Some(data)
    }
}
