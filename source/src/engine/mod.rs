// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod big;
pub mod crypt;
pub mod keys;
pub mod pool;
pub mod session;
pub mod way;

use std::time::Duration;
use tokio::net::TcpStream;

pub type Address = (String, u16);
pub type Answer = Result<Vec<u8>, Failure>;

#[derive(Clone, Debug)]
pub enum Failure {
    Down(String),
    KeyLost(String),
    TooMany(String),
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
        text.split_once("_MIGRATE_").and_then(|(_, n)| n.parse().ok()).filter(|n| home_address(*n).is_some())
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
            Failure::Down(t) | Failure::KeyLost(t) | Failure::TooMany(t) => f.write_str(t),
            Failure::Refused(code, text) => write!(f, "{code} {text}"),
            Failure::Unsure => f.write_str("the connection was lost, it is unknown whether Telegram carried out the request"),
            Failure::Timeout => f.write_str("Telegram did not answer in time"),
        }
    }
}

pub fn home_address(dc: i32) -> Option<Address> {
    let ip = match dc {
        1 => "149.154.175.53",
        2 => "149.154.167.51",
        3 => "149.154.175.100",
        4 => "149.154.167.91",
        5 => "91.108.56.130",
        _ => return None,
    };
    Some((ip.to_string(), 443))
}

pub fn addresses(dc: i32) -> Vec<Address> {
    let six = match dc {
        1 => "2001:b28:f23d:f001::a",
        2 => "2001:67c:4e8:f002::a",
        3 => "2001:b28:f23d:f003::a",
        4 => "2001:67c:4e8:f004::a",
        5 => "2001:b28:f23f:f005::a",
        _ => return Vec::new(),
    };
    let four = home_address(dc).map_or(String::new(), |a| a.0);
    [(four.as_str(), 443), (four.as_str(), 443), (six, 443), (four.as_str(), 80), (four.as_str(), 443), (four.as_str(), 5222), (six, 80)]
        .map(|(ip, port)| (ip.to_string(), port))
        .to_vec()
}

pub async fn open_stream(address: &Address) -> Result<TcpStream, Failure> {
    let ip: std::net::IpAddr = address.0.parse().map_err(|_| Failure::down(format!("wrong address {}", address.0)))?;
    TcpStream::connect((ip, address.1)).await.map_err(|e| Failure::down(e.to_string()))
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
