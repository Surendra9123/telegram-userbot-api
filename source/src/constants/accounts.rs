// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const PEERS_SEEN: (usize, f64) = (10_000, 7.0 * 86_400.0);
pub const UNKNOWN_KEPT: (usize, f64) = (1000, if cfg!(feature = "fake") { 1.0 } else { 300.0 });
pub const PAUSES_KEPT: (usize, f64) = (1000, 86_400.0);
pub const DAY_MINUTES: u32 = 24 * 60;
pub const DENIED: &str = "denied_permissions";
pub const DATES_AT_ONCE: usize = 2000;

pub const CALL_LIMIT: f64 = 30.0;
pub const SLOW_ANSWER: f64 = 5.0;
pub const NAMES_AT_ONCE: usize = 10;
pub const DIALOGS_PAUSE: f64 = 60.0;
pub const DIALOG_PAGES: usize = 5;
pub const DIALOGS_AT_ONCE: i64 = 100;
pub const SETTLE_LOOK: f64 = 0.005;
pub const REFUSED_PAUSE: (f64, f64) = (2.0, 30.0);
pub const REMIND_EVERY: f64 = 600.0;
pub const DATES_EVERY: f64 = if cfg!(feature = "fake") { 1.0 } else { 3600.0 };
pub const DATES_AGAIN: f64 = 5.0;

pub const LOGIN_MOVES: usize = 3;
pub const LOGIN_LIFE: f64 = 600.0;
pub const SETTLE_LIMIT: f64 = 5.0;
pub const LONGEST_WAIT: f64 = 50.0;
pub const LOGIN_LETTERS_SHOWN: usize = 4;
