# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

import ast
import base64
import enum
import html
import io
import json
import os
import re
import shutil
import tempfile
from datetime import datetime, timedelta
from typing import Any, Callable, Dict, Iterable, List as Listing, Optional, Tuple

from . import enums, parser

WORD = re.compile(r"(\w+)(?::([^<=]+))?(?:<([\w.]+))?(?:=(.*))?")
WORDS = ("message_text", "caption", "text", "title")
UNUSED = ("", 0, None)
HIDDEN = "raw"
FILES = ("animation", "audio", "cover", "document", "live_photo", "media", "photo", "sticker", "thumbnail", "video", "video_note", "voice")
CHATS = ("chat_id", "from_chat_id", "user_id", "chat_ids", "user_ids", "sender_chat_id", "to_chat_id", "new_owner_chat_id", "actor_chat_id", "linked_chat_id", "receiver_user_id", "manager_bot_id")
LINKED = re.compile(r"(?:(?:https?://)?(?:www\.)?(?:t|telegram)\.(?:me|dog)/|@)?([A-Za-z]\w{3,31})/?")
USUAL_NAMES = {"photo": "photo.jpg", "video": "video.mp4", "audio": "audio.mp3", "voice": "voice.ogg", "animation": "animation.mp4", "video_note": "video.mp4", "sticker": "sticker.webp", "thumbnail": "photo.jpg", "cover": "photo.jpg"}


def chat(value: str) -> Any:
    text = value.strip()
    if text in ("me", "self"):
        return "me"
    if text.lstrip("-").isdecimal():
        return int(text)
    found = LINKED.fullmatch(text)
    return "@" + found[1] if found else text


def dated(value: Any) -> Optional[datetime]:
    return value if isinstance(value, datetime) else datetime.fromtimestamp(value) if value else None


def bytes_in(value: Any) -> bytes:
    return value if isinstance(value, bytes) else base64.b64decode(value)


PLAIN: Dict[str, Callable[[Any, Any], Any]] = {
    "flag": lambda value, _: bool(value),
    "int": lambda value, _: int(value),
    "date": lambda value, _: dated(value),
    "bytes": lambda value, _: bytes_in(value),
}


def reader(kind: str) -> Callable[[Any, Any], Any]:
    if kind in PLAIN:
        return PLAIN[kind]
    if kind.startswith("["):
        one = reader(kind[1:-1])
        return lambda value, client: List(one(item, client) for item in value if item is not None)
    if kind.startswith("e."):
        names = enums.known(kind[2:])
        return lambda value, _: names.get(value, value)
    from . import types

    return getattr(types, kind)._of


def usual(kind: str, text: Optional[str]) -> Any:
    if text is None:
        return None
    if text.isupper():
        return getattr(getattr(enums, "ButtonStyle" if kind == "@style" else kind[2:]), text)
    return ast.literal_eval(text)


class Field:
    __slots__ = ("name", "kind", "path", "default", "reader")

    def __init__(self, word: str) -> None:
        self.name, kind, path, default = WORD.fullmatch(word).groups()
        self.kind = kind or ""
        self.path = (path or self.name).split(".")
        self.default = usual(self.kind, default)
        self.reader: Optional[Callable[[Any, Any], Any]] = None

    def read(self, owner: "Object") -> Any:
        value: Any = owner._raw
        for part in self.path:
            value = value.get(part) if isinstance(value, dict) else None
        if self.kind.startswith("@"):
            from . import shown

            return getattr(shown, self.kind[1:])(owner, value)
        if value is None:
            return False if self.kind == "flag" else self.default
        if not self.kind:
            return value
        if self.reader is None:
            self.reader = reader(self.kind)
        return self.reader(value, owner._client)


class List(list):
    def __str__(self) -> str:
        return json.dumps(self, indent=4, default=Object.default, ensure_ascii=False)

    def __repr__(self) -> str:
        return f"pyrogram.types.List([{','.join(map(repr, self))}])"


class Object:
    _fields: Dict[str, Field] = {}
    _fixed: Dict[str, Any] = {}
    _client: Any = None
    _raw: Optional[Dict[str, Any]] = None

    def __init__(self, *given: Any, client: Any = None, **named: Any) -> None:
        if len(given) > len(self._fields):
            raise TypeError(f"{type(self).__name__}() takes {len(self._fields)} arguments but {len(given)} were given")
        for name, value in zip(self._fields, given):
            if name in named:
                raise TypeError(f"{type(self).__name__}() got multiple values for argument {name!r}")
            named[name] = value
        for name in named:
            if name not in self._fields:
                raise TypeError(f"{type(self).__name__}() got an unexpected keyword argument {name!r}")
        self.__dict__.update((name, named.get(name, field.default)) for name, field in self._fields.items())
        if client is not None:
            self._client = client

    @classmethod
    def _of(cls, raw: Any, client: Any = None) -> Any:
        if raw is None or isinstance(raw, Object):
            return raw
        made = cls.__new__(cls)
        made.__dict__.update(_raw=raw if isinstance(raw, dict) else {}, _client=client)
        return made

    def __getattr__(self, name: str) -> Any:
        field = self._fields.get(name)
        if field is None:
            raise AttributeError(f"{type(self).__name__!r} object has no attribute {name!r}")
        value = self.__dict__[name] = field.default if self._raw is None else field.read(self)
        return value

    def _public(self) -> Dict[str, Any]:
        for name in self._fields if self._raw is not None else ():
            getattr(self, name)
        known = self.__dict__
        out = {name: known[name] for name in self._fields if name in known}
        out.update((name, value) for name, value in known.items() if name not in out and not name.startswith("_"))
        return out

    def bind(self, client: Any) -> None:
        self._client = client
        for value in list(self.__dict__.values()):
            if isinstance(value, Object):
                value.bind(client)

    @staticmethod
    def default(value: Any) -> Any:
        if not isinstance(value, Object):
            return repr(value) if isinstance(value, (bytes, re.Match)) else str(value)
        out = {"_": type(value).__name__}
        for name, one in value._public().items():
            if one is not None and name != HIDDEN:
                out[name] = "*" * 9 if name == "phone_number" else one
        return out

    def __str__(self) -> str:
        return json.dumps(self, indent=4, default=Object.default, ensure_ascii=False)

    def __repr__(self) -> str:
        shown = ", ".join(f"{name}={value!r}" for name, value in self._public().items() if value is not None)
        return f"pyrogram.types.{type(self).__name__}({shown})"

    def __eq__(self, other: object) -> bool:
        return self._public() == other._public() if type(other) is type(self) else NotImplemented

    __hash__ = None  # type: ignore[assignment]

    def __getstate__(self) -> Dict[str, Any]:
        return {name: value for name, value in self.__dict__.items() if name != "_client"}

    def __setstate__(self, state: Dict[str, Any]) -> None:
        self.__dict__.update(state)

    def _put(self, writer: "Writer") -> Dict[str, Any]:
        raw = self._raw
        out = dict(self._fixed) if raw is None else dict(raw)
        for name, value in list(self.__dict__.items()):
            field = self._fields.get(name)
            if field is None or name == HIDDEN or len(field.path) > 1:
                continue
            key = field.path[0]
            if field.kind.startswith("@"):
                from . import shown

                put = getattr(shown, "put_" + field.kind[1:], None)
                if put is not None:
                    put(out, value)
                    continue
                if raw is not None:
                    continue
            if value is None:
                out.pop(key, None)
            elif raw is not None or value != field.default or not any(value is one or value == one for one in UNUSED):
                out[key] = writer.value(value, key, self)
        return self._worded(out, writer) if "parse_mode" in self._fields else out

    def _worded(self, out: Dict[str, Any], writer: "Writer") -> Dict[str, Any]:
        text = next(name for name in WORDS if name in self._fields)
        entities = self._fields.get("caption_entities") or self._fields["entities"]
        mode = out.pop("parse_mode", None)
        if out.get(text) and not out.get(entities.path[0]):
            out[text], found = writer.words(out[text], mode)
            out.pop(entities.path[0], None)
            if found:
                out[entities.path[0]] = found
        return out


class Writer:
    def __init__(self, client: Any = None) -> None:
        self.client = client
        self.folders: Listing[str] = []
        self.size = 0

    def words(self, text: Any, mode: Any = None) -> Tuple[str, Listing[Dict[str, Any]]]:
        if mode is None:
            mode = getattr(self.client, "parse_mode", None)
        return parser.parse(str(text), "default" if mode is None else str(getattr(mode, "value", mode)).lower())

    def value(self, value: Any, name: str = "", owner: Optional[Object] = None) -> Any:
        if name in FILES and (isinstance(value, (str, os.PathLike)) or "file_id" in getattr(value, "_fields", ())):
            return self.media(value, name, owner)
        if type(value) is str:
            return chat(value) if name in CHATS else value
        if value is None or type(value) in (int, bool, float):
            return value
        if isinstance(value, Object):
            return value._put(self)
        if isinstance(value, enum.Enum):
            return value.value
        if isinstance(value, datetime):
            return int(value.timestamp())
        if isinstance(value, timedelta):
            return int((datetime.now() + value).timestamp())
        if isinstance(value, dict):
            return {key: self.value(one, key) for key, one in value.items() if one is not None}
        if isinstance(value, (list, tuple, set, frozenset, range)):
            return [self.value(one, name) for one in value]
        if isinstance(value, (bytes, bytearray)) or hasattr(value, "read"):
            return self.media(value, name, owner)
        return str(value) if isinstance(value, str) else value

    def media(self, value: Any, name: str, owner: Optional[Object]) -> Any:
        if owner is None or name != "media":
            return self.file(value, name)
        return self.file(value, owner._fixed.get("type", "file"), owner.__dict__.get("file_name"))

    def file(self, value: Any, name: str = "file", called: Optional[str] = None) -> Any:
        if value is None:
            return None
        if isinstance(value, Object):
            return value.file_id
        if isinstance(value, (str, os.PathLike)):
            text = os.fspath(value)
            if isinstance(value, str) and "://" in text or not os.path.isfile(text):
                return text
            self.size += os.path.getsize(text)
            return "file://" + os.path.abspath(text)
        source = io.BytesIO(value) if isinstance(value, (bytes, bytearray)) else value
        folder = tempfile.mkdtemp(prefix="telegram_userbot_api_")
        self.folders.append(folder)
        path = os.path.join(folder, os.path.basename(str(called or getattr(source, "name", "") or "")) or USUAL_NAMES.get(name, "file"))
        if source.seekable():
            source.seek(0)
        with open(path, "wb") as copy:
            shutil.copyfileobj(source, copy)
            self.size += copy.tell()
        return "file://" + path

    def clean(self) -> None:
        for folder in self.folders:
            shutil.rmtree(folder, ignore_errors=True)
        self.folders = []


class Str(str):
    __slots__ = ("entities",)
    entities: Optional[Listing[Any]]

    def __new__(cls, *given: Any) -> "Str":
        made = super().__new__(cls, *given)
        made.entities = None
        return made

    def init(self, entities: Optional[Listing[Any]]) -> "Str":
        self.entities = entities
        return self

    @property
    def markdown(self) -> str:
        return parser.to_markdown(str(self), self.entities)

    @property
    def html(self) -> str:
        return parser.to_html(str(self), self.entities)

    def __getitem__(self, wanted: Any) -> str:
        text = str(self)
        if text.isascii():
            return text[wanted]
        places = [at for at, letter in enumerate(text) for _ in range(2 if ord(letter) > 0xFFFF else 1)]
        if not isinstance(wanted, slice):
            return text[places[wanted]]
        return "".join(text[at] for at in distinct(places[wanted]))


def distinct(places: Iterable[int]) -> Iterable[int]:
    before = None
    for place in places:
        if place != before:
            yield place
        before = place


class Link(str):
    __slots__ = ("url", "text", "style")

    def __new__(cls, url: str, text: str, style: Any) -> "Link":
        made = super().__new__(cls, cls._format(url, text, style))
        made.url, made.text, made.style = url, text, style
        return made

    @staticmethod
    def _format(url: str, text: str, style: Any) -> str:
        text = html.escape(text)
        return f"[{text}]({url})" if getattr(style, "value", style) == "markdown" else f"<a href={url}>{text}</a>"

    def __getnewargs__(self) -> Tuple[str, str, Any]:
        return self.url, self.text, self.style

    def __call__(self, other: Optional[str] = None, *, style: Any = None) -> str:
        return self._format(self.url, other or self.text, style or self.style)

    def __str__(self) -> str:
        return self._format(self.url, self.text, self.style)
