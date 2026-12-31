// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod kept;
pub mod log;
pub mod system;
pub mod web;

use crate::constants::formats::LETTERS;
use ring::hmac;

const SECOND: f64 = 1e9;

pub fn now() -> f64 {
    system::running_ns() as f64 / SECOND
}

pub fn wall() -> f64 {
    wall_ns() as f64 / SECOND
}

pub fn mono_ns() -> i128 {
    system::running_ns()
}

fn wall_ns() -> i128 {
    std::time::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos() as i128)
}

pub fn wall_offset_ns() -> i128 {
    wall_ns() - system::running_ns()
}

pub fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).expect("the system has no random numbers");
    out
}

pub fn random_id() -> i64 {
    i64::from_le_bytes(random())
}

pub fn secret_name(length: usize) -> String {

    let mut out = String::with_capacity(length);
    while out.len() < length {
        out.extend(random::<32>().iter().take(length - out.len()).map(|b| LETTERS[(b & 63) as usize] as char));
    }
    out
}

pub fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

pub fn stamp(at: f64) -> String {
    let t = system::local_time(at as i64);
    let ms = (at.fract() * 1000.0) as u32;
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{ms:03}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
}

pub fn sentence(mut text: String) -> String {
    if !text.ends_with(['.', '!', '?', ':', '…']) {
        text.push('.');
    }
    text
}

pub fn unended(text: &str) -> &str {
    text.strip_suffix('.').unwrap_or(text)
}

pub fn duration(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {} s", s / 60, s % 60),
        3600..86_400 => format!("{} h {} min", s / 3600, s / 60 % 60),
        _ => format!("{} days {} h", s / 86_400, s / 3600 % 24),
    }
}

pub fn speed(bytes: u64, began: f64) -> String {
    let took = (now() - began).max(0.001);
    format!("{bytes} bytes in {took:.2} s ({:.1} MB/s)", bytes as f64 / 1e6 / took)
}

pub fn same_secret(given: &str, wanted: &str) -> bool {
    let blind = hmac::Key::new(hmac::HMAC_SHA256, &random::<32>());
    hmac::verify(&blind, given.as_bytes(), hmac::sign(&blind, wanted.as_bytes()).as_ref()).is_ok()
}
