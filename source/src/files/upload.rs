// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::source::{Given, Origin};
use super::{ask, begin};
use crate::accounts::{Account, ApiError};
use crate::constants::files::{BIG_FILE, MOST_UPLOAD_PARTS, PARTS_AT_ONCE, UPLOADS_KEPT, UPLOADS_KEPT_FOR, UPLOAD_PART};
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

struct Work {
    me: Rc<Account>,
    given: Given,
    id: i64,
    parts: u32,
    big: bool,
}

async fn part(work: Rc<Work>, number: u32) -> Result<(), ApiError> {
    let data = work.given.data.part(number as u64 * UPLOAD_PART as u64, UPLOAD_PART).await;
    let data = data.map_err(|e| ApiError::bad(format!("the file on this server cannot be read ({e}).")))?;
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

pub async fn shared(me: &Rc<Account>, given: &Given) -> Result<Value, ApiError> {
    let Some(origin) = &given.origin else { return upload(me, given).await };
    let known = me.files.uploads.borrow().get(origin).filter(|known| known.is_usable()).map(|known| known.file.clone());
    if let Some(mut known) = known {
        let found = known.wait_for(Option::is_some).await.ok().and_then(|file| file.clone());
        let Some(mut file) = found else { return upload(me, given).await };
        crate::debug!("[{}] {} is already uploaded.", me.id, given.name);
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
    let file = upload(me, given).await?;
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

pub async fn upload(me: &Rc<Account>, given: &Given) -> Result<Value, ApiError> {
    let size = given.data.size();
    if size == 0 {
        return Err(ApiError::bad("file must be non-empty"));
    }
    let parts = size.div_ceil(UPLOAD_PART as u64);
    if parts > MOST_UPLOAD_PARTS {
        return Err(ApiError::new(413, "Request Entity Too Large: file is too big"));
    }
    let began = utils::now();
    crate::debug!("[{}] An upload of {size} bytes begins.", me.id);
    let work = Rc::new(Work { me: me.clone(), given: given.clone(), id: utils::random_id(), parts: parts as u32, big: size > BIG_FILE });
    let mut flying = JoinSet::new();
    let mut next = 0;
    loop {
        while next < work.parts && flying.len() < PARTS_AT_ONCE {
            flying.spawn_local(part(work.clone(), next));
            next += 1;
        }
        let Some(done) = flying.join_next().await else { break };
        done.unwrap_or_else(|_| Err(ApiError::new(500, "Internal Server Error: the upload failed inside the program.")))?;
    }
    crate::debug!("[{}] Uploaded {}", me.id, utils::speed(size, began));
    Ok(match work.big {
        true => json!({ "_": "inputFileBig", "id": work.id, "parts": parts, "name": given.name }),
        false => json!({ "_": "inputFile", "id": work.id, "parts": parts, "name": given.name, "md5_checksum": "" }),
    })
}
