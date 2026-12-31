// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use std::time::Duration;

pub const CHANGES_AT_ONCE: usize = 2000;
pub const MOST_WAITING: usize = 200_000;
pub const GATHER: Duration = Duration::from_millis(5);
pub const TRY_AGAIN: Duration = Duration::from_secs(1);
pub const TIDY_AFTER: Duration = Duration::from_secs(if cfg!(feature = "fake") { 1 } else { 30 });
pub const TIDY_EVERY: Duration = Duration::from_secs(600);
pub const SLOW_WRITE: Duration = Duration::from_secs(1);
pub const READ_LIMIT: Duration = Duration::from_secs(10);
pub const STACK: usize = 512 << 10;
pub const CACHE_KB: i64 = 128;
pub const LOG_PAGES: i64 = 128;
pub const LOG_BYTES: i64 = 64 << 10;
pub const SHRINKS: i64 = 2;
pub const MORE_FILES: [&str; 3] = ["", "-wal", "-shm"];
pub const FACT_LOGIN: u8 = 0;
pub const FACT_STATE: u8 = 1;
pub const FACT_PEER: u8 = 2;
pub const FACT_CHANNEL: u8 = 3;
pub const FACT_KEY: u8 = 4;
pub const FACT_LIMITS: u8 = 5;
pub const FACT_ADDRESSES: u8 = 6;
pub const FACT_ROOM: u8 = 7;
pub const TABLES: &str = "
CREATE TABLE IF NOT EXISTS facts(place INTEGER PRIMARY KEY, data BLOB NOT NULL);
CREATE TABLE IF NOT EXISTS updates(id INTEGER PRIMARY KEY, date INTEGER NOT NULL, data BLOB NOT NULL);
";

pub const PACK_LEVEL: i32 = 3;
pub const PACKED: u8 = 1;
pub const PACK_HEAD: usize = 5;
