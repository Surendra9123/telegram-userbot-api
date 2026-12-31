// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod clock;
pub mod crypto;
pub mod keys;
pub mod network;
pub mod pool;
pub mod session;

use crate::constants::telegram::{TEST_SERVERS, TOO_MANY, UNKNOWN_KEY};
use std::cell::Cell;
use std::time::Duration;

thread_local! {
    pub static HEARD_AT: Cell<f64> = const { Cell::new(f64::NEG_INFINITY) };
}

pub type Answer = Result<Vec<u8>, Failure>;

#[derive(Clone, Debug)]
pub enum Failure {
    Down(String),
    KeyLost(String),
    TooMany(String),
    Barred(String, bool),
    Refused(i32, String),
    Unsure,
    Timeout,
}

impl Failure {
    pub fn down(why: impl Into<String>) -> Self {
        Failure::Down(why.into())
    }

    pub fn refused(text: &str) -> Self {
        Failure::Refused(400, text.to_string())
    }

    pub fn is(&self, name: &str) -> bool {
        matches!(self, Failure::Refused(_, text) if text == name)
    }

    pub fn wait(&self) -> u32 {
        let Failure::Refused(_, text) = self else { return 0 };
        ["FLOOD_WAIT_", "FLOOD_PREMIUM_WAIT_", "SLOWMODE_WAIT_", "2FA_CONFIRM_WAIT_"]
            .iter()
            .find_map(|name| text.strip_prefix(name)?.parse::<u32>().ok())
            .map_or(0, |n| n.max(1))
    }

    pub fn other_dc(&self) -> Option<i32> {
        let Failure::Refused(303, text) = self else { return None };
        text.split_once("_MIGRATE_").and_then(|(_, n)| n.parse().ok()).filter(|n| network::book::is_home(*n))
    }

    pub fn login_gone(&self) -> bool {
        match self {
            Failure::Refused(401, text) => text != "SESSION_PASSWORD_NEEDED",
            Failure::Refused(406, text) => text.starts_with("AUTH_KEY_"),
            _ => false,
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Down(t) | Failure::KeyLost(t) | Failure::TooMany(t) | Failure::Barred(t, _) => f.write_str(t),
            Failure::Refused(code, text) => write!(f, "{code} {text}"),
            Failure::Unsure => f.write_str("the connection was lost; it is unknown whether Telegram carried out the request"),
            Failure::Timeout => f.write_str("Telegram did not answer in time"),
        }
    }
}

pub fn no_entry(code: i32) -> Failure {
    let text = format!("Telegram refused the connection with code {code}");
    match code {
        UNKNOWN_KEY => Failure::KeyLost(text),
        TOO_MANY => Failure::TooMany(format!("{text} because too many come from this address")),
        _ => Failure::Down(text),
    }
}

pub fn beside(home: i32, dc: i32) -> i32 {
    home / TEST_SERVERS * TEST_SERVERS + dc % TEST_SERVERS
}

pub async fn within<T>(limit: f64, what: impl std::future::Future<Output = Result<T, Failure>>) -> Result<T, Failure> {
    tokio::time::timeout(Duration::from_secs_f64(limit.max(0.0)), what).await.unwrap_or(Err(Failure::Timeout))
}

pub async fn pause(seconds: f64) {
    tokio::time::sleep(Duration::from_secs_f64(seconds.max(0.0))).await;
}

pub fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

pub fn i32_at(data: &[u8], at: usize) -> Option<i32> {
    u32_at(data, at).map(|n| n as i32)
}

pub fn i64_at(data: &[u8], at: usize) -> Option<i64> {
    Some(i64::from_le_bytes(data.get(at..at + 8)?.try_into().ok()?))
}

pub fn bytes_at(data: &[u8], at: usize) -> Option<&[u8]> {
    let n = *data.get(at)? as usize;
    if n < 254 {
        return data.get(at + 1..at + 1 + n);
    }
    let n = (u32_at(data, at)? >> 8) as usize;
    data.get(at + 4..at + 4 + n)
}

pub fn put_bytes(out: &mut Vec<u8>, data: &[u8]) {
    let start = out.len();
    if data.len() < 254 {
        out.push(data.len() as u8);
    } else {
        out.extend_from_slice(&((data.len() as u32) << 8 | 254).to_le_bytes());
    }
    out.extend_from_slice(data);
    out.resize(out.len() + (start.wrapping_sub(out.len()) & 3), 0);
}
