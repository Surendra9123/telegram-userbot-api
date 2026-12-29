# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import inspect
import re
import weakref
from typing import Any, Awaitable, Callable, Coroutine, Iterable, List, Optional, Tuple, Union

Aside = Optional[Callable[..., Awaitable[Any]]]
Who = Union[int, str]
WORDS = ("text", "caption", "data", "query", "invoice_payload")
OTHER_NAMES = {"from_user": "from"}
FLAGS = {"i": re.I, "m": re.M, "s": re.S, "x": re.X, "a": re.A}


def at_once(work: "Coroutine[Any, Any, Any]") -> Any:
    try:
        work.send(None)
    except StopIteration as done:
        return done.value
    work.close()
    raise TypeError("this filter has to wait for something, so it only works in a handler")


def is_async(function: Any) -> bool:
    return inspect.iscoroutinefunction(function) or inspect.iscoroutinefunction(getattr(function, "__call__", None))


def wants(function: Callable[..., Any], most: int) -> int:
    try:
        given = inspect.signature(function).parameters.values()
    except (TypeError, ValueError):
        return 1
    if any(p.kind is p.VAR_POSITIONAL for p in given):
        return most
    return min(sum(p.kind in (p.POSITIONAL_ONLY, p.POSITIONAL_OR_KEYWORD) and p.default is p.empty for p in given), most)


def many(given: Any) -> list:
    return [given] if isinstance(given, (str, int)) else list(given)


def found_at(data: Any, path: str) -> Any:
    if path.partition(".")[0] == "chat" and isinstance(data, dict) and not data.get("chat"):
        data = data.get("message")
    for name in path.split("."):
        name = OTHER_NAMES.get(name, name)
        data = (data.get(name) or (data.get("user") if name == "from" else data.get(name))) if isinstance(data, dict) else None
    return data


def words_of(update: Any) -> str:
    data = update.to_dict()
    return next((data[name] for name in WORDS if data.get(name)), "")


class Filter:
    rule: List[Any] = ["ask"]
    simple = True
    parts: "Tuple[Filter, ...]" = ()

    async def fits(self, update: Any, aside: Aside = None) -> bool:
        return self.test(update)

    def test(self, update: Any) -> bool:
        return True

    def __call__(self, update: Any) -> bool:
        return at_once(self.fits(update))

    def __and__(self, other: Any) -> "Filter":
        return Several("and", self, made(other))

    def __rand__(self, other: Any) -> "Filter":
        return Several("and", made(other), self)

    def __or__(self, other: Any) -> "Filter":
        return Several("or", self, made(other))

    def __ror__(self, other: Any) -> "Filter":
        return Several("or", made(other), self)

    def __invert__(self) -> "Filter":
        return Not(self)


class Several(Filter):
    def __init__(self, kind: str, *parts: Filter):
        self.kind, self.parts, self.simple = kind, parts, not any(not part.simple for part in parts)

    @property
    def rule(self) -> List[Any]:
        return [self.kind, *(part.rule for part in self.parts)]

    async def fits(self, update: Any, aside: Aside = None) -> bool:
        last = self.kind == "or"
        for part in self.parts:
            if await part.fits(update, aside) == last:
                return last
        return not last


class Not(Filter):
    def __init__(self, part: Filter):
        self.parts, self.simple = (part,), part.simple

    @property
    def rule(self) -> List[Any]:
        return ["not", self.parts[0].rule]

    async def fits(self, update: Any, aside: Aside = None) -> bool:
        return not await self.parts[0].fits(update, aside)


class Own(Filter):
    def __init__(self, function: Callable[..., Any], name: Optional[str] = None, **data: Any):
        self.function, self.count, self.name = function, wants(function, 3), name or getattr(function, "__name__", "filter")
        self.simple = not is_async(function)
        if not self.count:
            raise TypeError("a filter must take the message")
        self.__dict__.update(data)

    def __repr__(self) -> str:
        return f"<Filter {self.name}>"

    async def fits(self, update: Any, aside: Aside = None) -> bool:
        given = (self, update._client, update)[3 - self.count:]
        if not self.simple:
            return bool(await self.function(*given))
        return bool(await aside(self.function, *given) if aside else self.function(*given))


class Field(Filter):
    def __init__(self, path: str, *values: Any):
        self.path, self.values = path, values
        self.rule = ["in", path, *values] if values else ["there", path]

    def test(self, update: Any) -> bool:
        found = found_at(update.to_dict(), self.path)
        return any(found == value and type(found) is type(value) for value in self.values) if self.values else found is not None


class Mine(Filter):
    rule = ["mine"]

    def test(self, update: Any) -> bool:
        data = update.to_dict()
        return data.get("outgoing") is True or (found_at(data, "from") or {}).get("id") == update._client.me.id


class Command(Filter):
    def __init__(self, commands: Union[str, Iterable[str]], prefixes: Union[None, str, Iterable[str]]):
        self.names, self.starts = [name.lower() for name in many(commands)], list(prefixes or [""])
        self.rule = ["command", self.names, self.starts]

    def test(self, update: Any) -> bool:
        words = words_of(update)
        start = next((s for s in self.starts if words.startswith(s)), None)
        parts = words[len(start):].split() if start is not None else []
        if not parts or words[len(start)].isspace() or parts[0].split("@")[0].lower() not in self.names:
            return False
        update.command = parts
        return True


class Pattern(Filter):
    def __init__(self, pattern: "Union[str, re.Pattern[str]]", flags: int):
        self.pattern = re.compile(pattern, flags)
        self.rule = ["regex", self.pattern.pattern, "".join(letter for letter, flag in FLAGS.items() if self.pattern.flags & flag)]

    def test(self, update: Any) -> bool:
        update.matches = self.pattern.search(words_of(update))
        return update.matches is not None


class Words(Filter):
    def __init__(self, words: Union[str, Iterable[str]]):
        self.words = [word.lower() for word in many(words)]
        self.rule = ["contains", self.words]

    def test(self, update: Any) -> bool:
        text = words_of(update).lower()
        return any(word in text for word in self.words)


class People(Filter):
    def __init__(self, path: str, who: Union[Who, Iterable[Who]]):
        self.path, self.who, self.clients = path, dict.fromkeys(map(name_of, many(who))), weakref.WeakSet()

    @property
    def rule(self) -> List[Any]:
        return ["who", self.path, list(self.who)]

    def test(self, update: Any) -> bool:
        found = found_at(update.to_dict(), self.path)
        if not isinstance(found, dict):
            return False
        return found.get("id") in self.who or (found.get("username") or " ").lower() in self.who or ("me" in self.who and found.get("id") == update._client.me.id)

    def add(self, *who: Who) -> None:
        self.who.update(dict.fromkeys(map(name_of, who)))
        self.changed()

    def remove(self, *who: Who) -> None:
        for one in map(name_of, who):
            self.who.pop(one, None)
        self.changed()

    def changed(self) -> None:
        for client in list(self.clients):
            client._listen()


def name_of(who: Who) -> Who:
    if isinstance(who, int):
        return who
    name = re.sub(r"^(https?://)?(t|telegram)\.me/", "", who.strip()).lstrip("@").lower()
    return int(name) if re.fullmatch(r"-?\d+", name) else name


def made(given: Any) -> Filter:
    if isinstance(given, Filter):
        return given
    if not callable(given):
        raise TypeError(f"{given!r} is not a filter")
    return Own(given)


def people_in(given: Filter) -> Iterable[People]:
    if isinstance(given, People):
        yield given
    for part in given.parts:
        yield from people_in(part)


def create(function: Callable[..., Any], name: Optional[str] = None, **data: Any) -> Filter:
    return Own(function, name, **data)


def field(path: str, *values: Any) -> Filter:
    return Field(path, *values)


def command(commands: Union[str, Iterable[str]], prefixes: Union[None, str, Iterable[str]] = "./") -> Filter:
    return Command(commands, prefixes)


def regex(pattern: "Union[str, re.Pattern[str]]", flags: int = 0) -> Filter:
    return Pattern(pattern, flags)


def contains(words: Union[str, Iterable[str]]) -> Filter:
    return Words(words)


def user(users: Union[Who, Iterable[Who]] = ()) -> People:
    return People("from", users)


def chat(chats: Union[Who, Iterable[Who]] = ()) -> People:
    return People("chat", chats)


all = Several("and")
me = outgoing = Mine()
incoming = ~me
bot = field("from.is_bot", True)
private, group, channel, forum = field("chat.type", "private"), field("chat.type", "group", "supergroup"), field("chat.type", "channel"), field("chat.is_forum", True)
text, caption, media = field("text"), field("caption"), field("media_type")
photo, video, audio, voice, document = field("photo"), field("video"), field("audio"), field("voice"), field("document")
animation, sticker, video_note, location, venue = field("animation"), field("sticker"), field("video_note"), field("location"), field("venue")
contact, poll, dice, media_group, media_spoiler = field("contact"), field("poll"), field("dice"), field("media_group_id"), field("has_media_spoiler")
reply, quote, forwarded, edited, mentioned = field("reply_to_message"), field("quote"), field("forward_origin"), field("edit_date"), field("is_mentioned")
via_bot, sender_chat, topic, linked_channel = field("via_bot"), field("sender_chat"), field("is_topic_message"), field("is_automatic_forward")
service, new_chat_members, left_chat_member = field("service_type"), field("new_chat_members"), field("left_chat_member")
new_chat_title, new_chat_photo, pinned_message = field("new_chat_title"), field("new_chat_photo"), field("pinned_message")
