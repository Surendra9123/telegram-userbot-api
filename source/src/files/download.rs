// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::id::FileId;
use super::{ask, begin, is_old, reference, renew};
use crate::accounts::{Account, ApiError};
use crate::config::Limit;
use crate::constants::files::{DOWNLOAD_PART, DOWNLOAD_TRIES, PARTS_AT_ONCE};
use crate::constants::telegram::{FILE_DATA_AT, UPLOAD_FILE};
use crate::engine::{bytes_at, u32_at, Failure};
use crate::utils;
use bytes::Bytes;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;
use tokio::sync::{mpsc, Mutex};
use tokio::task::JoinSet;

pub type Piece = Result<Bytes, std::io::Error>;

pub enum Found {
    Whole(Bytes),
    Flow(mpsc::Receiver<Piece>),
}

struct Work {
    me: Rc<Account>,
    file: FileId,
    range: Range<u64>,
    dc: Cell<i32>,
    reference: RefCell<Vec<u8>>,
    turn: Mutex<()>,
}

fn unreadable() -> ApiError {
    ApiError::new(500, "Internal Server Error: Telegram's answer to a file request cannot be read.")
}

impl Work {
    async fn fresh(&self, old: &[u8]) -> Result<(), ApiError> {
        let _turn = self.turn.lock().await;
        if *self.reference.borrow() == old {
            let new = renew(&self.me, &self.file).await?;
            *self.reference.borrow_mut() = new;
        }
        Ok(())
    }

    async fn part(&self, number: u64) -> Result<Bytes, ApiError> {
        let mut last = Failure::Timeout;
        for _ in 0..DOWNLOAD_TRIES {
            let used = self.reference.borrow().clone();
            let place = self.me.app.schema.write_type("InputFileLocation", &self.file.location(&used)).map_err(ApiError::bad)?;
            let mut body = begin(&self.me, "upload.getFile");
            body.extend_from_slice(&0u32.to_le_bytes());
            body.extend_from_slice(&place);
            body.extend_from_slice(&(number * DOWNLOAD_PART).to_le_bytes());
            body.extend_from_slice(&(DOWNLOAD_PART as u32).to_le_bytes());
            let e = match ask(&self.me, self.dc.get(), Rc::new(body)).await {
                Ok(answer) => return self.cut(number, answer),
                Err(e) => e,
            };
            match (&e, e.other_dc()) {
                (_, Some(dc)) => self.dc.set(dc),
                (Failure::Refused(_, text), _) if is_old(text) => self.fresh(&used).await?,
                (Failure::Refused(_, text), _) if ["LOCATION_INVALID", "FILE_ID_INVALID"].contains(&text.as_str()) => {
                    return Err(ApiError::bad("wrong file_id or the file is temporarily unavailable"));
                }
                _ => return Err(e.into()),
            }
            last = e;
        }
        Err(last.into())
    }

    fn cut(&self, number: u64, mut answer: Vec<u8>) -> Result<Bytes, ApiError> {
        if u32_at(&answer, 0) != Some(UPLOAD_FILE) {
            return Err(unreadable());
        }
        let size = bytes_at(&answer, FILE_DATA_AT).ok_or_else(unreadable)?.len();
        let begin = FILE_DATA_AT + if size < 254 { 1 } else { 4 };
        let start = number * DOWNLOAD_PART;
        if self.file.size > 0 && (size as u64) < (self.range.end - start).min(DOWNLOAD_PART) {
            return Err(ApiError::new(500, "Internal Server Error: the file at Telegram is shorter than expected."));
        }
        answer.truncate(begin + size);
        let inside = |at: u64| (at.saturating_sub(start).min(size as u64)) as usize;
        Ok(Bytes::from(answer).slice(begin + inside(self.range.start)..begin + inside(self.range.end)))
    }
}

struct Parts {
    work: Rc<Work>,
    flying: JoinSet<(u64, Result<Bytes, ApiError>)>,
    early: BTreeMap<u64, Result<Bytes, ApiError>>,
    first: u64,
    wanted: u64,
    next: u64,
    end: u64,
    most: Option<u64>,
}

impl Parts {
    async fn next(&mut self) -> Option<Result<Bytes, ApiError>> {
        if self.wanted >= self.end {
            return None;
        }
        let at_once = if self.most.is_some() { (2 * (self.wanted - self.first) as usize).clamp(1, PARTS_AT_ONCE) } else { PARTS_AT_ONCE };
        while self.next < self.end && self.flying.len() + self.early.len() < at_once {
            let (work, number) = (self.work.clone(), self.next);
            self.flying.spawn_local(async move { (number, work.part(number).await) });
            self.next += 1;
        }
        loop {
            if let Some(part) = self.early.remove(&self.wanted) {
                self.wanted += 1;
                return self.checked(part);
            }
            match self.flying.join_next().await {
                Some(Ok((number, part))) => self.early.insert(number, part),
                _ => return Some(Err(ApiError::new(500, "Internal Server Error: the download failed inside the program."))),
            };
        }
    }

    fn checked(&mut self, part: Result<Bytes, ApiError>) -> Option<Result<Bytes, ApiError>> {
        let (Ok(data), Some(most)) = (&part, self.most) else { return Some(part) };
        let size = data.len() as u64;
        if (self.wanted - 1) * DOWNLOAD_PART + size > most {
            return Some(Err(ApiError::bad("file is too big")));
        }
        if size < DOWNLOAD_PART {
            self.end = self.wanted;
        }
        (size > 0).then_some(part)
    }
}

fn work(me: &Rc<Account>, file: FileId, range: Range<u64>) -> Work {
    Work { me: me.clone(), range, dc: Cell::new(file.dc), reference: RefCell::new(reference(me, &file)), file, turn: Mutex::new(()) }
}

pub async fn whole(me: &Rc<Account>, file: FileId) -> Result<Found, ApiError> {
    let end = if file.size > 0 { file.size as u64 } else { u64::MAX };
    read(me, file, 0..end).await
}

pub async fn piece(me: &Rc<Account>, file: FileId, range: Range<u64>) -> Result<Vec<u8>, ApiError> {
    let most = if file.size == 0 { me.meter.bytes(Limit::DownloadMb) } else { u64::MAX };
    let work = work(me, file, range.clone());
    let mut data = Vec::new();
    let mut at = range.start;
    while at < range.end {
        let number = at / DOWNLOAD_PART;
        let part = work.part(number).await?;
        data.extend_from_slice(&part);
        at += part.len() as u64;
        if at > most {
            return Err(ApiError::bad("file is too big"));
        }
        if at < range.end.min((number + 1) * DOWNLOAD_PART) {
            break;
        }
    }
    Ok(data)
}

pub async fn read(me: &Rc<Account>, file: FileId, range: Range<u64>) -> Result<Found, ApiError> {
    if range.is_empty() {
        return Ok(Found::Whole(Bytes::new()));
    }
    let (first, end) = (range.start / DOWNLOAD_PART, range.end.div_ceil(DOWNLOAD_PART));
    let most = (file.size == 0).then(|| me.meter.bytes(Limit::DownloadMb));
    let (began, id, dc) = (utils::now(), file.id, file.dc);
    crate::debug!("[{}] The download of file {id} from data center {dc} begins.", me.id);
    let work = work(me, file, range);
    let mut parts = Parts { work: Rc::new(work), flying: JoinSet::new(), early: BTreeMap::new(), first, wanted: first, next: first, end, most };
    let start = parts.next().await.unwrap_or_else(|| Ok(Bytes::new()))?;
    if parts.wanted >= parts.end {
        crate::debug!("[{}] Downloaded file {id}: {}", me.id, utils::speed(start.len() as u64, began));
        return Ok(Found::Whole(start));
    }
    let (tx, rx) = mpsc::channel(2);
    tokio::task::spawn_local(async move {
        let (mut data, mut size) = (start, 0);
        let me = parts.work.me.clone();
        loop {
            size += data.len() as u64;
            if tx.send(Ok(data)).await.is_err() {
                break;
            }
            let next = tokio::select! {
                next = parts.next() => next,
                _ = tx.closed() => break,
            };
            data = match next {
                Some(Ok(data)) => data,
                Some(Err(e)) => {
                    crate::warning!("[{}] The download of file {id} was cut off after {size} bytes: {}", me.id, e.text);
                    let _ = tx.send(Err(std::io::Error::other(e.text))).await;
                    return;
                }
                None => {
                    crate::debug!("[{}] Downloaded file {id}: {}", me.id, utils::speed(size, began));
                    return;
                }
            };
        }
        crate::info!("[{}] The download of file {id} was not wanted any more after {size} bytes.", me.id);
    });
    Ok(Found::Flow(rx))
}
