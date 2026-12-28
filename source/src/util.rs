// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use ring::hmac;
fn clock(which: libc::clockid_t) -> i128 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(which, &mut t) };
    t.tv_sec as i128 * 1_000_000_000 + t.tv_nsec as i128
}

pub fn now() -> f64 {
    clock(libc::CLOCK_MONOTONIC) as f64 / 1e9
}

pub fn wall() -> f64 {
    clock(libc::CLOCK_REALTIME) as f64 / 1e9
}

pub fn mono_ns() -> i128 {
    clock(libc::CLOCK_MONOTONIC)
}

pub fn wall_offset_ns() -> i128 {
    clock(libc::CLOCK_REALTIME) - clock(libc::CLOCK_MONOTONIC)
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
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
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
    let secs = at as libc::time_t;
    let mut t: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&secs, &mut t) };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday, t.tm_hour, t.tm_min, t.tm_sec)
}

pub fn tune(fd: i32) {
    const THIN_LINEAR_TIMEOUTS: i32 = 16;
    const RTO_MIN_US: i32 = 45;
    for (option, value) in [(libc::TCP_NODELAY, 1i32), (THIN_LINEAR_TIMEOUTS, 1), (RTO_MIN_US, 50_000)] {
        set_option(fd, option, value);
    }
}

pub fn set_option(fd: i32, option: i32, value: i32) {
    unsafe { libc::setsockopt(fd, libc::IPPROTO_TCP, option, &value as *const i32 as *const libc::c_void, 4) };
}

pub fn same_secret(given: &str, wanted: &str) -> bool {
    let blind = hmac::Key::new(hmac::HMAC_SHA256, &random::<32>());
    hmac::verify(&blind, given.as_bytes(), hmac::sign(&blind, wanted.as_bytes()).as_ref()).is_ok()
}

pub fn memory() -> u64 {
    let pages = std::fs::read_to_string("/proc/self/statm").ok().and_then(|t| t.split(' ').nth(1)?.parse::<u64>().ok());
    pages.unwrap_or(0) * unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(0) as u64
}

pub fn free_disk() -> u64 {
    let mut about: libc::statvfs = unsafe { std::mem::zeroed() };
    let done = unsafe { libc::statvfs(c".".as_ptr(), &mut about) };
    if done == 0 { about.f_bavail as u64 * about.f_frsize as u64 } else { u64::MAX }
}

pub fn still_sending(fd: i32) -> Option<f64> {
    let mut info: libc::tcp_info = unsafe { std::mem::zeroed() };
    let mut size = std::mem::size_of::<libc::tcp_info>() as libc::socklen_t;
    let done = unsafe { libc::getsockopt(fd, libc::IPPROTO_TCP, libc::TCP_INFO, &mut info as *mut _ as *mut libc::c_void, &mut size) };
    (done == 0 && info.tcpi_unacked > 0).then(|| info.tcpi_last_ack_recv as f64 / 1000.0)
}
