// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::accounts::peers::channel_id;
use crate::constants::files::{ANY_SIZE, BIG_PHOTO, FILE_ID_VERSION, FROM_STORY, HAS_REFERENCE, LONGEST_ENDING, PLACE_MARK, SMALL_PHOTO, WITHOUT_VOLUME, WITH_MINOR};
use crate::constants::formats::{FILE_KINDS, TELEGRAM_FILE_KINDS};
use crate::engine::bytes_at;
use crate::schema::decode::base64_of;
use crate::schema::encode::from_base64;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{json, Value};

#[derive(Clone, Copy, Default)]
pub struct Place {
    pub account: i64,
    pub chat: i64,
    pub message: i64,
    pub from: u8,
}

#[derive(Clone, Default)]
pub struct FileId {
    kind: u8,
    pub dc: i32,
    pub id: i64,
    pub hash: i64,
    pub size: i64,
    pub place: Place,
    ending: String,
    thumb: String,
    pub reference: Vec<u8>,
}

fn small(text: &str) -> &str {
    text.get(..text.len().min(LONGEST_ENDING)).unwrap_or("")
}

fn number(kind: &str) -> Option<u8> {
    FILE_KINDS.iter().position(|k| k.0 == kind).map(|n| n as u8)
}

fn unpacked(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 * data.len());
    let mut from = data.iter();
    while let Some(byte) = from.next() {
        match byte {
            0 => out.resize(out.len() + from.next().map_or(0, |n| *n as usize), 0),
            byte => out.push(*byte),
        }
    }
    out
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (out, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(out)
    }

    fn long(&mut self) -> Option<i64> {
        self.take(8)?.try_into().ok().map(i64::from_le_bytes)
    }

    fn int(&mut self) -> Option<i32> {
        self.take(4)?.try_into().ok().map(i32::from_le_bytes)
    }

    fn bytes(&mut self) -> Option<&'a [u8]> {
        let out = bytes_at(self.0, 0)?;
        self.take((out.len() + if out.len() < 254 { 1 } else { 4 }).next_multiple_of(4))?;
        Some(out)
    }

    fn short(&mut self) -> Option<&'a [u8]> {
        let n = self.take(1)?[0] as usize;
        self.take(n)
    }

    fn text(&mut self) -> Option<String> {
        let text = std::str::from_utf8(self.short()?).ok()?;
        text.bytes().all(|b| b.is_ascii_alphanumeric()).then(|| text.to_string())
    }
}

impl FileId {
    pub fn new(media: &Value, kind: &str, thumb: &str, size: i64, ending: &str, place: Place) -> Option<Self> {
        Some(FileId {
            kind: number(kind)?,
            dc: media["dc_id"].as_i64()? as i32,
            id: media["id"].as_i64()?,
            hash: media["access_hash"].as_i64()?,
            size,
            place,
            ending: small(ending).to_string(),
            thumb: small(thumb).to_string(),
            reference: from_base64(media["file_reference"].as_str()?)?,
        })
    }

    pub fn of_chat(photo: &Value, big: bool, hash: i64, place: Place) -> Option<Self> {
        Some(FileId {
            kind: number("chat_photo")?,
            dc: photo["dc_id"].as_i64()? as i32,
            id: photo["photo_id"].as_i64()?,
            hash,
            place,
            ending: "jpg".into(),
            thumb: if big { BIG_PHOTO } else { SMALL_PHOTO }.into(),
            ..FileId::default()
        })
    }

    pub fn text(&self) -> String {
        let mut out = vec![FILE_ID_VERSION, self.kind, self.dc as u8, self.place.from];
        for n in [self.id, self.hash, self.size, self.place.account, self.place.chat, self.place.message] {
            out.extend_from_slice(&n.to_le_bytes());
        }
        for part in [self.ending.as_bytes(), self.thumb.as_bytes(), &self.reference[..self.reference.len().min(255)]] {
            out.push(part.len() as u8);
            out.extend_from_slice(part);
        }
        URL_SAFE_NO_PAD.encode(out)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let data = URL_SAFE_NO_PAD.decode(text.trim()).ok()?;
        match Self::usual(&unpacked(&data)) {
            Some((file, true)) => Some(file),
            usual => Self::own(&data).or(usual.map(|found| found.0)),
        }
    }

    fn own(data: &[u8]) -> Option<Self> {
        let mut from = Reader(data);
        let head = from.take(4)?;
        if head[0] != FILE_ID_VERSION || head[1] as usize >= FILE_KINDS.len() || head[3] > FROM_STORY {
            return None;
        }
        let out = FileId {
            kind: head[1],
            dc: head[2] as i32,
            id: from.long()?,
            hash: from.long()?,
            size: from.long().filter(|n| *n >= 0)?,
            place: Place { account: from.long()?, chat: from.long()?, message: from.long()?, from: head[3] },
            ending: from.text()?,
            thumb: from.text()?,
            reference: from.short()?.to_vec(),
        };
        from.0.is_empty().then_some(out)
    }

    fn usual(data: &[u8]) -> Option<(Self, bool)> {
        let (major, rest) = data.split_last()?;
        let (minor, rest) = if *major < WITH_MINOR { (0, rest) } else { rest.split_last().map(|(n, rest)| (*n, rest))? };
        let mut from = Reader(rest);
        let (kind, dc) = (from.int()?, from.int().filter(|dc| (1..=255).contains(dc))?);
        let reference = if kind & HAS_REFERENCE == 0 { &[] } else { from.bytes()? };
        let (_, mut kind, ending) = *TELEGRAM_FILE_KINDS.iter().find(|t| t.0 == kind & !HAS_REFERENCE)?;
        let (id, mut hash) = (from.long()?, from.long()?);
        let (mut thumb, mut place) = (String::new(), Place::default());
        if ["thumbnail", "chat_photo", "photo"].contains(&kind) {
            if minor < WITHOUT_VOLUME {
                from.long()?;
            }
            let source = if *major < WITH_MINOR { 0 } else { from.int()? };
            match source {
                1 => {
                    let of = from.int()?;
                    thumb.push(from.int().and_then(|n| u8::try_from(n).ok()).filter(u8::is_ascii_alphanumeric)?.into());
                    if of == 2 || kind == "chat_photo" {
                        kind = "photo";
                    }
                }
                2 | 3 if kind == "chat_photo" => {
                    thumb = if source == 3 { BIG_PHOTO } else { SMALL_PHOTO }.into();
                    place.chat = from.long()?;
                    hash = from.long()?;
                }
                _ if kind == "photo" => thumb = ANY_SIZE.into(),
                _ => return None,
            }
            if minor < WITHOUT_VOLUME && (1..=3).contains(&source) {
                from.int()?;
            }
        }
        let (mut size, mut ending) = (0, ending.to_string());
        let placed = from.0.strip_prefix(PLACE_MARK);
        if let Some(rest) = placed {
            from.0 = rest;
            place.from = from.take(1)?[0];
            size = from.long().filter(|n| *n >= 0)?;
            (place.account, place.chat, place.message) = (from.long()?, from.long()?, from.long()?);
            ending = from.text()?;
            if place.from > FROM_STORY || !from.0.is_empty() {
                return None;
            }
        }
        Some((FileId { kind: number(kind)?, dc, id, hash, size, place, ending, thumb, reference: reference.to_vec() }, placed.is_some()))
    }

    pub fn unique(&self) -> String {
        let mut out = vec![if self.is_photo() { 1 } else if self.of_a_chat() { 3 } else { 2 }];
        out.extend_from_slice(&self.id.to_le_bytes());
        out.extend_from_slice(self.thumb.as_bytes());
        URL_SAFE_NO_PAD.encode(out)
    }

    pub fn kind(&self) -> &'static str {
        FILE_KINDS[self.kind as usize].0
    }

    pub fn is_photo(&self) -> bool {
        self.kind() == "photo"
    }

    pub fn of_a_chat(&self) -> bool {
        self.kind() == "chat_photo"
    }

    pub fn can_be(&self, kind: &str) -> bool {
        self.is_photo() == (kind == "photo") && self.kind() != "thumbnail" && !self.of_a_chat()
    }

    pub fn path(&self) -> String {
        let dot = if self.ending.is_empty() { "" } else { "." };
        format!("{}/{}{dot}{}", FILE_KINDS[self.kind as usize].1, self.text(), self.ending)
    }

    pub fn ending(&self) -> &str {
        &self.ending
    }

    pub fn input(&self, reference: &[u8]) -> Value {
        json!({ "_": if self.is_photo() { "inputPhoto" } else { "inputDocument" }, "id": self.id, "access_hash": self.hash, "file_reference": base64_of(reference) })
    }

    fn owner(&self) -> Value {
        let id = self.place.chat;
        match channel_id(id) {
            _ if id == self.place.account => json!({ "_": "inputPeerSelf" }),
            Some(channel) => json!({ "_": "inputPeerChannel", "channel_id": channel, "access_hash": self.hash }),
            None if id < 0 => json!({ "_": "inputPeerChat", "chat_id": -id }),
            None => json!({ "_": "inputPeerUser", "user_id": id, "access_hash": self.hash }),
        }
    }

    pub fn location(&self, reference: &[u8]) -> Value {
        if self.of_a_chat() {
            return json!({ "_": "inputPeerPhotoFileLocation", "big": self.thumb == BIG_PHOTO, "peer": self.owner(), "photo_id": self.id });
        }
        let mut out = self.input(reference);
        out["_"] = if self.is_photo() { "inputPhotoFileLocation" } else { "inputDocumentFileLocation" }.into();
        out["thumb_size"] = self.thumb.as_str().into();
        out
    }
}
