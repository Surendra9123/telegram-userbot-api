// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use grammers_tl_types::{self as tl, Identifiable};

pub const CONTAINER: u32 = 0x73f1f8dc;
pub const RESULT: u32 = 0xf35c6d01;
pub const RPC_ERROR: u32 = tl::types::RpcError::CONSTRUCTOR_ID;
pub const GZIP: u32 = 0x3072cfa1;
pub const PONG: u32 = tl::types::Pong::CONSTRUCTOR_ID;
pub const ACKS: u32 = tl::types::MsgsAck::CONSTRUCTOR_ID;
pub const VECTOR: u32 = 0x1cb5c415;
pub const BAD_SALT: u32 = tl::types::BadServerSalt::CONSTRUCTOR_ID;
pub const BAD_MSG: u32 = tl::types::BadMsgNotification::CONSTRUCTOR_ID;
pub const NEW_SESSION: u32 = tl::types::NewSessionCreated::CONSTRUCTOR_ID;
pub const DETAILS: u32 = tl::types::MsgDetailedInfo::CONSTRUCTOR_ID;
pub const NEW_DETAILS: u32 = tl::types::MsgNewDetailedInfo::CONSTRUCTOR_ID;
pub const RESEND_PLEASE: u32 = tl::types::MsgResendReq::CONSTRUCTOR_ID;
pub const STATE_PLEASE: u32 = tl::types::MsgsStateReq::CONSTRUCTOR_ID;
pub const STATE: u32 = tl::types::MsgsStateInfo::CONSTRUCTOR_ID;
pub const SALTS: u32 = tl::types::FutureSalts::CONSTRUCTOR_ID;
pub const SALTS_PLEASE: u32 = tl::functions::GetFutureSalts::CONSTRUCTOR_ID;
pub const PING: u32 = tl::functions::PingDelayDisconnect::CONSTRUCTOR_ID;
pub const BIGGEST_PACKET: usize = 1 << 24;
pub const UNUSUAL_CODE: u32 = 10_000;
pub const UNKNOWN_KEY: i32 = -404;
pub const TOO_MANY: i32 = -429;

pub const INVOKE_WITH_LAYER: u32 = 0xda9b0d0d;
pub const INIT_CONNECTION: u32 = 0xc1cd5ea9;
pub const CLIENT_PROXY: u32 = 0x75588b3f;
pub const INIT_FLAGS_AT: usize = 12;

pub const TEST_SERVERS: i32 = 10_000;

pub const SERVER_KEY: &str = "6LszBcC1LGzyr992NzE0ieY+BSaOW622Aa9Bd4ZHLl+TuFQ4lo4g5nKaMBwK/BIb9xUfg0Q29/2mgIR6Zr9krM7HjuIcCzFvDtr+L0GQjae9H0pRB2OO62cECs5HKhT5DZ98K33vmWiLowc621dQuwKWSQKjWf50XYFw42h21P2KXUGyp2y/+aEyZ+uVgLLQbRA1dEjSDZ2iGRy12Mk5gpYc397aYp438fsJoHIgJ2lgMv5h7WY9t6N/byY9Nw9p21Og3AoXSL2q/2IJ1WRUhebgAdGVMlV1fkuOQoEzR7EdpqtQD9Cs5+bfo3Nhmcyvk5ftB0WkJ9z6bNZ7yxrP8w==";
pub const TEST_KEY: &str = "yMEdY1aR+sCR3ZSJrtztKTKqigvO/vBfqACJLZtS7QMgCGXJ6XIRyy7mx66W0/sOFa7/1mAZtEoIokDP3ShoqF4fVNb6XeqgQfaUHd8wJpDWHcR2OFwvplUUI1PLTktZ9uW2WE23b+ixNwJjJGwBDJPQEQFBE+vfmH0JP503wr5INS1poWg/j25sIWeYPHYeOrFp/eXaqhISP6G+q2IeTaWTXpwZj4LzXq5YOpk4bYEQ6mvRq7D1aHWfYmlEGepfaYR8Q0YqvvhYtMte3ITnuSJs171+GDqpdKcSwHnd6FudwGO4pcCOj4WcDuXc2CTHgH8gFTNhp/Y8/SpDOhvn9Q==";
pub const KEY_EXPONENT: [u8; 3] = [1, 0, 1];
pub const USUAL_PRIME: &str = "xxyuucaxyQSObFIvcPE/c5gNQCOOPiHBSTTQN1Y9kw9IGYoKp8FAWCKUk9IlMPTb+jNvbgrJJROVQ67UTM58NyD9UfaUWHBaxozU/mtrE6vcl0ZRKWkyhFTxj6+MWV9kJHf+lrsqlB1bzR1KyMxJiAcI+ps3jjxPOpBgvuZ8+aSkppWBEFGQfhYnU7VrD2tBDbp02KhLKhSzFE4O8ShHVP0X7ZUNWWW0ud1GWC2xF40WnGvEZbDW/5yjko/vW5rk5Bj8Feg+vqD4f6n/Xu1wBQ3tKEn0e/lZ2VaFDOkphR8NgRX2NbEF7i5OFdBLJFS/b0+t8DSxBAMRnNjjuS/MWw==";
pub const MARGIN_BIT: usize = 2048 - 64;

pub const PASSWORD_ROUNDS: u32 = 100_000;

pub const KEY_BYTES: usize = 256;

pub const FIRST_DC: i32 = 2;

pub const CHANNEL_BASE: i64 = 1_000_000_000_000;

pub const WITHOUT_UPDATES: u32 = 0xbf9459b7;

pub const UPLOAD_FILE: u32 = 0x096a18d5;
pub const FILE_DATA_AT: usize = 12;

pub const WITH_BUSINESS_CONNECTION: u32 = 0xdd28_9f8e;

pub const YES: u32 = 0x997275b5;
pub const NO: u32 = 0xbc799737;
pub const FLAG_FIELDS: usize = 4;

pub const PORTS: [u16; 3] = [443, 80, 5222];

pub const FOREVER: i64 = 0x7fff_ffff;

pub const VIEW_ONCE: i64 = 0x7fff_ffff;

pub const GENERAL_TOPIC: i64 = 1;

pub const PEER_TWINS: [[&str; 2]; 5] = [
    ["inputPeerSelf", "inputUserSelf"],
    ["inputPeerUser", "inputUser"],
    ["inputPeerChannel", "inputChannel"],
    ["inputPeerUserFromMessage", "inputUserFromMessage"],
    ["inputPeerChannelFromMessage", "inputChannelFromMessage"],
];
