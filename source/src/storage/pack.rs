// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::constants::storage::{PACKED, PACK_HEAD, PACK_LEVEL};
use std::sync::{Mutex, OnceLock};
use zstd::bulk::{Compressor, Decompressor};

const WORDS: &[u8] = include_bytes!("../../schema/pack.words");

struct Tools {
    press: Compressor<'static>,
    open: Decompressor<'static>,
}

fn tools() -> Option<&'static Mutex<Tools>> {
    static TOOLS: OnceLock<Option<Mutex<Tools>>> = OnceLock::new();
    let make = || -> std::io::Result<Mutex<Tools>> {
        let mut press = Compressor::with_dictionary(PACK_LEVEL, WORDS)?;
        press.include_contentsize(false)?;
        press.include_checksum(false)?;
        press.include_dictid(false)?;
        Ok(Mutex::new(Tools { press, open: Decompressor::with_dictionary(WORDS)? }))
    };
    TOOLS.get_or_init(|| make().ok()).as_ref()
}

pub fn pack(text: &str) -> Vec<u8> {
    let small = tools().and_then(|t| t.lock().ok()?.press.compress(text.as_bytes()).ok());
    match small {
        Some(small) if small.len() + PACK_HEAD < text.len() => {
            let mut out = Vec::with_capacity(PACK_HEAD + small.len());
            out.push(PACKED);
            out.extend_from_slice(&(text.len() as u32).to_le_bytes());
            out.extend_from_slice(&small);
            out
        }
        _ => text.as_bytes().to_vec(),
    }
}

pub fn unpack(data: Vec<u8>) -> Option<String> {
    if data.first() != Some(&PACKED) {
        return String::from_utf8(data).ok();
    }
    let size = u32::from_le_bytes(data.get(1..PACK_HEAD)?.try_into().ok()?) as usize;
    let whole = tools()?.lock().ok()?.open.decompress(&data[PACK_HEAD..], size).ok()?;
    if whole.len() == size { String::from_utf8(whole).ok() } else { None }
}
