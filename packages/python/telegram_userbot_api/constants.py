# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import re

FIRST_NUMBER = -(2 ** 60)
CANCELLED_REST = 1
LAST_REST = 2
ENDINGS = {"photo": "jpg", "video": "mp4", "animation": "mp4", "video_note": "mp4", "audio": "mp3", "voice": "ogg", "sticker": "webp"}
WITH_FILES = ("document", "photo", "video", "animation", "audio", "voice", "video_note", "sticker")
KEYS_FROM = "https://my.telegram.org"

USUAL_NAMES = {"photo": "photo.jpg", "video": "video.mp4", "audio": "audio.mp3", "voice": "voice.ogg", "animation": "animation.mp4", "video_note": "video.mp4", "sticker": "sticker.webp", "thumbnail": "photo.jpg", "cover": "photo.jpg"}
LAST_WORDS = 20
OUTCOME_UNKNOWN_TEXT = "; it is unknown whether this request was carried out."
LAST_UPDATES = 500

PIECE = 1 << 20
PIECES_AT_ONCE = 4
UPLOAD_PART = 512 << 10
UPLOADS_AT_ONCE = 8
SMALL_PARTS = 20

TEXT_FIELDS = ("text", "caption", "data", "query", "invoice_payload")
OTHER_NAMES = {"from_user": "from"}
PATTERN_FLAGS = {"i": re.I, "m": re.M, "s": re.S, "x": re.X, "a": re.A}
PROXY_METHODS = ("setProxy", "deleteProxy", "getProxy", "checkProxy")
