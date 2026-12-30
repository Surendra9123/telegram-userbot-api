// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub const MIME_TYPES: [(&str, &str); 38] = [
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("svg", "image/svg+xml"),
    ("heic", "image/heic"),
    ("tif", "image/tiff"),
    ("mp4", "video/mp4"),
    ("m4v", "video/x-m4v"),
    ("mov", "video/quicktime"),
    ("webm", "video/webm"),
    ("mkv", "video/x-matroska"),
    ("avi", "video/x-msvideo"),
    ("3gp", "video/3gpp"),
    ("mp3", "audio/mpeg"),
    ("m4a", "audio/mp4"),
    ("oga", "audio/ogg"),
    ("ogg", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("wav", "audio/x-wav"),
    ("flac", "audio/flac"),
    ("aac", "audio/aac"),
    ("pdf", "application/pdf"),
    ("zip", "application/zip"),
    ("gz", "application/gzip"),
    ("rar", "application/vnd.rar"),
    ("7z", "application/x-7z-compressed"),
    ("apk", "application/vnd.android.package-archive"),
    ("tgs", "application/x-tgsticker"),
    ("json", "application/json"),
    ("doc", "application/msword"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    ("csv", "text/csv"),
    ("html", "text/html"),
    ("txt", "text/plain"),
];

pub const FILE_KINDS: [(&str, &str); 10] = [
    ("photo", "photos"),
    ("video", "videos"),
    ("document", "documents"),
    ("animation", "animations"),
    ("audio", "music"),
    ("voice", "voice"),
    ("video_note", "video_notes"),
    ("sticker", "stickers"),
    ("thumbnail", "thumbnails"),
    ("chat_photo", "profile_photos"),
];
pub const TELEGRAM_FILE_KINDS: [(i32, &str, &str); 10] = [
    (0, "thumbnail", "jpg"),
    (1, "chat_photo", "jpg"),
    (2, "photo", "jpg"),
    (3, "voice", "oga"),
    (4, "video", "mp4"),
    (5, "document", ""),
    (8, "sticker", "webp"),
    (9, "audio", "mp3"),
    (10, "animation", "mp4"),
    (13, "video_note", "mp4"),
];

pub const STICKER_FORMATS: [(&str, &str); 3] = [("static", "image/webp"), ("animated", "application/x-tgsticker"), ("video", "video/webm")];

pub const INLINE_FILES: [(&str, &str, &str); 8] = [
    ("photo", "photo", "image/jpeg"),
    ("gif", "gif", "image/gif"),
    ("mpeg4_gif", "gif", "video/mp4"),
    ("video", "video", "video/mp4"),
    ("audio", "audio", "audio/mpeg"),
    ("voice", "voice", "audio/ogg"),
    ("document", "file", "application/pdf"),
    ("sticker", "sticker", "image/webp"),
];

pub const RICH_FILES: [(&str, &str, &str, &str); 6] = [
    ("photo", "photo", "pageBlockPhoto", "photo_id"),
    ("video", "video", "pageBlockVideo", "video_id"),
    ("animation", "animation", "pageBlockVideo", "video_id"),
    ("audio", "audio", "pageBlockAudio", "audio_id"),
    ("voice_note", "voice", "pageBlockAudio", "audio_id"),
    ("document", "document", "pageBlockDocument", "document_id"),
];
pub const RICH_TEXTS: [(&str, &str, &str); 15] = [
    ("bold", "textBold", ""),
    ("italic", "textItalic", ""),
    ("underline", "textUnderline", ""),
    ("strikethrough", "textStrike", ""),
    ("spoiler", "textSpoiler", ""),
    ("subscript", "textSubscript", ""),
    ("superscript", "textSuperscript", ""),
    ("marked", "textMarked", ""),
    ("code", "textFixed", ""),
    ("mention", "textMention", "username"),
    ("hashtag", "textHashtag", "hashtag"),
    ("cashtag", "textCashtag", "cashtag"),
    ("bot_command", "textBotCommand", "bot_command"),
    ("bank_card_number", "textBankCard", "bank_card_number"),
    ("ton_address", "textTonAddress", "address"),
];
pub const RICH_LINKS: [(&str, &str, &str, &str); 3] = [
    ("email_address", "textEmail", "email", "textAutoEmail"),
    ("phone_number", "textPhone", "phone", "textAutoPhone"),
    ("url", "textUrl", "url", "textAutoUrl"),
];

pub const ALBUM_KINDS: [&str; 5] = ["photo", "video", "live_photo", "audio", "document"];

pub const MEDIA_KINDS: [&str; 9] = ["photo", "live_photo", "video", "document", "animation", "audio", "voice", "video_note", "sticker"];
pub const OTHER_KINDS: [&str; 7] = ["location", "venue", "contact", "dice", "poll", "checklist", "paid_media"];

pub const LINK_STARTS: [&str; 3] = ["t.me/", "telegram.me/", "telegram.dog/"];

pub const INSIDE_OUT: [&str; 12] = [
    "blockquote",
    "expandable_blockquote",
    "pre",
    "code",
    "date_time",
    "text_link",
    "text_mention",
    "bold",
    "italic",
    "underline",
    "strikethrough",
    "spoiler",
];

pub const ENTITIES: [(&str, &str); 15] = [
    ("mention", "messageEntityMention"),
    ("hashtag", "messageEntityHashtag"),
    ("cashtag", "messageEntityCashtag"),
    ("bot_command", "messageEntityBotCommand"),
    ("url", "messageEntityUrl"),
    ("email", "messageEntityEmail"),
    ("phone_number", "messageEntityPhone"),
    ("bank_card_number", "messageEntityBankCard"),
    ("ton_address", "messageEntityTonAddress"),
    ("bold", "messageEntityBold"),
    ("italic", "messageEntityItalic"),
    ("underline", "messageEntityUnderline"),
    ("strikethrough", "messageEntityStrike"),
    ("spoiler", "messageEntitySpoiler"),
    ("code", "messageEntityCode"),
];
pub const DATE_FLAGS: [(char, &str); 5] = [('w', "day_of_week"), ('d', "short_date"), ('D', "long_date"), ('t', "short_time"), ('T', "long_time")];
pub const ENTITIES_BY_TELEGRAM: usize = 9;

pub const HTML_TAGS: [&str; 17] =
        ["a", "b", "strong", "i", "em", "s", "strike", "del", "u", "ins", "tg-spoiler", "tg-emoji", "tg-time", "span", "pre", "code", "blockquote"];

pub const LIVE_PHOTO_FIELDS: [(&str, &str); 7] = [
    ("file_id", "file_id"),
    ("file_unique_id", "file_unique_id"),
    ("width", "width"),
    ("height", "height"),
    ("duration", "duration"),
    ("mime_type", "mime_type"),
    ("file_size", "file_size"),
];

pub const DATE_PARTS: [(i64, &str); 13] =
        [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")];

pub const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
