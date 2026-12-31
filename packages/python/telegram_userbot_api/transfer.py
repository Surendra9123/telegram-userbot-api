# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import inspect
import logging
import threading
from binascii import a2b_base64
from collections import deque
from concurrent.futures import Future
from typing import Any, Callable, Deque, Dict, Iterable, Iterator, Optional, Tuple

from .constants import PIECE, PIECES_AT_ONCE, UPLOAD_PART

log = logging.getLogger("telegram_userbot_api")


def loop_here() -> Optional[asyncio.AbstractEventLoop]:
    try:
        return asyncio.get_running_loop()
    except RuntimeError:
        return None


async def awaited(work: Any) -> Any:
    return await work


async def following(steps: Any) -> Any:
    async for one in steps:
        return one
    return None


class Meter:
    def __init__(self, function: Callable[..., Any], loop: Any, stop: Callable[[], Any]):
        self.function, self.loop, self.stop = function, loop, stop
        self.lock = threading.Lock()
        self.before = 0
        self.latest: Optional[Tuple[int, int]] = None
        self.busy = False
        self.problem: Optional[BaseException] = None
        self.then: Callable[[], None] = lambda: None

    def tell(self, done: int, total: int) -> None:
        with self.lock:
            self.latest = (self.before + done, self.before + total if total else 0)
            if self.busy or self.problem:
                return
            self.busy = True
        threading.Thread(target=self._work, name="progress", daemon=True).start()

    def finish(self, then: Callable[[], None]) -> None:
        with self.lock:
            if self.busy:
                self.then = then
                return
        then()

    def _work(self) -> None:
        while True:
            with self.lock:
                latest, self.latest = self.latest, None
                if latest is None or self.problem:
                    self.busy = False
                    break
            try:
                answer = self.function(*latest)
                if inspect.isawaitable(answer):
                    asyncio.run_coroutine_threadsafe(awaited(answer), self.loop).result()
            except BaseException as problem:
                self.problem = problem
                self.stop()
        self.then()


class Stream:
    def __init__(self, source: Any, name: str, loop: Any):
        self.source, self.name, self.loop = source, name, loop
        self.address = ""
        self.waiting: "Optional[Future[Any]]" = None
        self.unwanted = False

    @staticmethod
    def fits(source: Any) -> bool:
        if not hasattr(source, "read"):
            return hasattr(source, "__aiter__") or hasattr(source, "__next__")
        seekable = getattr(source, "seekable", None)
        return seekable is None or inspect.iscoroutinefunction(source.read) or not seekable()

    def stop(self) -> None:
        self.unwanted = True
        if self.waiting:
            self.waiting.cancel()

    def _wait(self, answer: Any) -> Any:
        if not inspect.isawaitable(answer):
            return answer
        self.waiting = asyncio.run_coroutine_threadsafe(awaited(answer), self.loop)
        if self.unwanted:
            self.waiting.cancel()
        return self.waiting.result()

    def _chunks(self) -> Iterator[bytes]:
        if hasattr(self.source, "read"):
            yield from iter(lambda: self._wait(self.source.read(UPLOAD_PART)) or None, None)
        elif hasattr(self.source, "__aiter__"):
            steps = self.source.__aiter__()
            yield from iter(lambda: self._wait(following(steps)), None)
        else:
            yield from self.source

    def parts(self) -> Iterator[bytes]:
        part = bytearray()
        for chunk in self._chunks():
            view = memoryview(chunk)
            while len(view) and not self.unwanted:
                taken = view[:UPLOAD_PART - len(part)]
                part += taken
                view = view[len(taken):]
                if len(part) == UPLOAD_PART:
                    yield bytes(part)
                    part.clear()
            if self.unwanted:
                return
        if part:
            yield bytes(part)


def piece_in(answer: Dict[str, Any]) -> Tuple[bytes, Optional[int]]:
    return a2b_base64(answer["data"]), answer.get("file_size")


class Pieces:
    def __init__(self, ask: Callable[[int, int], "Future[Any]"], offset: int, limit: int):
        if limit < 0:
            raise ValueError("limit must not be negative.")
        self.ask, self.offset, self.limit = ask, offset, limit
        self.at, self.end = offset, offset + limit if limit else None
        self.is_sure = False
        self.flying: "Deque[Tuple[int, Future[Any]]]" = deque()

    def _next(self) -> "Optional[Future[Any]]":
        while len(self.flying) < (PIECES_AT_ONCE if self.is_sure else 1) and (self.end is None or self.at < self.end):
            size = PIECE - max(self.at, 0) % PIECE
            if self.end is not None:
                size = min(size, self.end - self.at)
            self.flying.append((size, self.ask(self.at, size)))
            self.at += size
        return self.flying[0][1] if self.flying else None

    def _take(self, answer: Tuple[bytes, Optional[int]]) -> bytes:
        data, whole = answer
        size, _ = self.flying.popleft()
        if whole and not self.is_sure:
            if self.offset < 0:
                start = max(whole + self.offset, 0)
                self.at, self.end = start + len(data), start + self.limit if self.limit else None
            self.end, self.is_sure = min(self.end or whole, whole), True
        elif len(data) < size:
            self.end = self.at
        return data

    def _drop(self) -> None:
        for _, answer in self.flying:
            if not answer.cancel() and answer.done():
                answer.exception()
        self.flying.clear()

    def __iter__(self) -> Iterator[bytes]:
        try:
            for answer in iter(self._next, None):
                data = self._take(answer.result())
                if data:
                    yield data
        finally:
            self._drop()

    async def __aiter__(self) -> Any:
        try:
            for answer in iter(self._next, None):
                data = self._take(await asyncio.wrap_future(answer))
                if data:
                    yield data
        finally:
            self._drop()


def held_back(parts: Iterable[bytes], most: int) -> Iterator[Tuple[bytes, bool]]:
    held: Deque[bytes] = deque()
    is_big = False
    for part in parts:
        held.append(part)
        is_big = is_big or len(held) > most
        while is_big and len(held) > 1:
            yield held.popleft(), False
    yield b"".join(held), True
