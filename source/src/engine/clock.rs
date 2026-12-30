// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use crate::utils::{self, log};
use grammers_tl_types as tl;
use std::cell::Cell;

const SALTS_LEFT: usize = 4;
const SALTS_ASK_EVERY: f64 = 60.0;
const SALT_MARGIN: f64 = 60.0;
const WORTH_TELLING: i128 = 2_000_000_000;

thread_local! {
    static LEARNED: Cell<Option<i128>> = const { Cell::new(None) };
}

fn offset() -> i128 {
    LEARNED.get().unwrap_or_else(utils::wall_offset_ns)
}

fn number_at(ns: i128) -> i64 {
    let (secs, rest) = (ns.div_euclid(1_000_000_000), ns.rem_euclid(1_000_000_000));
    ((secs << 32 | (rest << 32) / 1_000_000_000) & !3) as i64
}

pub fn telegram_time() -> f64 {
    (utils::mono_ns() + offset()) as f64 / 1e9
}

pub fn first_id() -> i64 {
    number_at(utils::mono_ns() + offset())
}

pub struct Clock {
    pub salt: i64,
    salts: Vec<(f64, i64)>,
    salts_asked: f64,
    offset: i128,
}

impl Clock {
    pub fn new(salt: i64) -> Self {
        Clock { salt, salts: Vec::new(), salts_asked: f64::NEG_INFINITY, offset: offset() }
    }

    pub fn time(&self) -> f64 {
        (utils::mono_ns() + self.offset) as f64 / 1e9
    }

    pub fn use_salt(&mut self, salt: i64) {
        if self.salt != salt {
            self.salt = salt;
            self.salts.clear();
        }
    }

    pub fn learn_salts(&mut self, found: &tl::types::FutureSalts) {
        let ahead = self.time() - found.now as f64;
        let start = |s: &tl::types::FutureSalt| s.valid_since as f64 + ahead + SALT_MARGIN.min((s.valid_until - s.valid_since) as f64 / 4.0);
        self.salts = found.salts.0.iter().map(|s| (start(s), s.salt)).collect();
        self.salts.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.renew_salt();
    }

    pub fn renew_salt(&mut self) {
        let now = self.time();
        while let Some((_, salt)) = self.salts.pop_if(|s| s.0 <= now) {
            self.salt = salt;
        }
    }

    pub fn wants_salts(&mut self, now: f64) -> bool {
        let wants = self.salts.len() <= SALTS_LEFT && now - self.salts_asked > SALTS_ASK_EVERY;
        if wants {
            self.salts_asked = now;
        }
        wants
    }

    pub fn message_id(&self) -> i64 {
        number_at(utils::mono_ns() + self.offset)
    }

    pub fn follow(&mut self, msg_id: i64) {
        let before = std::mem::replace(&mut self.offset, ((msg_id as i128 * 1_000_000_000) >> 32) - utils::mono_ns());
        let level = if (self.offset - before).abs() > WORTH_TELLING { log::NOTICE } else { log::DEBUG };
        let off = (utils::wall_offset_ns() - self.offset) as f64 / 1e9;
        crate::log_at!(level, "[Telegram] this computer's clock is {:.1} s {} Telegram's, Telegram's time is used", off.abs(), if off > 0.0 { "ahead of" } else { "behind" });
        LEARNED.set(Some(self.offset));
    }
}
