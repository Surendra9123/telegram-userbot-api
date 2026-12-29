// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::engine::crypto::ctr::Ctr;
use crate::engine::crypto::sha256;
use crate::engine::{u32_at, Failure};
use crate::utils;
use std::borrow::Cow;

pub const ROOM: usize = 8;
const BIGGEST_PACKET: usize = 1 << 24;
const RECORD: usize = 2878;
const APPLICATION: [u8; 3] = [0x17, 3, 3];
const CHANGE_CIPHER: [u8; 6] = [0x14, 3, 3, 0, 1, 1];
const PLAIN_STARTS: [&[u8; 4]; 7] = [b"HEAD", b"POST", b"GET ", b"OPTI", &[0xdd; 4], &[0xee; 4], &[0x16, 3, 1, 2]];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Frame {
    Abridged,
    Intermediate,
    Padded,
    Full,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shape {
    pub frame: Frame,
    pub hidden: bool,
}

const SHAPES: [(&str, Shape); 7] = [
    ("abridged", Shape { frame: Frame::Abridged, hidden: false }),
    ("intermediate", Shape { frame: Frame::Intermediate, hidden: false }),
    ("padded", Shape { frame: Frame::Padded, hidden: false }),
    ("full", Shape { frame: Frame::Full, hidden: false }),
    ("obfuscated_abridged", Shape { frame: Frame::Abridged, hidden: true }),
    ("obfuscated_intermediate", Shape { frame: Frame::Intermediate, hidden: true }),
    ("obfuscated_padded", Shape { frame: Frame::Padded, hidden: true }),
];

impl Shape {
    pub fn named(name: &str) -> Result<Self, String> {
        let found = SHAPES.iter().find(|s| s.0.eq_ignore_ascii_case(name.trim())).map(|s| s.1);
        found.ok_or_else(|| format!("transport must be one of: {}", SHAPES.map(|s| s.0).join(", ")))
    }

    pub fn name(&self) -> &'static str {
        SHAPES.iter().find(|s| s.1 == *self).map_or("", |s| s.0)
    }
}

#[derive(Clone, PartialEq)]
pub struct Secret {
    pub key: [u8; 16],
    pub padded: bool,
}

impl Secret {
    pub fn read(data: &[u8]) -> Option<Self> {
        match data {
            [0xdd, key @ ..] if key.len() == 16 => Some(Secret { key: key.try_into().ok()?, padded: true }),
            key => Some(Secret { key: key.try_into().ok()?, padded: false }),
        }
    }
}

pub struct Wrap {
    frame: Frame,
    cipher: Option<Ctr>,
    records: bool,
    count: u32,
}

pub struct Unwrap {
    pub frame: Frame,
    cipher: Option<Ctr>,
    records: Option<Vec<u8>>,
}

fn damaged() -> Failure {
    Failure::down("damaged packet")
}

fn in_records(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + data.len() / RECORD * 5 + 5);
    for part in data.chunks(RECORD) {
        out.extend_from_slice(&APPLICATION);
        out.extend_from_slice(&(part.len() as u16).to_be_bytes());
        out.extend_from_slice(part);
    }
    out
}

fn tag(frame: Frame) -> &'static [u8] {
    match frame {
        Frame::Abridged => &[0xef],
        Frame::Intermediate => &[0xee; 4],
        Frame::Padded => &[0xdd; 4],
        Frame::Full => &[],
    }
}

fn hidden_start(frame: Frame, secret: Option<&Secret>, dc: i32) -> ([u8; 64], Ctr, Ctr) {
    let mut start = utils::random::<64>();
    while start[0] == 0xef || PLAIN_STARTS.iter().any(|p| start[..4] == p[..]) || start[4..8] == [0; 4] {
        start = utils::random();
    }
    start[56..60].fill(tag(frame)[0]);
    start[60..62].copy_from_slice(&(dc as i16).to_le_bytes());
    let cipher = |from: &[u8]| {
        let mut key: [u8; 32] = std::array::from_fn(|i| from[i]);
        if let Some(secret) = secret {
            key = sha256(&[&key[..], &secret.key].concat());
        }
        Ctr::new(&key, &std::array::from_fn(|i| from[32 + i]))
    };
    let back: Vec<u8> = start[8..56].iter().rev().copied().collect();
    let (mut out, input) = (cipher(&start[8..56]), cipher(&back));
    let mut whole = start;
    out.apply(&mut whole);
    start[56..].copy_from_slice(&whole[56..]);
    (start, out, input)
}

pub fn begin(shape: Shape, secret: Option<&Secret>, records: bool, dc: i32) -> (Vec<u8>, Wrap, Unwrap) {
    let frame = match secret {
        Some(secret) if secret.padded => Frame::Padded,
        Some(_) if shape.frame == Frame::Full => Frame::Abridged,
        _ => shape.frame,
    };
    let (mut start, mut out, mut input) = (tag(frame).to_vec(), None, None);
    if secret.is_some() || shape.hidden {
        let (hidden, to, from) = hidden_start(frame, secret, dc);
        (start, out, input) = (hidden.to_vec(), Some(to), Some(from));
    }
    if records {
        start = [&CHANGE_CIPHER[..], &in_records(&start)].concat();
    }
    (start, Wrap { frame, cipher: out, records, count: 0 }, Unwrap { frame, cipher: input, records: records.then(Vec::new) })
}

impl Wrap {
    pub fn usual() -> Self {
        Wrap { frame: Frame::Abridged, cipher: None, records: false, count: 0 }
    }

    pub fn wrap<'a>(&mut self, packet: &'a mut Vec<u8>, at: usize) -> Cow<'a, [u8]> {
        let size = packet.len() - at;
        let from = match self.frame {
            Frame::Abridged if size < 127 * 4 => {
                packet[at - 1] = (size / 4) as u8;
                at - 1
            }
            Frame::Abridged => {
                packet[at - 4..at].copy_from_slice(&((size as u32 / 4) << 8 | 127).to_le_bytes());
                at - 4
            }
            Frame::Intermediate | Frame::Padded => {
                if self.frame == Frame::Padded {
                    let more = utils::random::<16>();
                    packet.extend_from_slice(&more[1..1 + (more[0] & 15) as usize]);
                }
                let size = (packet.len() - at) as u32;
                packet[at - 4..at].copy_from_slice(&size.to_le_bytes());
                at - 4
            }
            Frame::Full => {
                packet[at - 8..at - 4].copy_from_slice(&(size as u32 + 12).to_le_bytes());
                packet[at - 4..at].copy_from_slice(&self.count.to_le_bytes());
                self.count += 1;
                let sum = sum_of(&packet[at - 8..]);
                packet.extend_from_slice(&sum.to_le_bytes());
                at - 8
            }
        };
        if let Some(cipher) = &mut self.cipher {
            cipher.apply(&mut packet[from..]);
        }
        if self.records { in_records(&packet[from..]).into() } else { (&packet[from..]).into() }
    }
}

fn sum_of(data: &[u8]) -> u32 {
    let mut sum = flate2::Crc::new();
    sum.update(data);
    sum.sum()
}

impl Unwrap {
    pub fn usual() -> Self {
        Unwrap { frame: Frame::Abridged, cipher: None, records: None }
    }

    pub fn take(&mut self, data: &mut [u8], into: &mut Vec<u8>) -> Result<(), Failure> {
        let Some(raw) = &mut self.records else {
            if let Some(cipher) = &mut self.cipher {
                cipher.apply(data);
            }
            into.extend_from_slice(data);
            return Ok(());
        };
        raw.extend_from_slice(data);
        let mut from = 0;
        while let Some(head) = raw.get(from..from + 5) {
            if head[..3] != APPLICATION {
                return Err(Failure::down("the proxy sent something else than application data"));
            }
            let end = from + 5 + u16::from_be_bytes([head[3], head[4]]) as usize;
            let Some(part) = raw.get_mut(from + 5..end) else { break };
            if let Some(cipher) = &mut self.cipher {
                cipher.apply(part);
            }
            into.extend_from_slice(part);
            from = end;
        }
        raw.drain(..from);
        Ok(())
    }
}

pub fn next(frame: Frame, data: &[u8]) -> Result<Option<(usize, usize, usize)>, Failure> {
    let Some(first) = data.first() else { return Ok(None) };
    let word = u32_at(data, 0).map(|n| n as usize);
    let (start, end, whole) = match (frame, *first, word) {
        (Frame::Abridged, 0..127, _) => (1, 1 + *first as usize * 4, 1 + *first as usize * 4),
        (_, _, None) => return Ok(None),
        (Frame::Abridged, _, Some(word)) => (4, 4 + (word >> 8) * 4, 4 + (word >> 8) * 4),
        (Frame::Intermediate | Frame::Padded, _, Some(size)) => (4, 4 + size, 4 + size),
        (Frame::Full, _, Some(size)) if size < 12 => return Err(damaged()),
        (Frame::Full, _, Some(size)) => (8, size - 4, size),
    };
    if whole > BIGGEST_PACKET {
        return Err(damaged());
    }
    if data.len() < whole {
        return Ok(None);
    }
    if frame == Frame::Full && Some(sum_of(&data[..end])) != u32_at(data, end) {
        return Err(damaged());
    }
    Ok(Some((start, end, whole)))
}
