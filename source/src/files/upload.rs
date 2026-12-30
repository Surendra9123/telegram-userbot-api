// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::source::Given;
use super::{ask, begin};
use crate::accounts::{Account, ApiError};
use crate::engine::{put_bytes, u32_at, Failure};
use crate::schema::YES;
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;
use tokio::task::JoinSet;

const PART: usize = 512 << 10;
const BIG: u64 = 10 << 20;
const MOST_PARTS: u64 = 8000;
const AT_ONCE: usize = 8;

struct Work {
    me: Rc<Account>,
    given: Given,
    id: i64,
    parts: u32,
    big: bool,
}

async fn part(work: Rc<Work>, number: u32) -> Result<(), ApiError> {
    let data = work.given.data.part(number as u64 * PART as u64, PART).await;
    let data = data.map_err(|e| ApiError::bad(format!("the file on this server cannot be read ({e})")))?;
    let mut body = begin(&work.me, if work.big { "upload.saveBigFilePart" } else { "upload.saveFilePart" });
    body.reserve(data.len() + 28);
    body.extend_from_slice(&work.id.to_le_bytes());
    body.extend_from_slice(&number.to_le_bytes());
    if work.big {
        body.extend_from_slice(&work.parts.to_le_bytes());
    }
    put_bytes(&mut body, &data);
    drop(data);
    let body = Rc::new(body);
    for _ in 0..3 {
        if u32_at(&ask(&work.me, work.me.home(), body.clone()).await?, 0) == Some(YES) {
            return Ok(());
        }
    }
    Err(Failure::down("Telegram did not accept a part of the file").into())
}

pub async fn upload(me: &Rc<Account>, given: &Given) -> Result<Value, ApiError> {
    let size = given.data.size();
    if size == 0 {
        return Err(ApiError::bad("file must be non-empty"));
    }
    let parts = size.div_ceil(PART as u64);
    if parts > MOST_PARTS {
        return Err(ApiError::new(413, "Request Entity Too Large: file is too big"));
    }
    let began = utils::now();
    crate::debug!("[{}] an upload of {size} bytes begins", me.id);
    let work = Rc::new(Work { me: me.clone(), given: given.clone(), id: utils::random_id(), parts: parts as u32, big: size > BIG });
    let mut flying = JoinSet::new();
    let mut next = 0;
    loop {
        while next < work.parts && flying.len() < AT_ONCE {
            flying.spawn_local(part(work.clone(), next));
            next += 1;
        }
        let Some(done) = flying.join_next().await else { break };
        done.unwrap_or_else(|_| Err(ApiError::new(500, "Internal Server Error: the upload failed inside the program")))?;
    }
    crate::debug!("[{}] uploaded {}", me.id, utils::speed(size, began));
    Ok(match work.big {
        true => json!({ "_": "inputFileBig", "id": work.id, "parts": parts, "name": given.name }),
        false => json!({ "_": "inputFile", "id": work.id, "parts": parts, "name": given.name, "md5_checksum": "" }),
    })
}
