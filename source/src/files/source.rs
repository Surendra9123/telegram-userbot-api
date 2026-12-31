// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::id::FileId;
use crate::accounts::ApiError;
use crate::constants::files::{FINE_CLOCK, IN_MEMORY, ROUGH_CLOCK, SECOND, SENT_BEFORE, WRITTEN_AT_ONCE};
use crate::constants::formats::MIME_TYPES;
use crate::utils::system;
use bytes::Bytes;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn type_of(ending: &str) -> Option<&'static str> {
    MIME_TYPES.iter().find(|t| t.0 == ending).map(|t| t.1)
}

pub fn ending_of(mime: &str) -> &'static str {
    MIME_TYPES.iter().find(|t| t.1 == mime).map_or("", |t| t.0)
}

pub fn ending_in(name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("", |n| n.1);
    if ending.len() <= 8 && ending.bytes().all(|b| b.is_ascii_alphanumeric()) { ending.to_ascii_lowercase() } else { String::new() }
}

#[derive(Clone)]
pub enum Data {
    Memory(Bytes),
    Disk(Arc<File>, u64),
    Sent { id: i64, size: u64 },
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Origin {
    path: PathBuf,
    size: u64,
    stamp: [i128; 3],
}

#[derive(Clone)]
pub struct Given {
    pub name: String,
    pub mime: String,
    pub data: Data,
    pub origin: Option<Origin>,
}

pub enum Source {
    Known(Box<FileId>),
    New(Given),
}

fn disk(e: std::io::Error) -> ApiError {
    ApiError::new(500, format!("Internal Server Error: the file cannot be kept on this server ({e})."))
}

async fn aside<T: Send + 'static>(work: impl FnOnce() -> std::io::Result<T> + Send + 'static) -> std::io::Result<T> {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|e| Err(std::io::Error::other(e)))
}

impl Data {
    pub fn size(&self) -> u64 {
        match self {
            Data::Memory(bytes) => bytes.len() as u64,
            Data::Disk(_, size) | Data::Sent { size, .. } => *size,
        }
    }

    pub async fn part(&self, from: u64, most: usize) -> std::io::Result<Bytes> {
        let size = (self.size().saturating_sub(from)).min(most as u64) as usize;
        match self {
            Data::Memory(bytes) => Ok(bytes.slice(from as usize..from as usize + size)),
            Data::Disk(file, _) => {
                let file = file.clone();
                let read = move || {
                    let mut out = vec![0; size];
                    system::read_at(&file, &mut out, from).map(|_| Bytes::from(out))
                };
                aside(read).await
            }
            Data::Sent { .. } => Err(std::io::Error::other("it is already at Telegram")),
        }
    }
}

impl Origin {
    fn of(path: PathBuf, file: &File) -> std::io::Result<Self> {
        let about = file.metadata()?;
        Ok(Origin { path, size: about.len(), stamp: system::stamp(&about) })
    }

    fn is_settled(&self) -> bool {
        let last = self.stamp[1].max(self.stamp[2]);
        let margin = if last % SECOND == 0 { ROUGH_CLOCK } else { FINE_CLOCK };
        SystemTime::now().duration_since(UNIX_EPOCH).is_ok_and(|now| now.as_nanos() as i128 - last > margin)
    }

    pub fn still_fits(&self, data: &Data) -> bool {
        matches!(data, Data::Disk(file, _) if Origin::of(self.path.clone(), file).is_ok_and(|now| now == *self))
    }
}

impl Given {
    pub fn mime(&self) -> String {
        let plain = self.mime.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
        match type_of(&ending_in(&self.name)) {
            Some(known) => known.to_string(),
            None if plain.contains('/') => plain,
            None => "application/octet-stream".into(),
        }
    }

    pub fn sent(text: &str) -> Option<Self> {
        let mut parts = text.strip_prefix(SENT_BEFORE)?.splitn(3, '/');
        let (id, size) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        Some(Given { name: parts.next()?.into(), mime: String::new(), data: Data::Sent { id, size }, origin: None })
    }

    pub async fn local(path: &str, most: u64) -> Result<Self, ApiError> {
        let missing = |e: std::io::Error| ApiError::bad(format!("the file on this server cannot be read ({e})."));
        let there = path.to_string();
        let open = move || {
            let whole = std::fs::canonicalize(there)?;
            if whole.starts_with(std::env::current_dir()?.canonicalize()?) {
                return Err(std::io::Error::other("it belongs to this program's own data"));
            }
            let file = system::open_to_read(&whole)?;
            if !file.metadata()?.is_file() {
                return Err(std::io::Error::other("it is not a file"));
            }
            let origin = Origin::of(whole, &file)?;
            Ok((file, origin))
        };
        let (file, origin) = aside(open).await.map_err(missing)?;
        let size = origin.size;
        if size > most {
            return Err(too_big());
        }
        let name = Path::new(path).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        Ok(Given { name, mime: String::new(), data: Data::Disk(Arc::new(file), size), origin: Some(origin).filter(Origin::is_settled) })
    }
}

#[derive(Clone, Copy)]
pub struct Room {
    pub texts: usize,
    pub file: u64,
    pub free_disk: Option<u64>,
}

impl Room {
    pub const fn small(texts: usize) -> Self {
        Room { texts, file: texts as u64, free_disk: None }
    }
}

pub struct Spool {
    room: Room,
    in_memory: usize,
    buffer: Vec<u8>,
    file: Option<Arc<File>>,
    written: u64,
}

fn too_big() -> ApiError {
    ApiError::new(413, "Request Entity Too Large: file is too big")
}

impl Spool {
    pub fn new(room: Room) -> Self {
        Spool { room, in_memory: IN_MEMORY, buffer: Vec::new(), file: None, written: 0 }
    }

    pub fn within(mut self, memory: usize) -> Self {
        self.in_memory = memory;
        self
    }

    pub fn size(&self) -> u64 {
        self.written + self.buffer.len() as u64
    }

    pub async fn add(&mut self, data: &[u8]) -> Result<(), ApiError> {
        if self.size() + data.len() as u64 > self.room.file {
            return Err(too_big());
        }
        self.buffer.extend_from_slice(data);
        let most = if self.file.is_some() { WRITTEN_AT_ONCE } else { self.in_memory };
        if self.buffer.len() >= most { self.write().await } else { Ok(()) }
    }

    async fn write(&mut self) -> Result<(), ApiError> {
        let Some(least) = self.room.free_disk else { return Err(too_big()) };
        if system::free_disk() < least {
            return Err(ApiError::new(507, "Insufficient Storage: the disk of this server is full; try again later."));
        }
        let (known, at, buffer) = (self.file.clone(), self.written, std::mem::take(&mut self.buffer));
        let work = move || {
            let file = match known {
                Some(file) => file,
                None => Arc::new(system::nameless_file()?),
            };
            system::write_at(&file, &buffer, at)?;
            Ok((file, buffer))
        };
        let (file, mut buffer) = aside(work).await.map_err(disk)?;
        self.written += buffer.len() as u64;
        buffer.clear();
        (self.file, self.buffer) = (Some(file), buffer);
        Ok(())
    }

    pub async fn done(mut self) -> Result<Data, ApiError> {
        if self.file.is_some() && !self.buffer.is_empty() {
            self.write().await?;
        }
        Ok(match self.file {
            Some(file) => Data::Disk(file, self.written),
            None => Data::Memory(self.buffer.into()),
        })
    }
}
