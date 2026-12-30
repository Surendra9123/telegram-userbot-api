// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const HOW_TO_LOG_IN: &str = "give phone_number, bot_token, qr=true or session to begin, then code or password to go on.";

pub const UNSAFE_PASSWORD_QUESTION: &str = "Telegram's password question has unsafe numbers.";

pub const UNKNOWN_SESSION: &str = "session not found";

pub const EMAIL_NOT_CONFIRMED: &str = "EMAIL_UNCONFIRMED";

pub const ONLY_CHANNELS: &str = "method is available only in supergroup and channel chats";
pub const ONLY_SUPERGROUPS: &str = "method is available only in supergroups";

pub const NO_SUCH_REPLY: [&str; 3] = ["REPLY_MESSAGE_ID_INVALID", "MESSAGE_ID_INVALID", "REPLY_TO_INVALID"];

pub const REFUSED_LINKS: [&str; 6] = ["WEBPAGE_", "URL_INVALID", "MEDIA_EMPTY", "MEDIA_INVALID", "PHOTO_", "IMAGE_PROCESS"];
pub const FILE_ERRORS: [&str; 7] = ["FILE_", "MEDIA_", "PHOTO_", "VIDEO_", "DOCUMENT_", "THUMBNAIL_", "IMAGE_PROCESS"];

pub const INSIDE_ADDRESS: &str = "addresses inside this server or its network are not allowed";

pub const PROXY_FORMS: &str = "Write a proxy as socks5://user:password@host:port, socks4://, http://, https://, mtproxy://secret@host:port, web://secret@host/path, a tg:// or t.me link, or direct.";

pub const NO_MORE_INPUT: &str = "There is no answer because the input has ended.";
