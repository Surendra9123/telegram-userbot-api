// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use std::time::Duration;

pub const SETTINGS_FILE: &str = ".env";
pub const ACCOUNTS_FOLDER: &str = "accounts";
pub const KEY_FILE: &str = "accounts.key";
pub const LOG_FILE: &str = "userbot_api.log";
pub const LAST_WORDS_FOR: f64 = 5.0;
pub const LOCK_WAIT: f64 = 5.0;
pub const WRONG_SETTINGS: i32 = 2;
pub const CLOCK_LOOK_EVERY: f64 = 2.0;
pub const DISK_EVERY: f64 = 10.0;
pub const STOOD_STILL: f64 = 1.0;
pub const DISK_TELL_EVERY: f64 = if cfg!(feature = "fake") { 5.0 } else { 3600.0 };
pub const MEMORY_EVERY: f64 = if cfg!(feature = "fake") { 3.0 } else { 600.0 };
pub const MEMORY_WORTH: u64 = 4 << 20;

pub const LINES_WAITING: usize = 100;
pub const PIPE_REQUESTS_AT_ONCE: u32 = 1000;
pub const ANSWERS_AT_ONCE: usize = 100;
pub const UPDATES_AT_ONCE: usize = 100;
pub const PIPE_WAIT: f64 = 50.0;
pub const FREE_TURNS: f64 = 8.0;
pub const TURNS_A_SECOND: f64 = 500.0;
pub const PIPE_LOOK_EVERY: f64 = 0.1;
pub const ALONE_FOR: f64 = if cfg!(feature = "fake") { 3.0 } else { 40.0 };
pub const LAST_ANSWERS: f64 = 2.0;
#[cfg(unix)]
pub const SOCKET: &str = "engine.sock";
#[cfg(unix)]
pub const SHARED_STAY: f64 = 60.0;

pub const SMALL_BODY: usize = 64 << 10;
pub const MOST_FORM_PARTS: usize = 200;
pub const READ_AT_ONCE: usize = 64 << 10;
pub const REST_LIMIT: f64 = 10.0;
pub const BUSY_TELL_EVERY: f64 = 60.0;
pub const HEAD_LIMIT: Duration = Duration::from_secs(500);
pub const LOGIN_LIMIT: Duration = Duration::from_secs(30);
pub const NO_ROOM: &[u8] = b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nRetry-After: 5\r\nConnection: close\r\n\r\n";

pub const ACCOUNTS_IN_A_LIST: i64 = 1000;

pub const FROM_FILE: &str = "file:";

pub const MOST_LOG_FILES: u32 = 100;
pub const LONGEST_LOG_LINE: usize = 1500;
pub const LONGEST_FILE_NAME: usize = 60;
pub const SHORTEST_SECRET: usize = 20;
