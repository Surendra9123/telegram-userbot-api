// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::network::ROOM;

pub const DISCONNECT_AFTER: i32 = 35;
pub const RESEND_LIMIT: u32 = 3;
pub const BOX_BYTES: usize = 28_000;
pub const MOST_IN_BOX: usize = 1000;
pub const BOXES_KEPT: usize = 300;
pub const SEEN_KEPT: usize = 1000;
pub const CLOCK_SLACK: f64 = 5.0;
pub const SALTS_WANTED: u32 = 64;
pub const PACKET_START: usize = ROOM + 24;
pub const FIRST_MESSAGE_AT: usize = PACKET_START + 40;
pub const ACKS_TOGETHER: usize = 100;
pub const DEEPEST_CONTAINER: u8 = 4;
pub const REPEATED: u8 = 100;
pub const THANK_WITHIN: f64 = 0.02;
pub const BULK_LOOK_EVERY: f64 = 0.25;
pub const SHORTEST_REST: f64 = 0.001;
pub const CONNECT_LIMIT: f64 = 4.0;
pub const PROXY_LIMIT: f64 = 10.0;
pub const GRACE: f64 = 3.0;
pub const PING_BUSY: f64 = 1.0;
pub const PING_IDLE: f64 = 5.0;
pub const PONG_LATE: f64 = 5.0;
pub const UNSENT_LIMIT: usize = 16 << 10;
pub const BUSY_FOR: f64 = 60.0;
pub const READ_AGAIN_AFTER: f64 = 8.0;
pub const BULK_AGAIN_AFTER: f64 = 15.0;
pub const BULK_PATIENCE: f64 = 2.0;
pub const READ_SIZE: usize = 1 << 14;
pub const BULK_READ_SIZE: usize = 1 << 18;
pub const LOST_KEYS: u32 = 3;
pub const YOUNG_LOST_KEYS: u32 = 9;
pub const YOUNG_KEY: f64 = 60.0;
pub const FLOOD_RETRY: f64 = 3.0;
pub const FLOOD_RETRY_MAX: f64 = 10.0;
pub const FAILS_SHOWN: usize = 3;
pub const FAILS_AT_ONCE: usize = 3;
pub const REFUSED_WITHIN: f64 = 1.0;
pub const TRY_EVERY: f64 = 1.0;
pub const TRY_RARELY: f64 = 8.0;
pub const AWAY_SHARE: f64 = 0.1;
pub const FIRST_TRIES_SOONER: f64 = 4.0;
pub const UNEVEN_PAUSES: f64 = 0.25;

pub const ASK_NEXT_AFTER: f64 = 1.5;
pub const SILENT_AFTER: f64 = 1.5;
pub const POOL_LOOK_AGAIN: f64 = 0.05;
pub const HOPE_FOR: f64 = 1.0;

pub const SALTS_LEFT: usize = 4;
pub const SALTS_ASK_EVERY: f64 = 60.0;
pub const SALT_MARGIN: f64 = 60.0;
pub const CLOCK_WORTH_TELLING: i128 = 2_000_000_000;

pub const KEY_LIMIT: f64 = 10.0;
