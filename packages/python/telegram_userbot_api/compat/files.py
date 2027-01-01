# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import base64
import struct
from typing import Any, List as Listing, Optional, Tuple

from .constants import BIG_CHAT_PHOTO, FILE_FORMAT, FILE_NUMBERS, HAS_REFERENCE, OWN_FILE, OWN_FILE_VERSION, OWN_UNIQUE_SIZE, PLACE_MARK, SAME_FILE, ZEROS


def packed(data: bytes) -> str:
    short = ZEROS.sub(lambda found: bytes((0, len(found[0]))), data)
    return base64.urlsafe_b64encode(short).decode().rstrip("=")


def opened(text: str) -> bytes:
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def own_parts(data: bytes) -> Optional[Tuple[Any, Listing[bytes]]]:
    if len(data) < OWN_FILE.size or data[0] != OWN_FILE_VERSION or data[1] >= len(FILE_NUMBERS):
        return None
    parts, at = [], OWN_FILE.size
    while at < len(data):
        parts.append(data[at + 1:at + 1 + data[at]])
        at += 1 + data[at]
    return (OWN_FILE.unpack_from(data), parts) if len(parts) == 3 and at == len(data) else None


def with_length(data: bytes) -> bytes:
    head = bytes((len(data),)) if len(data) < 254 else b"\xfe" + len(data).to_bytes(3, "little")
    return head + data + bytes(-len(head + data) % 4)


def file_id(text: str, is_bot: bool = False) -> str:
    try:
        found = own_parts(opened(text))
    except ValueError:
        return text
    if found is None:
        return text
    (_, kind, dc, source, media, key, size, account, chat, message), (ending, thumb, reference) = found
    number = FILE_NUMBERS[kind]
    out = struct.pack("<2i", number | (HAS_REFERENCE if reference else 0), dc) + (with_length(reference) if reference else b"")
    if number == FILE_NUMBERS[-1]:
        out += struct.pack("<3qi2qi", media, 0, 0, 3 if thumb == BIG_CHAT_PHOTO else 2, chat, key, 0)
    elif thumb:
        out += struct.pack("<3q4i", media, key, 0, 1, number, thumb[0], 0)
    else:
        out += struct.pack("<2q", media, key)
    if not is_bot:
        out += PLACE_MARK + struct.pack("<B4q", source, size, account, chat, message) + bytes((len(ending),)) + ending
    return packed(out + FILE_FORMAT)


def unique_id(text: str) -> str:
    try:
        data = opened(text)
    except ValueError:
        return text
    return packed(struct.pack("<i", SAME_FILE) + data[1:9]) if len(data) >= OWN_UNIQUE_SIZE else text


def own_id(media: Any, name: str = "file_id") -> str:
    return media if isinstance(media, str) else own_value(media, name) or getattr(media, name)


def own_value(media: Any, name: str) -> Any:
    raw = getattr(media, "_raw", None)
    return getattr(media, name, None) if raw is None else raw.get(name)
