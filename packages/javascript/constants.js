// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

export const ENDINGS = { photo: "jpg", video: "mp4", animation: "mp4", video_note: "mp4", audio: "mp3", voice: "ogg", sticker: "webp" };
export const WITH_FILES = ["document", "photo", "video", "animation", "audio", "voice", "video_note", "sticker"];
export const KEYS_FROM = "https://my.telegram.org";
export const CODE_WAYS = { app: "in your Telegram app", sms: "by SMS", call: "by a phone call", emailcode: "by email" };

export const USUAL_NAMES = { photo: "photo.jpg", video: "video.mp4", audio: "audio.mp3", voice: "voice.ogg", animation: "animation.mp4", video_note: "video.mp4", sticker: "sticker.webp", thumbnail: "photo.jpg", cover: "photo.jpg" };
export const LAST_WORDS = 20_000;
export const LAST_UPDATES = 500;
export const FIRST_REST = 1000;
export const LONGEST_REST = 30_000;

export const PIECE = 1 << 20;
export const PIECES_AT_ONCE = 4;
export const UPLOAD_PART = 512 << 10;
export const UPLOADS_AT_ONCE = 8;
export const SMALL_PARTS = 20;

export const ANSWER_ONLY = /^(get|translate)/;
export const FIRST_NUMBER = -(2 ** 50);

export const SPACE = /(?:[^\S\ufeff]|[\x1c-\x1f\x85])+/u;
export const PROXY_METHODS = ["setProxy", "deleteProxy", "getProxy", "checkProxy"];
