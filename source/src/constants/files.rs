// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const IN_MEMORY: usize = 1 << 20;
pub const WRITTEN_AT_ONCE: usize = 1 << 20;
pub const SECOND: i128 = 1_000_000_000;
pub const FINE_CLOCK: i128 = SECOND / 20;
pub const ROUGH_CLOCK: i128 = 2 * SECOND;

pub const DOWNLOAD_PART: u64 = 1 << 20;
pub const PARTS_AT_ONCE: usize = 8;
pub const DOWNLOAD_TRIES: usize = 6;

pub const UPLOAD_PART: usize = 512 << 10;
pub const BIG_FILE: u64 = 10 << 20;
pub const MOST_UPLOAD_PARTS: u64 = 8000;
pub const UPLOADS_KEPT_FOR: f64 = 3600.0;
pub const UPLOADS_KEPT: usize = 1000;
pub const PROGRESS_EVERY: f64 = 0.1;
pub const SENT_BEFORE: &str = "upload://";

pub const FILE_LINKS: usize = 4;
pub const FILE_REQUESTS_AT_ONCE: usize = 16;
pub const FILE_LINKS_IDLE: f64 = if cfg!(feature = "fake") { 6.0 } else { 600.0 };
pub const FILE_LINKS_LOOK_EVERY: f64 = 2.0;
pub const ONE_TRY: f64 = 60.0;
pub const GIVE_UP_AFTER: f64 = 180.0;
pub const LONGEST_FILE_REST: u32 = 60;
pub const FILE_PAUSE: f64 = 0.5;
pub const FILE_PAUSE_MAX: f64 = 5.0;

pub const FILE_ID_VERSION: u8 = 1;
pub const LONGEST_ENDING: usize = 8;
pub const FROM_MESSAGE: u8 = 0;
pub const FROM_PROFILE: u8 = 1;
pub const FROM_SET: u8 = 2;
pub const FROM_EMOJI: u8 = 3;
pub const FROM_STORY: u8 = 4;
pub const BIG_PHOTO: &str = "c";
pub const SMALL_PHOTO: &str = "a";
pub const HAS_REFERENCE: i32 = 1 << 25;
pub const WITH_MINOR: u8 = 4;
pub const WITHOUT_VOLUME: u8 = 32;
pub const ANY_SIZE: &str = "x";
pub const PLACE_MARK: &[u8] = b"tu1";

pub const THUMB_SIDE: i64 = 320;
