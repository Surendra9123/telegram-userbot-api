# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import re
from typing import Any, Callable, Iterable, Union

Test = Callable[[Any], Any]


class Filter:
    def __init__(self, test: Test):
        self.test = test

    def __call__(self, message: Any) -> bool:
        return bool(self.test(message))

    def __and__(self, other: Test) -> "Filter":
        return Filter(lambda message: self(message) and other(message))

    def __rand__(self, other: Test) -> "Filter":
        return Filter(lambda message: other(message) and self(message))

    def __or__(self, other: Test) -> "Filter":
        return Filter(lambda message: self(message) or other(message))

    def __ror__(self, other: Test) -> "Filter":
        return Filter(lambda message: other(message) or self(message))

    def __invert__(self) -> "Filter":
        return Filter(lambda message: not self(message))


def create(test: Test) -> Filter:
    return Filter(test)


def has(*names: str) -> Filter:
    return Filter(lambda message: any(name in message for name in names))


def kind(*types: str) -> Filter:
    return Filter(lambda message: message.chat.type in types)


def words_of(message: Any) -> str:
    return message.text or message.caption or ""


def many(given: Any) -> list:
    return [given] if isinstance(given, (str, int)) else list(given)


def command(commands: Union[str, Iterable[str]], prefixes: Union[str, Iterable[str]] = "./") -> Filter:
    names, starts = [name.lower() for name in many(commands)], tuple(prefixes)

    def test(message: Any) -> bool:
        words = words_of(message)
        start = next((s for s in starts if words.startswith(s)), None)
        parts = words[len(start):].split() if start is not None else []
        if not parts or words[len(start)].isspace() or parts[0].split("@")[0].lower() not in names:
            return False
        message.command = parts
        return True
    return Filter(test)


def regex(pattern: Union[str, "re.Pattern[str]"], flags: int = 0) -> Filter:
    wanted = re.compile(pattern, flags)

    def test(message: Any) -> bool:
        message.matches = wanted.search(words_of(message))
        return message.matches is not None
    return Filter(test)


def is_one_of(who: Any, wanted: list) -> bool:
    if who is None:
        return False
    names = [str(name).lower().lstrip("@") for name in wanted if isinstance(name, str)]
    return who.id in wanted or (who.username or "").lower() in names or ("me" in names and who.id == who._client.me.id)


def user(users: Union[int, str, Iterable[Union[int, str]]]) -> Filter:
    wanted = many(users)
    return Filter(lambda message: is_one_of(message.from_user, wanted))


def chat(chats: Union[int, str, Iterable[Union[int, str]]]) -> Filter:
    wanted = many(chats)
    return Filter(lambda message: is_one_of(message.chat, wanted))


all = Filter(lambda message: True)
me = Filter(lambda message: message.is_mine)
incoming = ~me
text, caption = has("text"), has("caption")
photo, video, audio, voice, document = has("photo"), has("video"), has("audio"), has("voice"), has("document")
animation, sticker, video_note, location, contact, poll = has("animation"), has("sticker"), has("video_note"), has("location"), has("contact"), has("poll")
media = has("media_type")
reply, forwarded, service, edited = has("reply_to_message"), has("forward_origin"), has("service_type"), has("edit_date")
private, group, channel = kind("private"), kind("group", "supergroup"), kind("channel")
bot = Filter(lambda message: message.from_user is not None and message.from_user.is_bot)
new_chat_members, left_chat_member = has("new_chat_members"), has("left_chat_member")
