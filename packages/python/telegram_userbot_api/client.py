# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import atexit
import getpass
import inspect
import logging
import os
import re
import signal
import sys
import threading
import time
from concurrent.futures import Future
from concurrent.futures import TimeoutError as NotYet
from pathlib import Path
from queue import SimpleQueue
from typing import Any, Callable, Dict, List, Optional, Tuple, Union

from .engine import ApiError, Engine
from .methods import Methods
from .objects import shaped
from .types import DeletedMessages, Message, User

NEW, EDITED, DELETED = ("message", "channel_post"), ("edited_message", "edited_channel_post"), ("deleted_messages",)
ENDINGS = {"photo": "jpg", "video": "mp4", "animation": "mp4", "video_note": "mp4", "audio": "mp3", "voice": "ogg", "sticker": "webp"}
WITH_FILES = ("document", "photo", "video", "animation", "audio", "voice", "video_note", "sticker")
WHERE = "https://my.telegram.org"
log = logging.getLogger("telegram_userbot_api")


def loop_here() -> Optional[asyncio.AbstractEventLoop]:
    try:
        return asyncio.get_running_loop()
    except RuntimeError:
        return None


def result_of(future: "Future[Any]") -> Any:
    if loop_here():
        return asyncio.wrap_future(future)
    while True:
        try:
            return future.result(1)
        except NotYet:
            if future.done():
                return future.result()


def finished(value: Any) -> Any:
    future: "Future[Any]" = Future()
    future.set_result(value)
    return result_of(future)


def wants(handler: Callable[..., Any]) -> int:
    try:
        kinds = (inspect.Parameter.POSITIONAL_ONLY, inspect.Parameter.POSITIONAL_OR_KEYWORD)
        return min(sum(p.kind in kinds and p.default is p.empty for p in inspect.signature(handler).parameters.values()), 2)
    except (TypeError, ValueError):
        return 1


class Workers:
    def __init__(self, most: int):
        self.jobs: "SimpleQueue[Any]" = SimpleQueue()
        self.most, self.count = most, 0

    def add(self, *job: Any) -> None:
        self.jobs.put(job)
        if self.count < self.most:
            self.count += 1
            threading.Thread(target=self._work, name="handler", daemon=True).start()

    def _work(self) -> None:
        for handler, *given in iter(self.jobs.get, None):
            try:
                handler(*given)
            except Exception:
                log.exception("A handler has failed")

    def end(self) -> None:
        for _ in range(self.count):
            self.jobs.put(None)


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


class Client(Methods):
    me: User

    def __init__(
        self,
        name: str = "my_account",
        api_id: Optional[Union[int, str]] = None,
        api_hash: Optional[str] = None,
        *,
        phone_number: Optional[str] = None,
        password: Optional[str] = None,
        session_string: Optional[str] = None,
        parse_mode: Optional[str] = None,
        skip_updates: bool = False,
        sleep_threshold: float = 60,
        workers: int = 16,
        workdir: Union[str, "os.PathLike[str]"] = ".",
    ):
        self.name, self.folder = name, Path(workdir, name).absolute()
        self.api_id, self.api_hash = api_id, api_hash
        self.phone_number, self.password, self.session_string = phone_number, password, session_string
        self.parse_mode, self.skip_updates, self.sleep_threshold, self.workers = parse_mode, skip_updates, sleep_threshold, workers
        self._engine: Optional[Engine] = None
        self._loop: Optional[asyncio.AbstractEventLoop] = None
        self._own_loop = False
        self._workers: Optional[Workers] = None
        self._handlers: List[Tuple[Tuple[str, ...], Optional[Callable[[Any], Any]], Callable[..., Any], int]] = []
        self._heard: set = set()
        self._ended: "Future[None]" = Future()
        self._starting = threading.RLock()

    def __repr__(self) -> str:
        return f"<Client {self.name!r}>"

    def _ask(self, method: str, params: Dict[str, Any], kind: str = "") -> "Future[Any]":
        if not self._engine:
            self._start()
        return self._engine.ask(method, params, lambda result: shaped(result, kind, self), self._account)

    def _run(self, name: str, gives: str, more: Dict[str, Any], **params: Any) -> Any:
        if self.parse_mode and "parse_mode" in params and params["parse_mode"] is None and not (params.get("entities") or params.get("caption_entities")):
            params["parse_mode"] = self.parse_mode
        return result_of(self._ask(name, {**params, **more}, gives))

    def call(self, method: str, /, **params: Any) -> Any:
        return result_of(self._ask(method, params))

    def invoke(self, method: str, /, **params: Any) -> Any:
        return result_of(self._ask("raw/" + method, params))

    def history(self, chat_id: Union[int, str], limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChatHistory", "Messages", limit, 100, older, chat_id=chat_id, **more)

    def search(self, chat_id: Optional[Union[int, str]] = None, query: str = "", limit: int = 0, **more: Any) -> Pages:
        return self._pages("searchMessages", "Messages", limit, 100, older if chat_id else by_offset("messages"), chat_id=chat_id, query=query, **more)

    def chats(self, limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChats", "Chats", limit, 100, by_offset("chats"), **more)

    def members(self, chat_id: Union[int, str], limit: int = 0, **more: Any) -> Pages:
        return self._pages("getChatMembers", "ChatMembers", limit, 200, by_count, chat_id=chat_id, **more)

    def _pages(self, method: str, kind: str, limit: int, step: int, go_on: Callable[[Any, Dict[str, Any]], Tuple[Any, bool]], **params: Any) -> Pages:
        return Pages(lambda **given: self._ask(method, given, kind), limit, step, params, go_on)

    def download(self, what: Any, path: Optional[Union[str, "os.PathLike[str]"]] = None) -> Any:
        file_id, name = file_in(what)
        target = Path(path or "downloads")
        if not path or target.is_dir() or str(path).endswith(("/", os.sep)):
            target = free_place(target / name)
        target.parent.mkdir(parents=True, exist_ok=True)
        whole = str(target.absolute())
        if not self._engine:
            self._start()
        return result_of(self._engine.ask("downloadFile", {"file_id": file_id, "path": whole}, lambda _: whole, self._account))

    def on_message(self, test: Optional[Callable[[Message], Any]] = None) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
        return self.on_update(NEW, test)

    def on_edited_message(self, test: Optional[Callable[[Message], Any]] = None) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
        return self.on_update(EDITED, test)

    def on_deleted_messages(self, test: Optional[Callable[[DeletedMessages], Any]] = None) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
        return self.on_update(DELETED, test)

    def on_update(self, kinds: Union[str, Tuple[str, ...]], test: Optional[Callable[[Any], Any]] = None) -> Callable[[Callable[..., Any]], Callable[..., Any]]:
        if callable(test) and wants(test) == 0:
            raise TypeError("a filter must take the message")

        def add(handler: Callable[..., Any]) -> Callable[..., Any]:
            self.add_handler(handler, test, kinds)
            return handler
        return add

    def add_handler(self, handler: Callable[..., Any], test: Optional[Callable[[Any], Any]] = None, kinds: Union[str, Tuple[str, ...]] = NEW) -> None:
        self._handlers.append(((kinds,) if isinstance(kinds, str) else tuple(kinds), test, handler, wants(handler)))
        if self._engine:
            self._listen()

    def _listen(self, again: bool = False) -> None:
        wanted = {kind for kinds, *_ in self._handlers for kind in kinds}
        if wanted and (again or wanted != self._heard):
            self._heard = wanted
            self._engine.ask("receiveUpdates", {"allowed_updates": sorted(wanted)}, account=self._account).add_done_callback(self._listening)

    def _listening(self, future: "Future[Any]") -> None:
        if future.exception() and not self._engine.ending:
            log.error("No updates: %s", future.exception())

    def _take(self, update: Dict[str, Any]) -> None:
        kind = next((name for name in update if name != "update_id"), "")
        shape = "DeletedMessages" if kind in DELETED else "Message" if kind in NEW + EDITED else ""
        what = shaped(update[kind], shape, self)
        self._loop.call_soon_threadsafe(self._hand_over, kind, what)

    def _hand_over(self, kind: str, what: Any) -> None:
        for kinds, test, handler, count in self._handlers:
            try:
                if kind not in kinds or test and not test(what):
                    continue
            except Exception:
                log.exception("A filter has failed")
                continue
            given = (self, what)[2 - count:]
            if inspect.iscoroutinefunction(handler):
                work = self._loop.create_task(handler(*given))
                self._tasks.add(work)
                work.add_done_callback(self._handled)
            else:
                self._workers.add(handler, *given)
            return

    def _handled(self, work: Any) -> None:
        self._tasks.discard(work)
        problem = None if work.cancelled() else work.exception()
        if problem:
            log.error("A handler has failed", exc_info=problem)

    def start(self) -> Any:
        self._start()
        return finished(self)

    def _start(self) -> None:
        with self._starting:
            if self._engine:
                return
            self.folder.mkdir(mode=0o700, parents=True, exist_ok=True)
            hidden = self.folder / ".gitignore"
            if not hidden.exists():
                hidden.write_text("*\n")
            self._ended, self._heard, self._tasks, self._account = Future(), set(), set(), None
            self._workers = Workers(self.workers)
            self._loop = loop_here()
            self._own_loop = not self._loop
            if self._own_loop:
                self._loop = asyncio.new_event_loop()
                threading.Thread(target=self._loop.run_forever, daemon=True).start()
            engine = Engine(self.folder, self._keys(), self.sleep_threshold, self._take, lambda: self._listen(True))
            try:
                self._enter(engine)
            except BaseException:
                engine.stop()
                self._close()
                raise
            self._engine = engine
            atexit.register(self._stop)
            if self.skip_updates:
                engine.ask("getUpdates", {"offset": -1, "limit": 1, "timeout": 0}, self._forget, self._account).result()
            self._listen()

    def _forget(self, waiting: List[Dict[str, Any]]) -> None:
        if waiting:
            self._engine.ask("getUpdates", {"offset": waiting[-1]["update_id"] + 1, "timeout": 0}, account=self._account)

    def _keys(self) -> Dict[str, str]:
        given = {"API_ID": self.api_id or os.environ.get("API_ID"), "API_HASH": self.api_hash or os.environ.get("API_HASH")}
        settings = self.folder / ".env"
        there = settings.read_text() if settings.exists() else ""
        missing = [name for name, value in given.items() if not value and not re.search(rf"^\s*{name}\s*=\s*\S", there, re.M)]
        if missing:
            print(f"Get your own api_id and api_hash at {WHERE} under \"API development tools\"")
            typed = {"API_ID": lambda: asked("api_id: ", r"\d+"), "API_HASH": lambda: asked("api_hash: ", r"[0-9a-fA-F]{32}")}
            lines = "".join(f"{name}={typed[name]()}\n" for name in missing)
            with open(os.open(settings, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600), "w") as file:
                file.write(("" if not there or there.endswith("\n") else "\n") + lines)
        return {name: str(value) for name, value in given.items() if value}

    def _enter(self, engine: Engine) -> None:
        ask = lambda method, **params: engine.ask(method, params, account=self._account).result()
        accounts = ask("admin/getAccounts")["accounts"]
        if accounts:
            self._account = accounts[0]["id"]
            try:
                self.me = shaped(ask("getMe"), "User", self)
                return
            except ApiError as problem:
                if problem.code != 401:
                    self.me = shaped(accounts[0], "User", self)
                    return
                print(problem)
                self._account = None
        self.me = shaped(self._log_in(ask), "User", self)
        self._account = self.me.id
        print(f"Logged in as {self.me.full_name}")

    def _log_in(self, ask: Callable[..., Any]) -> Dict[str, Any]:
        if self.session_string:
            state = ask("login", session=self.session_string)
        else:
            state = self._begin(ask)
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
        return state["user"]

    def _begin(self, ask: Callable[..., Any]) -> Dict[str, Any]:
        phone = self.phone_number
        while True:
            try:
                state = ask("login", phone_number=phone or asked("Phone number with country code, for example +15551234567: ", r"[+\d ()-]+"))
                show_way(state)
                return state
            except ApiError as problem:
                if "API_ID" in str(problem):
                    raise ApiError(f"api_id and api_hash do not belong together, look at {WHERE}. If you typed them here, delete {self.folder / '.env'} and start again") from None
                if self.phone_number or "phone number is wrong" not in str(problem):
                    raise
                print(problem)

    def stop(self) -> Any:
        self._stop()
        return finished(None)

    def _stop(self) -> None:
        with self._starting:
            engine, self._engine = self._engine, None
            if engine:
                atexit.unregister(self._stop)
                engine.stop()
                self._close()

    def _close(self) -> None:
        self._workers.end()
        if self._own_loop:
            self._loop.call_soon_threadsafe(self._loop.stop)
        if not self._ended.done():
            self._ended.set_result(None)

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
            log.info("Waiting for messages, Ctrl+C ends the program")
            self.idle()
        except KeyboardInterrupt:
            pass
        finally:
            self._stop()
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
        self._start()
        return self

    async def __aexit__(self, *_: Any) -> None:
        self._stop()


def asked(question: str, pattern: str) -> str:
    while True:
        try:
            answer = input(question).strip()
        except EOFError:
            raise ApiError("the login needs answers: run the program once in a terminal") from None
        if re.fullmatch(pattern, answer):
            return answer


def secret(question: str) -> str:
    return getpass.getpass(question) if sys.stdin.isatty() else asked(question, r".+")


def show_way(state: Dict[str, Any]) -> None:
    ways = {"app": "in your Telegram app", "sms": "by SMS", "call": "by a phone call", "emailcode": "by email"}
    if state["state"] == "code":
        print(f"Telegram has sent you a code {ways.get(state.get('sent_by'), '')}".rstrip())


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
    raise ApiError("there is no file in this message")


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
