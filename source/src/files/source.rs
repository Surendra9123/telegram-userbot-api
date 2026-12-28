// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::ApiError;
use crate::util;
use bytes::Bytes;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::Path;
use std::sync::Arc;

pub const IN_MEMORY: usize = 1 << 20;
const WRITTEN_AT_ONCE: usize = 1 << 20;

const TYPES: [(&str, &str); 38] = [
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("svg", "image/svg+xml"),
    ("heic", "image/heic"),
    ("tif", "image/tiff"),
    ("mp4", "video/mp4"),
    ("m4v", "video/x-m4v"),
    ("mov", "video/quicktime"),
    ("webm", "video/webm"),
    ("mkv", "video/x-matroska"),
    ("avi", "video/x-msvideo"),
    ("3gp", "video/3gpp"),
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("oga", "audio/ogg"),
    ("ogg", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("wav", "audio/x-wav"),
    ("flac", "audio/flac"),
    ("aac", "audio/aac"),
    ("pdf", "application/pdf"),
    ("zip", "application/zip"),
    ("gz", "application/gzip"),
    ("rar", "application/vnd.rar"),
    ("7z", "application/x-7z-compressed"),
    ("apk", "application/vnd.android.package-archive"),
    ("tgs", "application/x-tgsticker"),
    ("json", "application/json"),
    ("doc", "application/msword"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    ("csv", "text/csv"),
    ("html", "text/html"),
    ("txt", "text/plain"),
];

pub fn type_of(ending: &str) -> Option<&'static str> {
    TYPES.iter().find(|t| t.0 == ending).map(|t| t.1)
}

pub fn ending_of(mime: &str) -> &'static str {
    TYPES.iter().find(|t| t.1 == mime).map_or("", |t| t.0)
}

pub fn ending_in(name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("", |n| n.1);
    if ending.len() <= 8 && ending.bytes().all(|b| b.is_ascii_alphanumeric()) { ending.to_ascii_lowercase() } else { String::new() }
}

#[derive(Clone)]
pub enum Data {
    Memory(Bytes),
    Disk(Arc<File>, u64),
}

#[derive(Clone)]
pub struct Given {
    pub name: String,
    pub mime: String,
    pub data: Data,
}

fn disk(e: std::io::Error) -> ApiError {
    ApiError::new(500, format!("Internal Server Error: the file cannot be kept on this server ({e})"))
}

async fn aside<T: Send + 'static>(work: impl FnOnce() -> std::io::Result<T> + Send + 'static) -> std::io::Result<T> {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|e| Err(std::io::Error::other(e)))
}

impl Data {
    pub fn size(&self) -> u64 {
        match self {
            Data::Memory(bytes) => bytes.len() as u64,
            Data::Disk(_, size) => *size,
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
                    file.read_exact_at(&mut out, from).map(|_| Bytes::from(out))
                };
                aside(read).await
            }
        }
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

    pub async fn local(path: &str, most: u64) -> Result<Self, ApiError> {
        let missing = |e: std::io::Error| ApiError::bad(format!("the file on this server cannot be read ({e})"));
        let there = path.to_string();
        let open = move || {
            let whole = std::fs::canonicalize(there)?;
            if whole.starts_with(std::env::current_dir()?.canonicalize()?) {
                return Err(std::io::Error::other("it belongs to this program's own data"));
            }
            let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(whole)?;
            let about = file.metadata()?;
            if about.is_file() { Ok((file, about.len())) } else { Err(std::io::Error::other("it is not a file")) }
        };
        let (file, size) = aside(open).await.map_err(missing)?;
        if size > most {
            return Err(too_big());
        }
        let name = Path::new(path).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        Ok(Given { name, mime: String::new(), data: Data::Disk(Arc::new(file), size) })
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
        if util::free_disk() < least {
            return Err(ApiError::new(507, "Insufficient Storage: the disk of this server is full, try again later"));
        }
        let (known, at, buffer) = (self.file.clone(), self.written, std::mem::take(&mut self.buffer));
        let work = move || {
            let file = match known {
                Some(file) => file,
                None => Arc::new(OpenOptions::new().read(true).write(true).mode(0o600).custom_flags(libc::O_TMPFILE).open(".")?),
            };
            file.write_all_at(&buffer, at)?;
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
