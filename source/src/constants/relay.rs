// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const SESSION: &str = "/api/v1/session";
pub const PURPOSE: &str = "tdesktop-web-proxy-bridge-v";
pub const ANSWER_LIMIT: f64 = 10.0;
pub const POLL: f64 = 25.0;
pub const WELCOME_LIMIT: f64 = 30.0;
pub const CREDIT_LIMIT: f64 = 30.0;
pub const LAST_CALL: f64 = 3.0;
pub const TRIES: usize = 2;
pub const CONTROL: u32 = 0;
pub const STREAM: u32 = 1;
pub const HEAD: usize = 8;
pub const BIGGEST_FRAME: usize = 1 << 20;
pub const PIECE: usize = 1 << 16;
pub const PIECES: usize = 4;
pub const CREDIT: usize = 4 << 20;
pub const GRANT: usize = 256 << 10;
pub const NOTHING: u16 = 204;
pub const OPEN: u8 = 0x01;
pub const DATA: u8 = 0x02;
pub const CLOSE: u8 = 0x03;
pub const WINDOW: u8 = 0x04;
pub const PING: u8 = 0x05;
pub const PONG: u8 = 0x06;
pub const HELLO: u8 = 0x10;
pub const WELCOME: u8 = 0x11;
pub const BYE: u8 = 0x1f;
pub const REFUSING: [u16; 4] = [400, 401, 403, 404];
