// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::ApiError;
use crate::constants::telegram::{KEY_BYTES, TEST_SERVERS};
use crate::schema::encode::from_base64;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;

pub struct Session {
    pub dc: i32,
    pub api_id: i32,
    pub key: [u8; KEY_BYTES],
    pub user: i64,
    pub is_bot: bool,
}

impl Session {
    pub fn read(text: &str) -> Result<Self, ApiError> {
        let wrong = || ApiError::bad("the session string cannot be read; it must come from this API, Pyrogram, Kurigram or Telethon.");
        let text = text.trim().trim_end_matches('=');
        let telethon = text.len() >= 352 && text.starts_with('1');
        let data = from_base64(if telethon { &text[1..] } else { text }).ok_or_else(wrong)?;
        let (test, api_id, from) = match data.len() {
            263 | 275 if telethon => (false, 0, data.len() - KEY_BYTES),
            271 => (data[5] != 0, i32::from_be_bytes([data[1], data[2], data[3], data[4]]), 6),
            263 | 267 => (data[1] != 0, 0, 2),
            _ => return Err(wrong()),
        };
        let end = from + KEY_BYTES;
        let user = if telethon { 0 } else { data[end..data.len() - 1].iter().fold(0, |n: i64, b| n << 8 | *b as i64) };
        if !(1..=if test { 3 } else { 5 }).contains(&data[0]) || api_id < 0 {
            return Err(wrong());
        }
        let key = data[from..end].try_into().map_err(|_| wrong())?;
        Ok(Session { dc: data[0] as i32 + if test { TEST_SERVERS } else { 0 }, api_id, key, user, is_bot: !telethon && data[data.len() - 1] != 0 })
    }

    pub fn text(&self) -> String {
        let mut out = Vec::with_capacity(KEY_BYTES + 15);
        out.push((self.dc % TEST_SERVERS) as u8);
        out.extend_from_slice(&self.api_id.to_be_bytes());
        out.push((self.dc > TEST_SERVERS) as u8);
        out.extend_from_slice(&self.key);
        out.extend_from_slice(&self.user.to_be_bytes());
        out.push(self.is_bot as u8);
        URL_SAFE_NO_PAD.encode(out)
    }
}
