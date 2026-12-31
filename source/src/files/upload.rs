// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::source::{Data, Given, Origin};
use super::watch::Watch;
use super::{ask, begin};
use crate::accounts::{Account, ApiError};
use crate::config::Limit;
use crate::constants::files::{BIG_FILE, MOST_UPLOAD_PARTS, PARTS_AT_ONCE, SENT_BEFORE, UPLOADS_KEPT, UPLOADS_KEPT_FOR, UPLOAD_PART};
use crate::constants::telegram::YES;
use crate::engine::{put_bytes, u32_at, Failure};
use crate::utils;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::watch;
use tokio::task::JoinSet;

pub type Uploads = RefCell<HashMap<Origin, Upload>>;

pub struct Upload {
    began: f64,
    file: watch::Receiver<Option<Value>>,
}

impl Upload {
    fn is_usable(&self) -> bool {
        utils::now() - self.began < UPLOADS_KEPT_FOR && (self.file.borrow().is_some() || self.file.has_changed().is_ok())
    }

    fn number(&self) -> Option<i64> {
        self.file.borrow().as_ref()?["id"].as_i64()
    }
}

async fn part(me: Rc<Account>, data: Data, id: i64, number: u32, parts: Option<i32>) -> Result<u64, ApiError> {
    let data = data.part(number as u64 * UPLOAD_PART as u64, UPLOAD_PART).await;
    let data = data.map_err(|e| ApiError::bad(format!("the file on this server cannot be read ({e}).")))?;
    let size = data.len() as u64;
    put(&me, data, id, number, parts).await.map(|()| size)
}

async fn put(me: &Rc<Account>, data: impl AsRef<[u8]>, id: i64, number: u32, parts: Option<i32>) -> Result<(), ApiError> {
    let mut body = begin(me, if parts.is_some() { "upload.saveBigFilePart" } else { "upload.saveFilePart" });
    body.reserve(data.as_ref().len() + 28);
    body.extend_from_slice(&id.to_le_bytes());
    body.extend_from_slice(&number.to_le_bytes());
    if let Some(parts) = parts {
        body.extend_from_slice(&parts.to_le_bytes());
    }
    put_bytes(&mut body, data.as_ref());
    drop(data);
    let body = Rc::new(body);
    for _ in 0..3 {
        if u32_at(&ask(me, me.home(), body.clone()).await?, 0) == Some(YES) {
            return Ok(());
        }
    }
    Err(Failure::down("Telegram did not accept a part of the file").into())
}

pub async fn shared(me: &Rc<Account>, given: &Given, watch: Option<&Watch>) -> Result<Value, ApiError> {
    let Some(origin) = &given.origin else { return upload(me, given, watch).await };
    let known = me.files.uploads.borrow().get(origin).filter(|known| known.is_usable()).map(|known| known.file.clone());
    if let Some(mut known) = known {
        let found = known.wait_for(Option::is_some).await.ok().and_then(|file| file.clone());
        let Some(mut file) = found else { return upload(me, given, watch).await };
        crate::debug!("[{}] {} is already uploaded.", me.id, given.name);
        if let Some(watch) = watch {
            watch.expect(given.data.size());
            watch.add(given.data.size());
        }
        file["name"] = given.name.as_str().into();
        return Ok(file);
    }
    let (tell, file) = watch::channel(None);
    {
        let mut all = me.files.uploads.borrow_mut();
        if all.len() >= UPLOADS_KEPT {
            all.retain(|_, one| one.is_usable());
        }
        if all.len() >= UPLOADS_KEPT {
            all.clear();
        }
        all.insert(origin.clone(), Upload { began: utils::now(), file });
    }
    let file = upload(me, given, watch).await?;
    if origin.still_fits(&given.data) {
        tell.send_replace(Some(file.clone()));
    }
    Ok(file)
}

pub fn forget(me: &Account, used: &[i64], since: f64) -> bool {
    let mut is_older = false;
    me.files.uploads.borrow_mut().retain(|_, one| {
        let is_used = one.number().is_some_and(|number| used.contains(&number));
        is_older |= is_used && one.began < since;
        !is_used
    });
    is_older
}

pub async fn upload(me: &Rc<Account>, given: &Given, watch: Option<&Watch>) -> Result<Value, ApiError> {
    match watch {
        Some(watch) => watch.unless_stopped("upload", whole(me, given, watch)).await,
        None => whole(me, given, &Watch::default()).await,
    }
}

async fn whole(me: &Rc<Account>, given: &Given, watch: &Watch) -> Result<Value, ApiError> {
    let size = given.data.size();
    if size == 0 {
        return Err(ApiError::bad("file must be non-empty"));
    }
    let parts = size.div_ceil(UPLOAD_PART as u64);
    if parts > MOST_UPLOAD_PARTS {
        return Err(ApiError::new(413, "Request Entity Too Large: file is too big"));
    }
    let big = |id: i64| json!({ "_": "inputFileBig", "id": id, "parts": parts, "name": given.name });
    if let Data::Sent { id, .. } = given.data {
        return Ok(big(id));
    }
    let (began, id) = (utils::now(), utils::random_id());
    crate::debug!("[{}] An upload of {size} bytes begins.", me.id);
    watch.expect(size);
    let in_all = (size > BIG_FILE).then_some(parts as i32);
    let mut flying = JoinSet::new();
    let mut next = 0;
    loop {
        while next < parts as u32 && flying.len() < PARTS_AT_ONCE {
            flying.spawn_local(part(me.clone(), given.data.clone(), id, next, in_all));
            next += 1;
        }
        let Some(done) = flying.join_next().await else { break };
        watch.add(done.unwrap_or_else(|_| Err(ApiError::new(500, "Internal Server Error: the upload failed inside the program.")))?);
    }
    crate::debug!("[{}] Uploaded {}", me.id, utils::speed(size, began));
    Ok(match in_all {
        Some(_) => big(id),
        None => json!({ "_": "inputFile", "id": id, "parts": parts, "name": given.name, "md5_checksum": "" }),
    })
}

pub struct Piece {
    pub id: i64,
    pub number: u32,
    pub data: Vec<u8>,
    pub file_size: Option<u64>,
    pub name: String,
}

pub async fn piece(me: &Rc<Account>, given: Piece) -> Result<Value, ApiError> {
    let Piece { id, number, data, file_size, name } = given;
    let end = number as u64 * UPLOAD_PART as u64 + data.len() as u64;
    let is_whole = if file_size.is_some() { !data.is_empty() && data.len() <= UPLOAD_PART } else { data.len() == UPLOAD_PART };
    if !is_whole {
        return Err(ApiError::bad(format!("a part must have {UPLOAD_PART} bytes; only the last one, which comes with file_size, can be shorter.")));
    }
    if file_size.is_some_and(|size| size != end) {
        return Err(ApiError::bad(format!("file_size must be {end} when the file ends with this part.")));
    }
    if end > me.meter.bytes(Limit::UploadMb) || number as u64 >= MOST_UPLOAD_PARTS {
        return Err(ApiError::new(413, "Request Entity Too Large: file is too big"));
    }
    let size = data.len();
    put(me, data, id, number, Some(if file_size.is_some() { number as i32 + 1 } else { -1 })).await?;
    let mut out = json!({ "size": size });
    if file_size.is_some() {
        out["file"] = format!("{SENT_BEFORE}{id}/{end}/{name}").into();
    }
    Ok(out)
}
