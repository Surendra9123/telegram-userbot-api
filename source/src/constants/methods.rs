// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const FILES_IN_A_REQUEST: usize = 100;

pub const UPDATES_IN_A_LIST: i64 = 100;
pub const SLOW_METHOD: f64 = 10.0;

pub const UPLOAD_LIMIT: f64 = 120.0;
pub const STICKERS_IN_A_NEW_SET: usize = 50;

pub const EMOJI_AT_ONCE: usize = 200;

pub const PAGE: i64 = 100;

pub const USERS_AT_ONCE: usize = 200;

pub const TRANSCRIPT_PAUSE: f64 = 1.0;
pub const TRANSCRIPT_TRIES: usize = 30;

pub const MESSAGES_AT_ONCE: usize = 100;

pub const ALBUM_SPAN: i64 = 10;

pub const MEMBERS_PAGE: i64 = 200;

pub const SEND_LIMIT: f64 = 30.0;

pub const AREAS_IN_A_STORY: usize = 50;
pub const DAY_SECONDS: i64 = 86400;

pub const DEEPEST_RICH: usize = 40;
pub const HEADING_LEVELS: usize = 6;
pub const MAP_SIZE: (i64, i64, i64) = (14, 600, 300);
pub const MEDIA_LIMIT: f64 = 60.0;

pub const FIRST_FOLDER: i64 = 2;
pub const LAST_FOLDER: i64 = 255;

pub const INLINE_RESULTS: usize = 50;
pub const INLINE_CACHE_TIME: i64 = 300;

pub const BUSINESS_LINKS_KEPT: (usize, f64) = (10_000, 7.0 * 86_400.0);

pub const VIDEO_NOTE_SIDE: i64 = 384;
pub const MEDIA_TRIES: usize = 3;
pub const MOST_IN_ALBUM: usize = 10;

pub const BIGGEST_WIDGET_DATA: u64 = 1 << 20;

pub const DEEPEST_OBJECT: usize = 100;
pub const MENDED_BYTES: usize = 64 << 20;
pub const MENDING_TRIES: usize = 2000;
pub const VIDEO_CHAT_GONE: [&str; 3] = ["GROUPCALL_INVALID", "GROUPCALL_FORBIDDEN", "GROUPCALL_ALREADY_DISCARDED"];
pub const UNREADABLE: &str = "unreadable";

pub const KEPT_ANSWERS: [&str; 10] = [
    "getchat",
    "getchatmember",
    "getchatadministrators",
    "getchatmembercount",
    "getforumtopics",
    "getforumtopicsbyid",
    "getstickerset",
    "getcustomemojistickers",
    "getforumtopiciconstickers",
    "getavailablereactions",
];
pub const SHARED_ANSWERS: [&str; 6] = ["getmessages", "getchathistory", "getchatmembers", "getchats", "getvideochatmembers", "getuserprofilephotos"];
pub const NOT_KEPT_STATUS: [&str; 2] = ["left", "kicked"];
pub const ONLY_READS: [&str; 9] = ["get", "search", "send", "answer", "forward", "copy", "check", "resolve", "download"];
pub const IN_PASSING: [&str; 17] = [
    "click",
    "deletemessage",
    "deletescheduled",
    "editephemeral",
    "editinline",
    "editmessage",
    "read",
    "received",
    "savebigfilepart",
    "savedraft",
    "savefilepart",
    "setbotcallbackanswer",
    "setinlinebotresults",
    "setmessagereaction",
    "settyping",
    "updatestatus",
    "view",
];
pub const UNSETTLED_KEPT: (usize, f64) = (1000, if cfg!(feature = "fake") { 1.0 } else { 30.0 });
pub const TOLD_KEPT: (usize, f64) = (1000, if cfg!(feature = "fake") { 2.0 } else { 10.0 });
pub const TOLD_ANSWER_LASTS: f64 = if cfg!(feature = "fake") { 0.4 } else { 2.0 };
pub const PLACES_CHANGED: [&str; 3] = ["chat_id", "user_id", "from_chat_id"];
pub const BIGGEST_KEPT_ANSWER: usize = 256 << 10;
