// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::constants::server::{LONGEST_FILE_NAME, LONGEST_LOG_LINE, MOST_LOG_FILES, SHORTEST_SECRET};
use crate::utils;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{channel, sync_channel, Sender, SyncSender};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const DEBUG: u8 = 10;
pub const INFO: u8 = 20;
pub const NOTICE: u8 = 25;
pub const WARNING: u8 = 30;
pub const ERROR: u8 = 40;

static LEVEL: AtomicU8 = AtomicU8::new(NOTICE);
static MAX_BYTES: AtomicU64 = AtomicU64::new(10 << 20);
static KEPT: AtomicU32 = AtomicU32::new(5);
static SCREEN: AtomicBool = AtomicBool::new(true);

pub fn set(level: u8, bytes: u64, kept: u32, screen: bool) {
    LEVEL.store(level, Ordering::Relaxed);
    MAX_BYTES.store(bytes, Ordering::Relaxed);
    KEPT.store(kept, Ordering::Relaxed);
    SCREEN.store(screen, Ordering::Relaxed);
}

pub fn on(level: u8) -> bool {
    level >= LEVEL.load(Ordering::Relaxed)
}

pub fn short(text: &str) -> String {
    text.chars().take(LONGEST_FILE_NAME).collect()
}

fn without_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(':') {
        let (before, after) = (&rest[..at + 1], &rest[at + 1..]);
        let size = after.bytes().take_while(|b| b.is_ascii_alphanumeric() || b"-_".contains(b)).count();
        out.push_str(before);
        rest = after;
        if size >= SHORTEST_SECRET && before[..at].ends_with(|c: char| c.is_ascii_digit()) {
            out.push_str("...");
            rest = &after[size..];
        }
    }
    out + rest
}

fn tidy(text: &str) -> String {
    let line: String = text.chars().take(LONGEST_LOG_LINE).map(|c| if c.is_control() { ' ' } else { c }).collect();
    utils::sentence(without_tokens(&line))
}

pub fn catch_panics() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |about| {
        let text = about.to_string();
        crate::error!("[Program] There was an error inside the program. Please report it: {}", text.split(" of `").next().unwrap_or(&text));
        usual(about);
    }));
}

enum Line {
    Text(f64, u8, String),
    Stop(Sender<()>),
}

struct Log {
    file: Mutex<Sender<Line>>,
    console: Mutex<SyncSender<Option<String>>>,
    printer: Mutex<Option<std::thread::JoinHandle<()>>>,
}

static LOG: OnceLock<Log> = OnceLock::new();

struct Rotating {
    path: String,
    file: Option<File>,
    size: u64,
}

impl Rotating {
    fn open(path: &str) -> Self {
        let mut r = Rotating { path: path.to_string(), file: None, size: 0 };
        r.reopen();
        if r.size > 0 {
            r.roll();
        }
        r
    }

    fn reopen(&mut self) {
        self.file = OpenOptions::new().append(true).create(true).open(&self.path).ok();
        self.size = self.file.as_ref().and_then(|f| f.metadata().ok()).map_or(0, |m| m.len());
    }

    fn roll(&mut self) {
        self.file = None;
        let kept = KEPT.load(Ordering::Relaxed);
        for i in kept.max(1)..=MOST_LOG_FILES {
            let _ = std::fs::remove_file(format!("{}.{i}", self.path));
        }
        for i in (1..kept).rev() {
            let _ = std::fs::rename(format!("{}.{i}", self.path), format!("{}.{}", self.path, i + 1));
        }
        let _ = if kept > 0 { std::fs::rename(&self.path, format!("{}.1", self.path)) } else { std::fs::remove_file(&self.path) };
        self.reopen();
    }

    fn write(&mut self, text: &str) {
        if self.size > 0 && self.size + text.len() as u64 > MAX_BYTES.load(Ordering::Relaxed) {
            self.roll();
        }
        if self.file.is_none() {
            self.reopen();
        }
        if let Some(f) = self.file.as_mut() {
            if f.write_all(text.as_bytes()).is_ok() {
                self.size += text.len() as u64;
            }
        }
    }
}

fn name(level: u8) -> &'static str {
    match level {
        DEBUG => "DEBUG",
        INFO => "INFO",
        NOTICE => "NOTICE",
        WARNING => "WARNING",
        _ => "ERROR",
    }
}

pub fn start(path: &str) {
    let (tx, rx) = channel::<Line>();
    let (ctx, crx) = sync_channel::<Option<String>>(1000);
    let printer = std::thread::Builder::new().name("Console".into()).spawn(move || {
        while let Ok(Some(text)) = crx.recv() {
            let mut out = std::io::stdout();
            let _ = out.write_all(text.as_bytes());
            let _ = out.flush();
        }
    });
    let shown = ctx.clone();
    let mut file = Rotating::open(path);
    let _ = std::thread::Builder::new().name("Log".into()).spawn(move || {
        while let Ok(line) = rx.recv() {
            match line {
                Line::Text(at, level, text) => {
                    let whole = format!("[{}] {} : {}\n", utils::stamp(at), name(level), tidy(&text));
                    file.write(&whole);
                    if SCREEN.load(Ordering::Relaxed) {
                        let _ = shown.try_send(Some(whole));
                    }
                }
                Line::Stop(done) => {
                    let _ = done.send(());
                    return;
                }
            }
        }
    });
    let _ = LOG.set(Log { file: Mutex::new(tx), console: Mutex::new(ctx), printer: Mutex::new(printer.ok()) });
}

pub fn write(level: u8, text: String) {
    let Some(log) = LOG.get().filter(|_| on(level)) else { return };
    if let Ok(tx) = log.file.lock() {
        let _ = tx.send(Line::Text(utils::wall(), level, text));
    }
}

pub fn finish() {
    let Some(log) = LOG.get() else { return };
    let (tx, rx) = channel();
    if let Ok(file) = log.file.lock() {
        let _ = file.send(Line::Stop(tx));
    }
    let _ = rx.recv_timeout(Duration::from_secs(2));
    if let Ok(console) = log.console.lock() {
        let _ = console.try_send(None);
    }
    let end = std::time::Instant::now() + Duration::from_secs(2);
    if let Some(printer) = log.printer.lock().ok().and_then(|mut p| p.take()) {
        while !printer.is_finished() && std::time::Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[macro_export]
macro_rules! log_at { ($level:expr, $($a:tt)*) => { if $crate::utils::log::on($level) { $crate::utils::log::write($level, format!($($a)*)) } } }
#[macro_export]
macro_rules! debug { ($($a:tt)*) => { if $crate::utils::log::on($crate::utils::log::DEBUG) { $crate::utils::log::write($crate::utils::log::DEBUG, format!($($a)*)) } } }
#[macro_export]
macro_rules! info { ($($a:tt)*) => { if $crate::utils::log::on($crate::utils::log::INFO) { $crate::utils::log::write($crate::utils::log::INFO, format!($($a)*)) } } }
#[macro_export]
macro_rules! notice { ($($a:tt)*) => { if $crate::utils::log::on($crate::utils::log::NOTICE) { $crate::utils::log::write($crate::utils::log::NOTICE, format!($($a)*)) } } }
#[macro_export]
macro_rules! warning { ($($a:tt)*) => { if $crate::utils::log::on($crate::utils::log::WARNING) { $crate::utils::log::write($crate::utils::log::WARNING, format!($($a)*)) } } }
#[macro_export]
macro_rules! error { ($($a:tt)*) => { if $crate::utils::log::on($crate::utils::log::ERROR) { $crate::utils::log::write($crate::utils::log::ERROR, format!($($a)*)) } } }
