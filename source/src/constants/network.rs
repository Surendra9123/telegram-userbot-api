// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const ADDRESSES_AT_ONCE: usize = 3;
pub const NEXT_ADDRESS_AFTER: f64 = 0.5;
pub const NEXT_THROUGH_PROXY: f64 = 1.5;
pub const FORGIVE_AFTER: f64 = 600.0;
pub const UNFIT_FOR: f64 = 3600.0;

pub const ROOM: usize = 8;
pub const TLS_RECORD: usize = 2878;
pub const TLS_APPLICATION: [u8; 3] = [0x17, 3, 3];
pub const TLS_CHANGE_CIPHER: [u8; 6] = [0x14, 3, 3, 0, 1, 1];
pub const PLAIN_STARTS: [&[u8; 4]; 7] = [b"HEAD", b"POST", b"GET ", b"OPTI", &[0xdd; 4], &[0xee; 4], &[0x16, 3, 1, 2]];

pub const TLS_RANDOM_AT: usize = 11;
pub const TLS_FIELD: u32 = 3329;
pub const TLS_ANSWER: [&[u8]; 2] = [&[0x16, 3, 3], &[0x14, 3, 3, 0, 1, 1, 0x17, 3, 3]];
pub const TLS_CIPHERS: [u16; 15] = [0x1301, 0x1302, 0x1303, 0xc02b, 0xc02f, 0xc02c, 0xc030, 0xcca9, 0xcca8, 0xc013, 0xc014, 0x9c, 0x9d, 0x2f, 0x35];
pub const TLS_SIGNATURES: [u16; 11] = [0x0904, 0x0905, 0x0906, 0x0403, 0x0804, 0x0401, 0x0503, 0x0805, 0x0501, 0x0806, 0x0601];
pub const TLS_HYBRID: u16 = 0x11ec;
pub const TLS_CURVE: u16 = 0x1d;

pub const LONGEST_TALK: usize = 65_536;
pub const TALK_HEAD: usize = 20;
pub const PROBE_LIMIT: f64 = 5.0;

pub const CHANGE_AFTER: f64 = 40.0;
pub const CHANGE_EARLY: f64 = 10.0;
pub const WAY_REST: f64 = 1.0;
pub const WAY_LOOK_AGAIN: f64 = 0.02;
pub const WAY_JUDGED_EVERY: f64 = 0.25;
pub const BARRED_FOR_SURE: u32 = 2;
pub const LONGEST_DOUBLING: u32 = 5;
pub const WAYS_KEPT: usize = 500;

pub const ADDRESSES_ASK_AGAIN: f64 = 60.0;
pub const ADDRESSES_SOONEST: f64 = 60.0;
pub const ADDRESSES_LATEST: f64 = 86_400.0;

pub const LONGEST_PROXY_ANSWER: usize = 8192;
pub const NAME_KEPT_FOR: f64 = 300.0;
pub const NAMES_KEPT: (usize, f64) = (200, 86_400.0);
pub const SOCKS4_GRANTED: u8 = 90;
pub const SOCKS5_REASONS: [&str; 9] = [
    "",
    "it failed",
    "its rules do not allow the connection",
    "Telegram's network cannot be reached",
    "Telegram's server cannot be reached",
    "Telegram's server refused the connection",
    "it took too long",
    "it cannot connect to other servers",
    "it cannot reach this kind of address",
];

pub const DIRECT: &str = "direct";
pub const HIDDEN_PROXY: &str = "the proxy of this server";
pub const NO_CONNECTION: &str = "no connection to Telegram";
pub const CLOSED: &str = "closed by Telegram";
pub const CLOSED_UNANSWERED: &str = "the connection was closed without an answer";
pub const SECRET_IN_DOUBT: &str = "its secret may be wrong";
pub const SECRET_PLAIN: usize = 16;
pub const SECRET_PADDED: u8 = 0xdd;
pub const SECRET_DISGUISED: u8 = 0xee;
pub const SECRET_WITH_PATH: u8 = 0x70;
pub const LONGEST_DOMAIN: usize = 182;
pub const LONGEST_PROXY_LOGIN: usize = 255;
pub const LONGEST_PATH: usize = 128;
pub const HTTPS_PORT: u16 = 443;
pub const SOCKS_PORT: u16 = 1080;
pub const TELEGRAM_SITES: [&str; 6] = ["t.me", "t.org", "t.dog", "telegram.me", "telegram.org", "telegram.dog"];

pub const USUAL_PROXY: &str = "default";
pub const MOST_PROXIES: usize = 20;
pub const PROXY_CHECK_LIMIT: f64 = 10.0;
pub const WRONG_HOME: &str = "code -444";

pub const WEB_CONNECT_LIMIT: f64 = 5.0;
pub const WEB_ANSWER_LIMIT: f64 = 30.0;
pub const WEB_MOVES: usize = 6;
pub const TRUST_FOR: f64 = 86400.0;
pub const WEB_NAME: &str = "Mozilla/5.0 (compatible; UserbotAPI)";
pub const INNER_NAMES: [&str; 9] = ["local", "localhost", "internal", "intranet", "lan", "home", "corp", "arpa", "test"];
