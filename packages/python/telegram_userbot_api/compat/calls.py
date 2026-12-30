# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import base64
import functools
import inspect
from pathlib import Path
from typing import Any, AsyncIterator, Callable, Dict, FrozenSet, Iterator, List as Listing, Optional

from . import enums, types
from .objects import FILES, List, Object, Writer

ROWS = Path(__file__).with_name("tables") / "calls.txt"
RENAMED = {"thumb": "thumbnail", "effect_id": "message_effect_id", "video_cover": "cover", "video_start_timestamp": "start_timestamp"}
ENTITIES = {"text": "entities", "caption": "caption_entities"}
OLD_REPLY = {"reply_to_message_id": "message_id", "reply_to_chat_id": "chat_id", "reply_to_story_id": "story_id", "quote_text": "quote", "quote_entities": "quote_entities", "quote_offset": "quote_position"}
NOT_SENT = ("self", "progress", "progress_args", "disable_web_page_preview", *OLD_REPLY)
PLAIN: Dict[str, Callable[[Any], Any]] = {"bool": bool, "int": int, "float": float, "str": str, "dict": dict}
EMPTY = ("", 0, None, ())
CODED = ("waveform", "option_id")
ALWAYS = "!"


def is_running() -> bool:
    try:
        asyncio.get_running_loop()
    except RuntimeError:
        return False
    return True


def now(client: Any, work: Any) -> Any:
    if is_running():
        return work
    loop = client.loop
    return asyncio.run_coroutine_threadsafe(work, loop).result() if loop.is_running() else loop.run_until_complete(work)


def one_by_one(client: Any, items: AsyncIterator[Any]) -> Iterator[Any]:
    async def following() -> Any:
        try:
            return await items.__anext__()
        except StopAsyncIteration:
            return now

    while True:
        item = now(client, following())
        if item is now:
            return
        yield item


def client_of(owner: Any) -> Any:
    return owner._client if isinstance(owner, Object) else owner


def both(work: Callable[..., Any]) -> Callable[..., Any]:
    if inspect.isasyncgenfunction(work):

        @functools.wraps(work)
        def listed(self: Any, *given: Any, **named: Any) -> Any:
            items = work(self, *given, **named)
            return items if is_running() else one_by_one(client_of(self), items)

        return listed

    @functools.wraps(work)
    def called(self: Any, *given: Any, **named: Any) -> Any:
        return now(client_of(self), work(self, *given, **named))

    return called


async def finish(progress: Optional[Callable[..., Any]], more: Any, size: int) -> None:
    if progress is None:
        return
    if inspect.iscoroutinefunction(progress):
        await progress(size, size, *more)
    else:
        await asyncio.get_running_loop().run_in_executor(None, progress, size, size, *more)


def reply_of(given: Dict[str, Any]) -> Any:
    old = {new: given[name] for name, new in OLD_REPLY.items() if given.get(name) is not None}
    reply = given.get("reply_parameters")
    if reply is not None or not old:
        return reply
    if "quote" in old:
        old["quote_parse_mode"] = given.get("parse_mode")
    return types.ReplyParameters(**old)


def preview_of(client: Any, given: Dict[str, Any]) -> Any:
    known = given.get("link_preview_options")
    if known is None and given.get("disable_web_page_preview") is not None:
        return types.LinkPreviewOptions(is_disabled=given["disable_web_page_preview"])
    return known if known is not None else getattr(client, "link_preview_options", None)


def written(client: Any, given: Dict[str, Any], writer: Writer, names: Optional[Dict[str, str]] = None, defaults: Optional[Dict[str, Any]] = None) -> Dict[str, Any]:
    out: Dict[str, Any] = {}
    names, defaults = names or {}, defaults or {}
    mode = given.get("parse_mode")
    for name, value in given.items():
        if name in NOT_SENT or name == "parse_mode":
            continue
        if name == "reply_parameters":
            value = reply_of(given)
        elif name == "link_preview_options":
            value = preview_of(client, given)
        key = names.get(name) or RENAMED.get(name, name)
        if value is None or not key.endswith(ALWAYS) and name in defaults and value in EMPTY and value == defaults[name] and type(value) is type(defaults[name]):
            continue
        key = key.rstrip(ALWAYS)
        entities = ENTITIES.get(name)
        if entities and "parse_mode" in given and not given.get(entities):
            out[key], found = writer.words(value, mode)
            if found:
                out[entities] = found
        elif key in CODED and isinstance(value, bytes):
            out[key] = base64.b64encode(value).decode()
        elif key in FILES and not isinstance(value, (dict, list)) and not (isinstance(value, Object) and "file_id" not in value._fields):
            out[key] = writer.file(value, key, given.get("file_name") if key not in ("thumbnail", "cover") else None)
        else:
            out[key] = writer.value(value, key)
    return out


def result(kind: str, answer: Any, client: Any) -> Any:
    if kind in PLAIN:
        return None if answer is None else PLAIN[kind](answer)
    if kind.startswith("["):
        return List(result(kind[1:-1], item, client) for item in ([answer] if isinstance(answer, dict) else answer or []))
    return None if answer is None or isinstance(answer, bool) else getattr(types, kind)._of(answer, client)


def found_in(answer: Any, path: str) -> Any:
    for part in path.split(".") if path else ():
        answer = answer.get(part) if isinstance(answer, dict) else None
    return answer


def is_big(value: Any) -> bool:
    return hasattr(value, "read") or isinstance(value, (bytes, bytearray)) or isinstance(value, list) and any(map(is_big, value)) or isinstance(value, Object) and is_big(value.__dict__.get("media"))


class Row:
    def __init__(self, line: str) -> None:
        self.head, call, *kind = line.split(" | ")
        self.name, *self.words = self.head.split(" ")
        self.name = self.name.rpartition(".")[2]
        self.method, *more = call.split(" ")
        self.kind = kind[0] if kind else ""
        self.names = dict(word.split(">") for word in more if ">" in word)
        self.path = next((word[1:] for word in more if word.startswith("<")), "")
        self.fixed = {key: value == "true" or value for key, value in (word[1:].split("=", 1) for word in more if word.startswith("+"))}
        self.defaults: Dict[str, Any] = {}

    def function(self, does: Callable[..., Any], home: str, extra: str = "") -> Any:
        params = ", ".join(word[:-1] + "=None" if word.endswith("?") else word for word in self.words)
        rest = "".join(f", {part}" for part in (params, extra) if part)
        space = {"does": does, "row": self, "__name__": __name__, "StickerType": enums.StickerType, "PollType": enums.PollType}
        exec(f"def {self.name}(self{rest}):\n    return does(self, row, locals())", space)
        made = space[self.name]
        self.defaults = {name: one.default for name, one in inspect.signature(made).parameters.items() if one.default is not inspect.Parameter.empty}
        made.__qualname__ = f"{home}.{self.name}"
        made.__doc__ = f"Runs the method {self.method} of the userbot API."
        return made


async def call(client: Any, row: Row, given: Dict[str, Any]) -> Any:
    writer = Writer(client)
    try:
        if any(is_big(value) for value in given.values()):
            params = await asyncio.to_thread(written, client, given, writer, row.names, row.defaults)
        else:
            params = written(client, given, writer, row.names, row.defaults)
        answer = await client.request(row.method, {**params, **row.fixed})
        await finish(given.get("progress"), given.get("progress_args", ()), writer.size)
    finally:
        writer.clean()
    return result(row.kind, found_in(answer, row.path), client)


def direct(client: Any, row: Row, given: Dict[str, Any]) -> Any:
    return now(client, call(client, row, given))


@functools.lru_cache(maxsize=None)
def known_to(kind: type, method: str) -> FrozenSet[str]:
    return frozenset(inspect.signature(getattr(kind, method)).parameters)


def onward(owner: Any, row: Row, given: Dict[str, Any]) -> Any:
    del given["self"]
    client = owner._client
    is_reply = given.pop("quote", None) is not False and row.name.startswith("reply")
    known = known_to(type(client), row.method)
    for name, value in owner._answered(is_reply).items():
        if name in known and value is not None and given.get(name) is None:
            given[name] = value
    return getattr(client, row.method)(**given)


class Lazy:
    def __init__(self, line: str, does: Callable[..., Any], extra: str = "") -> None:
        self.line, self.does, self.extra = line, does, extra
        self.home: Any = None

    def __set_name__(self, home: Any, _: str) -> None:
        self.home = home

    def __get__(self, owner: Any, kind: Any = None) -> Any:
        row = Row(self.line)
        made = row.function(self.does, self.home.__name__, self.extra)
        setattr(self.home, row.name, made)
        return made if owner is None else made.__get__(owner, kind)


def lines() -> Listing[str]:
    return ROWS.read_text(encoding="utf-8").splitlines()


def of_client() -> Dict[str, Lazy]:
    return {line.split(" ", 1)[0]: Lazy(line, direct) for line in lines() if "." not in line.split(" ", 1)[0]}


def of_type(name: str) -> Dict[str, Lazy]:
    return {line.split(" ", 1)[0].partition(".")[2]: Lazy(line, onward, "quote=None" if ".reply" in line.split(" ", 1)[0] else "") for line in lines() if line.startswith(name + ".")}
