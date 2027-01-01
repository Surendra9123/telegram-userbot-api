# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import atexit
import getpass
import inspect
import itertools
import logging
import os
import re
import signal
import sys
import threading
import time
from collections import deque
from concurrent.futures import Future, InvalidStateError
from concurrent.futures import TimeoutError as NotYet
from contextlib import suppress
from functools import partial
from pathlib import Path
from queue import SimpleQueue
from typing import Any, Callable, Dict, Iterable, List, Optional, Sequence, Set, Tuple, Union

from . import events
from . import filters as tests
from .constants import CANCELLED_REST, ENDINGS, FIRST_NUMBER, KEYS_FROM, LAST_REST, PROXY_METHODS, WITH_FILES
from .engine import ApiError, Engine
from .events import Actions, ConnectHandler, DisconnectHandler, ErrorHandler, Handler, Life, LifeHandler, StartHandler, StopHandler, plugins
from .handlers import Handlers, MessageHandler
from .methods import Methods
from .objects import ContinuePropagation, Progress, StopPropagation, shaped
from .program import place
from .transfer import Pieces, loop_here, piece_in
from .types import User

SHAPES = {kind: one.shape for one in Handler.__subclasses__() for kind in one.kinds}
log = logging.getLogger("telegram_userbot_api")


def result_of(future: "Future[Any]") -> Any:
    if loop_here():
        return asyncio.wrap_future(future)
    while True:
        try:
            return future.result(1)
        except NotYet:
            if future.done():
                return future.result()


def chat_in(update: Dict[str, Any]) -> Optional[int]:
    for place in (update, update.get("message")):
        if isinstance(place, dict) and isinstance(place.get("chat"), dict):
            return place["chat"].get("id")
    return None


def finished(value: Any = None) -> "Future[Any]":
    future: "Future[Any]" = Future()
    future.set_result(value)
    return future


def after(future: "Future[Any]", value: Any) -> "Future[Any]":
    out: "Future[Any]" = Future()
    future.add_done_callback(lambda _: out.set_result(value))
    return out


def run_into(future: "Future[Any]", function: Callable[..., Any], *given: Any) -> None:
    try:
        settle(future, function(*given))
    except BaseException as problem:
        settle(future, problem=problem)


def settle(future: "Future[Any]", value: Any = None, problem: Optional[BaseException] = None) -> bool:
    try:
        future.set_exception(problem) if problem else future.set_result(value)
        return True
    except InvalidStateError:
        return False


class Workers:
    def __init__(self, most: int):
        self.jobs: "SimpleQueue[Any]" = SimpleQueue()
        self.lock = threading.Lock()
        self.most, self.count = most, 0

    def add(self, *job: Any) -> None:
        self.jobs.put(job)
        with self.lock:
            if self.count >= self.most:
                return
            self.count += 1
        threading.Thread(target=self._work, name="handler", daemon=True).start()

    def _work(self) -> None:
        for work, *given in iter(self.jobs.get, None):
            try:
                work(*given)
            except BaseException:
                log.exception("A handler has failed.")
            with self.lock:
                if self.count > self.most:
                    self.count -= 1
                    return

    def change(self, more: int) -> None:
        with self.lock:
            self.most += more
        if more > 0:
            self.add(int)

    def end(self) -> None:
        for _ in range(self.count):
            self.jobs.put(None)


class Lines:
    def __init__(self) -> None:
        self.waiting: "Dict[int, deque[Callable[[Callable[[], None]], None]]]" = {}
        self.lock = threading.Lock()

    def add(self, chat: int, job: Callable[[Callable[[], None]], None]) -> None:
        with self.lock:
            if chat in self.waiting:
                return self.waiting[chat].append(job)
            self.waiting[chat] = deque()
        job(partial(self._next, chat))

    def _next(self, chat: int) -> None:
        with self.lock:
            if not self.waiting[chat]:
                del self.waiting[chat]
                return
            job = self.waiting[chat].popleft()
        job(partial(self._next, chat))

    def end(self) -> int:
        with self.lock:
            left = sum(map(len, self.waiting.values()))
            for line in self.waiting.values():
                line.clear()
        return left


class Pages:
    def __init__(self, ask: Callable[..., "Future[Any]"], limit: int, step: int, params: Dict[str, Any], go_on: Callable[[Any, Dict[str, Any]], Tuple[Any, bool]]):
        self.ask, self.limit, self.step, self.params, self.go_on = ask, limit, step, params, go_on
        self.count, self.more = 0, True

    def _next(self) -> "Future[Any]":
        return self.ask(limit=min(self.limit - self.count, self.step) if self.limit else self.step, **self.params)

    def _take(self, page: Any) -> Any:
        found, self.more = self.go_on(page, self.params)
        self.count += len(found)
        self.more = self.more and bool(found) and not (self.limit and self.count >= self.limit)
        return found[:len(found) - max(self.count - self.limit, 0)] if self.limit else found

    def __iter__(self) -> Any:
        while self.more:
            yield from self._take(self._next().result())

    async def __aiter__(self) -> Any:
        while self.more:
            for one in self._take(await asyncio.wrap_future(self._next())):
                yield one


def older(page: Any, params: Dict[str, Any]) -> Tuple[Any, bool]:
    if page.messages:
        params["offset_id"] = page.messages[-1].message_id
    return page.messages, True


def by_offset(name: str) -> Callable[[Any, Dict[str, Any]], Tuple[Any, bool]]:
    def go_on(page: Any, params: Dict[str, Any]) -> Tuple[Any, bool]:
        params["offset"] = page.get("next_offset")
        return page.get(name, []), params["offset"] is not None
    return go_on


def by_count(page: Any, params: Dict[str, Any]) -> Tuple[Any, bool]:
    params["offset"] = params.get("offset", 0) + len(page.members)
    return page.members, params["offset"] < page.total_count


class Client(Methods, Handlers):
    me: User
    on_start = Life(StartHandler)
    on_stop = Life(StopHandler)
    on_connect = Life(ConnectHandler)
    on_disconnect = Life(DisconnectHandler)
    on_error = Life(ErrorHandler)

    def __init__(
        self,
        name: str = "my_account",
        api_id: Optional[Union[int, str]] = None,
        api_hash: Optional[str] = None,
        *,
        bot_token: Optional[str] = None,
        phone_number: Optional[str] = None,
        password: Optional[str] = None,
        session_string: Optional[str] = None,
        proxy: Union[None, str, Dict[str, Any], Sequence[Any]] = None,
        transport: Optional[str] = None,
        test_mode: bool = False,
        parse_mode: Optional[str] = None,
        skip_updates: bool = False,
        sleep_threshold: float = 60,
        workers: int = 16,
        in_order: bool = False,
        workdir: Union[str, "os.PathLike[str]"] = ".",
        download_dir: Union[None, str, "os.PathLike[str]"] = None,
        plugins: Union[None, str, Dict[str, Any]] = None,
    ):
        self.name, self.folder = name, place(Path(workdir, name)).absolute()
        self.download_dir = place(download_dir).absolute() if download_dir else None
        self.api_id, self.api_hash = api_id, api_hash
        self.bot_token, self.phone_number, self.password, self.session_string = bot_token, phone_number, password, session_string
        self.proxy, self.transport, self.test_mode = proxy, transport, test_mode
        self.parse_mode, self.skip_updates, self.sleep_threshold, self.workers = parse_mode, skip_updates, sleep_threshold, workers
        self.plugins, self.in_order = plugins, in_order
        self._lines: Optional[Lines] = None
        self._engine: Optional[Engine] = None
        self._loop: Optional[asyncio.AbstractEventLoop] = None
        self._own_loop = False
        self._workers: Optional[Workers] = None
        self._placed: Dict[int, Tuple[Handler, int]] = {}
        self._numbers = itertools.count(1)
        self._heard: List[Dict[str, Any]] = []
        self._expected: "Set[Future[Any]]" = set()
        self._ended: "Future[None]" = Future()
        self._starting, self._listening = threading.RLock(), threading.RLock()
        self._stopping = self._plugged = False

    def __repr__(self) -> str:
        return f"<Client {self.name!r}>"

    def _request(self, method: str, params: Dict[str, Any], kind: str = "") -> "Future[Any]":
        if not self._engine:
            self._start(method)
        return self._engine.ask(method, params, lambda result: shaped(result, kind, self), self._account)

    def _run(self, name: str, gives: str, more: Dict[str, Any], /, **params: Any) -> Any:
        return result_of(self._request(name, {**self._styled(params), **more}, gives))

    def _styled(self, params: Dict[str, Any]) -> Dict[str, Any]:
        if not self.parse_mode or params.get("parse_mode", "") is not None or params.get("entities") or params.get("caption_entities"):
            return params
        return {**params, "parse_mode": self.parse_mode}

    def call(self, method: str, /, **params: Any) -> Any:
        return result_of(self._request(method, params))

    def invoke(self, method: str, /, **params: Any) -> Any:
        return result_of(self._request("raw/" + method, params))

    def history(self, chat_id: Union[int, str], limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChatHistory", "Messages", limit, 100, older, chat_id=chat_id, **more)

    def search(self, chat_id: Optional[Union[int, str]] = None, query: str = "", limit: int = 0, **more: Any) -> Pages:
        return self._pages("searchMessages", "Messages", limit, 100, older if chat_id else by_offset("messages"), chat_id=chat_id, query=query, **more)

    def chats(self, limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChats", "Chats", limit, 100, by_offset("chats"), **more)

    def members(self, chat_id: Union[int, str], limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChatMembers", "ChatMembers", limit, 200, by_count, chat_id=chat_id, **more)

    def _pages(self, method: str, kind: str, limit: int, step: int, go_on: Callable[[Any, Dict[str, Any]], Tuple[Any, bool]], /, **params: Any) -> Pages:
        return Pages(lambda **given: self._request(method, given, kind), limit, step, params, go_on)

    def download(self, what: Any, path: Optional[Union[str, "os.PathLike[str]"]] = None, progress: Optional[Progress] = None) -> Any:
        file_id, name = file_in(what)
        target = Path(self.download_dir or "", place(path)) if path else self.download_dir or Path("downloads")
        if not path or target.is_dir() or str(path).endswith(("/", os.sep)):
            target = free_place(target / name)
        target.parent.mkdir(parents=True, exist_ok=True)
        whole = str(target.absolute())
        if not self._engine:
            self._start()
        return result_of(self._engine.ask("downloadFile", {"file_id": file_id, "path": whole, "progress": progress}, lambda _: whole, self._account))

    def stream(self, what: Any, offset: int = 0, limit: int = 0) -> Pieces:
        file_id, _ = file_in(what)

        def ask(offset: int, limit: int) -> "Future[Any]":
            if not self._engine:
                self._start()
            return self._engine.ask("downloadPart", {"file_id": file_id, "offset": offset, "limit": limit}, piece_in, self._account)
        return Pieces(ask, offset, limit)

    def on_update(self, kinds: Union[str, Iterable[str]], filters: Optional[Callable[..., Any]] = None, group: int = 0) -> Actions:
        def make(callback: Optional[Callable[..., Any]], wanted: Any) -> Handler:
            handler = Handler(callback, wanted)
            handler.kinds = (kinds,) if isinstance(kinds, str) else tuple(kinds)
            return handler
        return Actions(self, make, filters, group)

    def add_handler(self, handler: Union[Handler, Callable[..., Any]], group: int = 0) -> Tuple[Handler, int]:
        ready = handler if isinstance(handler, Handler) else MessageHandler(handler)
        with self._listening:
            self._placed[next(self._numbers)] = (ready, group)
        for one in tests.people_in(ready.filters) if ready.filters else ():
            one.clients.add(self)
        self._listen()
        return ready, group

    def remove_handler(self, handler: Union[Handler, Actions, Callable[..., Any]], group: Optional[int] = None) -> None:
        wanted = [one for one, _ in handler.handlers] if isinstance(handler, Actions) else [handler]
        with self._listening:
            gone = [number for number, (one, place) in self._placed.items() if (one in wanted or one.callback in wanted) and group in (None, place)]
            for number in gone:
                del self._placed[number]
        self._listen()

    def _listen(self, again: bool = False) -> None:
        with self._listening:
            if not self._engine:
                return
            wanted = [handler.wish(self, number, group) for number, (handler, group) in self._placed.items() if handler.kinds]
            if wanted == self._heard and not (again and wanted):
                return
            self._heard = wanted
            self._engine.ask("receiveUpdates", {"handlers": wanted, "patience": self.sleep_threshold}, account=self._account).add_done_callback(self._listened)

    def _listened(self, future: "Future[Any]") -> None:
        if future.exception() and self._engine and not self._engine.ending:
            log.error("No updates: %s", future.exception())

    def _take(self, update: Dict[str, Any], numbers: List[int]) -> None:
        kind = next((name for name in update if name != "update_id"), "")
        steps = [(abs(number), number > 0, *self._placed[abs(number)]) for number in numbers if abs(number) in self._placed]
        if steps:
            what, chat = shaped(update[kind], SHAPES.get(kind, ""), self), chat_in(update[kind]) if self._lines else None
            self._deal(what, steps) if chat is None else self._queue(chat, what, steps)

    def _queue(self, chat: int, what: Any, steps: List[Tuple[int, bool, Handler, int]]) -> None:
        asked, usual = [step for step in steps if step[3] == FIRST_NUMBER], [step for step in steps if step[3] != FIRST_NUMBER]
        if not asked:
            return self._lines.add(chat, partial(self._deal, what, usual))
        taken = self._spawn(self._hand_out(what, asked, self._aside))
        if taken:
            self._lines.add(chat, lambda done: taken.add_done_callback(lambda _: done() if taken.cancelled() or taken.exception() or taken.result() else self._deal(what, usual, done)))

    def _deal(self, what: Any, steps: List[Tuple[int, bool, Handler, int]], done: Optional[Callable[[], None]] = None) -> None:
        if not any(not handler.simple for _, _, handler, _ in steps):
            self._workers.add(self._hand_over, what, steps, done)
        else:
            work = self._spawn(self._hand_out(what, steps, self._aside))
            if done and work:
                work.add_done_callback(lambda _: self._loop.call_later(CANCELLED_REST, done) if work.cancelled() else done())

    def _spawn(self, work: Any) -> "Optional[Future[Any]]":
        try:
            future = asyncio.run_coroutine_threadsafe(work, self._loop)
        except RuntimeError:
            return work.close()
        self._tasks.add(future)
        future.add_done_callback(self._tasks.discard)
        return future

    def _hand_over(self, what: Any, steps: List[Tuple[int, bool, Handler, int]], done: Optional[Callable[[], None]] = None) -> None:
        try:
            tests.at_once(self._hand_out(what, steps))
        finally:
            if done:
                done()

    async def _aside(self, function: Callable[..., Any], *given: Any) -> Any:
        future: "Future[Any]" = Future()
        self._workers.add(run_into, future, function, *given)
        return await asyncio.wrap_future(future)

    async def _hand_out(self, what: Any, steps: List[Tuple[int, bool, Handler, int]], aside: tests.Aside = None) -> bool:
        done = None
        for number, sure, handler, group in steps:
            if done == group:
                continue
            try:
                if not (sure or await handler.filters.fits(what, aside)):
                    log.debug("The filters of %s do not fit.", handler)
                    continue
            except Exception as problem:
                await self._failed(problem, what, aside)
                continue
            try:
                await self._run_one(number, handler, what, aside)
            except ContinuePropagation:
                continue
            except StopPropagation:
                return True
            except Exception as problem:
                await self._failed(problem, what, aside)
            if not isinstance(handler, LifeHandler):
                done = group
        return False

    async def _run_one(self, number: int, handler: Handler, what: Any, aside: tests.Aside) -> None:
        log.debug("%s is called.", handler)
        if not handler.callback:
            self._engine.ask("runHandler", {"handler": number, "update": what.to_dict()}, account=self._account)
        elif handler.waits:
            await handler.callback(*handler.given(self, what))
        elif aside:
            await aside(handler.callback, *handler.given(self, what))
        else:
            handler.callback(*handler.given(self, what))

    async def _failed(self, problem: Exception, what: Any = None, aside: tests.Aside = None) -> None:
        for handler, _ in sorted(self._placed.values(), key=lambda placed: placed[1]):
            if not isinstance(handler, ErrorHandler) or not isinstance(problem, handler.exceptions):
                continue
            try:
                if handler.filters and (what is None or not await handler.filters.fits(what, aside)):
                    continue
                return await self._run_one(0, handler, (problem, what), aside)
            except ContinuePropagation:
                continue
            except StopPropagation:
                return
            except Exception:
                log.exception("An error handler has failed.")
        log.error("A handler has failed.", exc_info=problem)

    def _problem(self, problem: ApiError) -> None:
        if not any(isinstance(handler, ErrorHandler) for handler, _ in self._placed.values()):
            return log.warning("%s", problem)
        self._spawn(self._failed(problem, None, self._aside))

    def _live(self, kind: type) -> "Future[Any]":
        steps = [(number, True, *placed) for number, placed in self._placed.items() if type(placed[0]) is kind]
        if loop_here() or any(not handler.simple for _, _, handler, _ in steps):
            work = self._hand_out(None, steps, self._aside)
            here = loop_here()
            loop = self._loop if self._loop.is_running() else here
            if not loop:
                asyncio.run(work)
                return finished()
            future = asyncio.run_coroutine_threadsafe(work, loop)
            return future if here else finished(result_of(future))
        else:
            self._hand_over(None, steps)
        return finished()

    def listen(self, filters: Optional[Callable[..., Any]] = None, timeout: Optional[float] = None, kind: str = "message") -> Any:
        if not self._engine:
            self._start()
        return self._wait(self._expect(filters, kind), timeout)

    def ask(self, chat_id: Union[int, str], text: str, filters: Optional[Callable[..., Any]] = None, timeout: Optional[float] = None, *, parse_mode: Optional[str] = None, **more: Any) -> Any:
        if not self._engine:
            self._start()
        here = tests.chat(chat_id)
        wanted = here if "me" in here.who or self.me.id in here.who else here & tests.incoming
        question: "Future[Optional[int]]" = Future()
        future = self._expect(wanted & filters if filters else wanted, "message", question)

        def sent(sending: "Future[Any]") -> None:
            if sending.exception():
                settle(future, problem=sending.exception())
                return
            if sending.result().chat.id not in here.who:
                here.add(sending.result().chat.id)
            settle(question, sending.result().message_id)
        self._request("sendMessage", self._styled({"chat_id": chat_id, "text": text, "parse_mode": parse_mode, **more}), "Message").add_done_callback(sent)
        return self._wait(future, timeout)

    def _expect(self, filters: Optional[Callable[..., Any]], kind: str, question: "Optional[Future[Optional[int]]]" = None) -> "Future[Any]":
        future: "Future[Any]" = Future()

        def answer(what: Any) -> None:
            if not settle(future, what):
                raise ContinuePropagation
            raise StopPropagation

        async def answer_to(what: Any) -> None:
            number = await asyncio.wrap_future(question)
            if number is None or what.message_id <= number:
                raise ContinuePropagation
            answer(what)
        event = vars(Handlers)["on_" + kind]
        handler = event.handler(answer_to if question else answer, filters)
        self._expected.add(future)
        if question:
            future.add_done_callback(lambda _: settle(question))
        future.add_done_callback(lambda _: (self._expected.discard(future), self.remove_handler(handler)))
        self.add_handler(handler, FIRST_NUMBER)
        return future

    def _wait(self, future: "Future[Any]", timeout: Optional[float]) -> Any:
        if timeout is not None:
            late = lambda: settle(future, problem=TimeoutError(f"There was no answer within {timeout} seconds."))
            self._loop.call_soon_threadsafe(self._loop.call_later, timeout, late)
        if loop_here():
            return asyncio.wrap_future(future)
        workers = self._workers
        workers.change(1)
        try:
            return result_of(future)
        finally:
            settle(future)
            workers.change(-1)

    def start(self) -> Any:
        return result_of(after(self._start(), self))

    def _start(self, first: str = "") -> "Future[Any]":
        with self._starting:
            if self._engine:
                return finished()
            self.folder.mkdir(mode=0o700, parents=True, exist_ok=True)
            hidden = self.folder / ".gitignore"
            if not hidden.exists():
                hidden.write_text("*\n")
            if self.plugins and not self._plugged:
                for handler, group in plugins(self.plugins):
                    self.add_handler(handler, group)
                self._plugged = True
            self._ended, self._heard, self._tasks, self._account = Future(), [], set(), None
            self._workers, self._lines = Workers(self.workers), Lines() if self.in_order else None
            self._loop = loop_here()
            self._own_loop = not self._loop
            if self._own_loop:
                self._loop = asyncio.new_event_loop()
                threading.Thread(target=self._loop.run_forever, daemon=True).start()
            engine = Engine(self.folder, self._keys(), self.sleep_threshold, self._take, self._problem, lambda: self._listen(True))
            try:
                self._enter(engine, first)
            except BaseException:
                engine.stop()
                self._close()
                raise
            engine.loop = self._loop
            self._engine = engine
            atexit.register(self._stop)
            if self.skip_updates:
                engine.ask("getUpdates", {"offset": -1, "limit": 1, "timeout": 0}, self._forget, self._account).result()
            self._listen()
        return self._live(StartHandler)

    def _forget(self, waiting: List[Dict[str, Any]]) -> None:
        if waiting:
            self._engine.ask("getUpdates", {"offset": waiting[-1]["update_id"] + 1, "timeout": 0}, account=self._account)

    def _keys(self) -> Dict[str, str]:
        given = {"API_ID": self.api_id or os.environ.get("API_ID"), "API_HASH": self.api_hash or os.environ.get("API_HASH")}
        settings = self.folder / ".env"
        there = settings.read_text() if settings.exists() else ""
        missing = [name for name, value in given.items() if not self.session_string and not value and not re.search(rf"^\s*{name}\s*=\s*\S", there, re.M)]
        if missing:
            print(f"Get your own api_id and api_hash at {KEYS_FROM} under \"API development tools\".")
            typed = {"API_ID": lambda: asked("api_id: ", r"\d+"), "API_HASH": lambda: asked("api_hash: ", r"[0-9a-fA-F]{32}")}
            lines = "".join(f"{name}={typed[name]()}\n" for name in missing)
            with open(os.open(settings, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600), "w") as file:
                file.write(("" if not there or there.endswith("\n") else "\n") + lines)
        return {name: str(value) for name, value in given.items() if value}

    def _enter(self, engine: Engine, first: str) -> None:
        ask = lambda method, **params: engine.ask(method, params, account=self._account).result()
        accounts = ask("admin/getAccounts")["accounts"]
        if accounts and not self.session_string:
            self._account = accounts[0]["id"]
            if self._way():
                ask("setProxy", **self._way())
            try:
                self.me = shaped(self._found(ask, accounts[0], first), "User", self)
                return
            except ApiError as problem:
                if problem.code != 401:
                    raise
                print(problem)
                self._account = None
        state = self._log_in(ask)
        self.me = shaped(state["user"], "User", self)
        self._account = self.me.id
        if state["login"]:
            print(f"Logged in as {self.me.full_name}.")
        elif self._way():
            ask("setProxy", **self._way())
            self.me = shaped(self._found(ask, state["user"], first), "User", self)

    def _found(self, ask: Callable[..., Any], known: Dict[str, Any], first: str) -> Dict[str, Any]:
        try:
            return ask("getMe")
        except ApiError as problem:
            if problem.proxy_refused and first in PROXY_METHODS:
                return known
            if problem.proxy_refused and not self.proxy:
                log.error("This proxy was saved by an earlier start. delete_proxy() removes it, set_proxy() saves another one.")
            if problem.proxy_refused or problem.code == 401:
                raise
            log.warning("There is no connection to Telegram yet. The program goes on trying. %s", problem)
            return known

    def _way(self) -> Dict[str, Any]:
        return {name: value for name, value in (("proxy", self.proxy), ("transport", self.transport)) if value}

    def _log_in(self, ask: Callable[..., Any]) -> Dict[str, Any]:
        about = {**self._way(), **({"test_mode": True} if self.test_mode else {})}
        if self.session_string:
            state = ask("login", session=self.session_string, **about)
        elif self.bot_token:
            state = ask("login", bot_token=self.bot_token, **about)
        else:
            state = self._begin(ask, about)
        tried = False
        while state["state"] != "ready":
            step = state["state"]
            if step == "password" and self.password and not tried:
                answer, tried = self.password, True
            elif step == "password":
                answer = secret(f"Two-step password{' (hint: ' + state['hint'] + ')' if state.get('hint') else ''}: ")
            else:
                answer = asked("Code: ", r"[\d -]+").replace(" ", "").replace("-", "")
            try:
                state = ask("login", login=state["login"], **{step: answer})
                if state["state"] == step == "code":
                    show_way(state)
            except ApiError as problem:
                if "expired" in str(problem):
                    raise
                print(problem)
        return state

    def _begin(self, ask: Callable[..., Any], about: Dict[str, Any]) -> Dict[str, Any]:
        while True:
            who = self.phone_number or asked("Phone number with country code, for example +15551234567, or the token of a bot: ", r"[+\d ()-]+|\d+:[\w-]+")
            try:
                state = ask("login", **{"bot_token" if ":" in who else "phone_number": who}, **about)
                show_way(state)
                return state
            except ApiError as problem:
                if "API_ID" in str(problem):
                    raise ApiError(f"api_id and api_hash do not belong together. Look at {KEYS_FROM}. If you typed them here, delete {self.folder / '.env'} and start again.") from None
                if self.phone_number or not re.search("phone number is wrong|bot token", str(problem)):
                    raise
                print(problem)

    def stop(self) -> Any:
        if not loop_here():
            return self._stop()
        future: "Future[Any]" = Future()
        threading.Thread(target=run_into, args=(future, self._stop)).start()
        return result_of(future)

    def _stop(self) -> None:
        with self._starting:
            if not self._engine or self._stopping:
                return
            self._stopping = True
        try:
            self._live(StopHandler).result()
        finally:
            with self._starting:
                atexit.unregister(self._stop)
                self._engine.stop()
                self._engine, self._stopping = None, False
                self._close()

    def _close(self) -> None:
        for future in list(self._expected):
            settle(future, problem=ApiError("The client has stopped."))
        left = self._lines.end() if self._lines else 0
        if left:
            log.warning("%d messages were still waiting for their turn and are not handled.", left)
        self._workers.end()
        if self._own_loop:
            with suppress(NotYet):
                asyncio.run_coroutine_threadsafe(self._end_tasks(), self._loop).result(LAST_REST)
            self._loop.call_soon_threadsafe(self._loop.stop)
        settle(self._ended)

    async def _end_tasks(self) -> None:
        tasks = asyncio.all_tasks() - {asyncio.current_task()}
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)

    def idle(self) -> Any:
        ended = self._ended
        if loop_here():
            return result_of(ended)
        while not ended.done():
            time.sleep(0.2)

    def run(self, main: Any = None) -> Any:
        end = self._ended_by_signal()
        try:
            if main is not None:
                return asyncio.run(self._run_main(main))
            self._start()
            log.info("Waiting for messages. Ctrl+C ends the program.")
            self.idle()
        except KeyboardInterrupt:
            pass
        finally:
            self._stop()
            while self._engine:
                time.sleep(0.05)
            end()

    async def _run_main(self, main: Any) -> Any:
        async with self:
            result = main() if callable(main) else main
            return await result if inspect.isawaitable(result) else result

    def _ended_by_signal(self) -> Callable[[], None]:
        if threading.current_thread() is not threading.main_thread():
            return lambda: None

        def end(*_: Any) -> None:
            raise KeyboardInterrupt
        old = signal.signal(signal.SIGTERM, end)
        return lambda: signal.signal(signal.SIGTERM, old) and None

    def __enter__(self) -> "Client":
        self._start()
        return self

    def __exit__(self, *_: Any) -> None:
        self._stop()

    async def __aenter__(self) -> "Client":
        return await self.start()

    async def __aexit__(self, *_: Any) -> None:
        await self.stop()


events.Client = Client


def asked(question: str, pattern: str) -> str:
    while True:
        try:
            answer = input(question).strip()
        except EOFError:
            raise ApiError("The login needs answers. Run the program once in a terminal.") from None
        if re.fullmatch(pattern, answer):
            return answer


def secret(question: str) -> str:
    return getpass.getpass(question) if sys.stdin.isatty() else asked(question, r".+")


def show_way(state: Dict[str, Any]) -> None:
    ways = {"app": "in your Telegram app", "sms": "by SMS", "call": "by a phone call", "emailcode": "by email"}
    if state["state"] == "code":
        print(f"Telegram has sent you a code {ways.get(state.get('sent_by'), '')}".rstrip() + ".")


def file_in(what: Any) -> Tuple[str, str]:
    if isinstance(what, str):
        return what, "file"
    for kind in WITH_FILES:
        file = what.get(kind) if kind in what else None
        if file:
            file = file[-1] if isinstance(file, list) else file
            stamp = time.strftime("%Y-%m-%d_%H-%M-%S", time.localtime(what.get("date") or None))
            return file.file_id, clean_name(file.get("file_name")) or f"{kind}_{stamp}.{ENDINGS.get(kind, 'bin')}"
    if "file_id" in what:
        return what.file_id, clean_name(what.get("file_name")) or "file"
    raise ApiError("There is no file in this message.")


def clean_name(name: Optional[str]) -> str:
    return re.sub(r'[\x00-\x1f<>:"|?*]', "_", (name or "").replace("\\", "/").split("/")[-1]).lstrip(".").strip()[:200]


def free_place(path: Path) -> Path:
    number, found = 1, path
    while found.exists():
        found = path.with_name(f"{path.stem} ({number}){path.suffix}")
        number += 1
    return found


def compose(clients: List[Client]) -> None:
    try:
        for client in clients:
            client._start()
        while any(client._engine for client in clients):
            time.sleep(0.2)
    except KeyboardInterrupt:
        pass
    finally:
        for client in clients:
            client._stop()
