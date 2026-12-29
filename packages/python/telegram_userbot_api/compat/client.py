# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import functools
import getpass
import inspect
import logging
import os
import platform
import signal
import sys
import warnings
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any, Dict, List as Listing, Optional

from . import calls, enums, errors, raw, types
from .calls import both
from .dispatcher import Dispatcher, decorators
from .link import Engine, Names, usual_folder
from .objects import chat
from .special import Special

log = logging.getLogger(__name__)
TRANSPORTS = {
    "TCPAbridged": "abridged", "TCPAbridgedO": "obfuscated_abridged", "TCPFull": "full", "TCPIntermediate": "intermediate", "TCPIntermediateO": "obfuscated_intermediate", "TCPIntermediatePadded": "padded",
    "TCPIntermediatePaddedO": "obfuscated_padded",
}
FULL = "too many logins are open"


class StopTransmission(Exception):
    pass


def usual_loop() -> asyncio.AbstractEventLoop:
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", DeprecationWarning)
            return asyncio.get_event_loop()
    except RuntimeError:
        loop = asyncio.new_event_loop()
        asyncio.set_event_loop(loop)
        return loop


def proxy_of(given: Any) -> Any:
    if given is None or isinstance(given, (str, list)):
        return given
    about = given if isinstance(given, dict) else vars(given)
    return {name: value for name, value in about.items() if value is not None}


class Storage:
    def __init__(self, client: "Client") -> None:
        self.client = client

    async def save(self) -> None:
        pass

    async def user_id(self, *_: Any) -> Any:
        return self.client.me.id if self.client.me else self.client.account

    async def is_bot(self, *_: Any) -> bool:
        return self.client._is_bot

    async def test_mode(self, *_: Any) -> bool:
        return self.client.test_mode

    async def api_id(self, *_: Any) -> Any:
        return self.client.api_id


class Client(Special):
    APP_VERSION = "Telegram Userbot API"
    DEVICE_MODEL = f"{platform.python_implementation()} {platform.python_version()}"
    SYSTEM_VERSION = f"{platform.system()} {platform.release()}"
    LANG_PACK, LANG_CODE, SYSTEM_LANG_CODE = "", "en", "en"
    PARENT_DIR = Path(sys.argv[0]).absolute().parent
    WORKDIR = PARENT_DIR
    DEFAULT_DOWNLOAD_DIR = "downloads/"
    WORKERS = 8

    locals().update(calls.of_client())
    locals().update(decorators())

    def __init__(
        self, name: str, api_id: Any = None, api_hash: Optional[str] = None, app_version: str = APP_VERSION, device_model: str = DEVICE_MODEL, system_version: str = SYSTEM_VERSION, lang_pack: str = LANG_PACK,
        lang_code: str = LANG_CODE, system_lang_code: str = SYSTEM_LANG_CODE, ipv6: bool = False, proxy: Any = None, test_mode: bool = False, bot_token: Optional[str] = None, session_string: Optional[str] = None,
        in_memory: Optional[bool] = None, phone_number: Optional[str] = None, phone_code: Optional[str] = None, password: Optional[str] = None, workers: int = WORKERS, workdir: Any = None, plugins: Any = None,
        parse_mode: Any = enums.ParseMode.DEFAULT, no_updates: Optional[bool] = None, skip_updates: bool = True, takeout: Optional[bool] = None, retries: int = 10, timeout: float = 15, sleep_threshold: float = 0,
        retry_delay: float = 1, hide_password: bool = False, max_concurrent_transmissions: int = 1, max_message_cache_size: int = 1000, max_topic_cache_size: int = 1000, max_sticker_set_name_cache_size: int = 1000,
        storage_engine: Any = None, client_platform: Any = None, link_preview_options: Any = None, fetch_replies: bool = True, fetch_topics: bool = True, fetch_stories: bool = True, fetch_stickers: bool = True,
        init_connection_params: Any = None, connection_factory: Any = None, protocol_factory: Any = None, *, transport: Optional[str] = None, folder: Any = None,
    ) -> None:
        self.name, self.api_id, self.api_hash = str(name), int(api_id) if api_id else None, api_hash
        self.app_version, self.device_model, self.system_version = app_version, device_model, system_version
        self.lang_pack, self.lang_code, self.system_lang_code = lang_pack.lower(), lang_code.lower(), system_lang_code.lower()
        self.ipv6, self.proxy, self.test_mode, self.bot_token, self.session_string, self.in_memory = ipv6, proxy, test_mode, bot_token, session_string, in_memory
        self.phone_number, self.phone_code, self.password, self.hide_password = phone_number, phone_code, password, hide_password
        self.workers, self.workdir, self.plugins, self.parse_mode = workers, Path(workdir or self.WORKDIR), plugins, parse_mode
        self.no_updates, self.skip_updates, self.takeout = no_updates, skip_updates, takeout
        self.retries, self.timeout, self.sleep_threshold, self.retry_delay = retries, timeout, sleep_threshold, retry_delay
        self.max_concurrent_transmissions, self.max_message_cache_size, self.max_topic_cache_size = max_concurrent_transmissions, max_message_cache_size, max_topic_cache_size
        self.max_sticker_set_name_cache_size = max_sticker_set_name_cache_size
        self.client_platform, self.link_preview_options = client_platform or enums.ClientPlatform.OTHER, link_preview_options
        self.fetch_replies, self.fetch_topics, self.fetch_stories, self.fetch_stickers = fetch_replies, fetch_topics, fetch_stories, fetch_stickers
        self.init_connection_params, self.connection_factory, self.protocol_factory = init_connection_params, connection_factory, protocol_factory
        self.transport = transport or TRANSPORTS.get(getattr(protocol_factory, "__name__", str(protocol_factory or "")))
        self.folder = Path(folder).absolute() if folder else usual_folder() if workdir is None or os.environ.get("USERBOT_API_FOLDER") else Path(workdir).absolute() / "telegram_userbot_api"
        self.executor = ThreadPoolExecutor(max(workers, 1), thread_name_prefix="Handler")
        self.dispatcher = Dispatcher(self)
        self.engine: Any = None
        self.account: Optional[int] = None
        self.me: Any = None
        self.is_connected = self.is_initialized = None
        self.start_handler = self.stop_handler = self.connect_handler = self.disconnect_handler = None
        self.storage, self.session, self.media_sessions, self.sessions = Storage(self), None, {}, {}
        self.names = Names(self.folder, f"{self.workdir}/{self.name}")
        self._is_bot = bool(bot_token)
        self._loop: Any = None
        self._tasks: set = set()

    def __enter__(self) -> "Client":
        return self.start()

    def __exit__(self, *_: Any) -> None:
        if self.is_connected:
            self.stop()

    async def __aenter__(self) -> "Client":
        return await self.start()

    async def __aexit__(self, *_: Any) -> None:
        if self.is_connected:
            await self.stop()

    @property
    def loop(self) -> asyncio.AbstractEventLoop:
        try:
            self._loop = asyncio.get_running_loop()
        except RuntimeError:
            if self._loop is None or self._loop.is_closed():
                self._loop = usual_loop()
        return self._loop

    def background(self, work: Any) -> None:
        task = self.loop.create_task(work)
        self._tasks.add(task)
        task.add_done_callback(self._tasks.discard)

    async def request(self, method: str, params: Optional[Dict[str, Any]] = None) -> Any:
        if self.engine is None:
            raise ConnectionError("Client has not been started yet")
        while True:
            try:
                return await self.engine.ask(method, params or {}, self.account)
            except errors.Flood as wait:
                if not isinstance(wait.value, int) or wait.value > self.sleep_threshold:
                    raise
                log.warning("[%s] Waiting for %s seconds before continuing (required by %s)", self.name, wait.value, method)
                await asyncio.sleep(wait.value)

    @both
    async def run_method(self, method: str, params: Dict[str, Any], kind: str = "", path: str = "", names: Optional[Dict[str, str]] = None) -> Any:
        writer = calls.Writer(self)
        try:
            answer = await self.request(method, calls.written(self, params, writer, names))
        finally:
            writer.clean()
        found = calls.found_in(answer, path)
        return calls.result(kind, found, self) if kind else found

    def _keys(self) -> Dict[str, str]:
        given = {"API_ID": str(self.api_id or ""), "API_HASH": self.api_hash or ""}
        return {name: value for name, value in given.items() if value}

    def _problem(self, line: Dict[str, Any]) -> None:
        log.error("[%s] %s", self.name, line.get("description", line))

    async def _login(self, given: Dict[str, Any]) -> Dict[str, Any]:
        about = {**given, **({"test_mode": True} if self.test_mode else {})}
        if "login" not in given:
            about.update({name: value for name, value in (("api_id", self.api_id), ("api_hash", self.api_hash), ("proxy", proxy_of(self.proxy)), ("transport", self.transport)) if value})
        while True:
            try:
                return await self.engine.ask("login", about)
            except errors.RPCError as problem:
                if FULL not in str(problem):
                    raise
                await asyncio.sleep(0.5)

    async def _entered(self, answer: Dict[str, Any]) -> Any:
        user = answer["user"]
        self.account, self._is_bot = user["id"], bool(user.get("is_bot"))
        self.names.write(self.name, user["id"], self._is_bot)
        return types.User._of(user, self)

    async def _is_known(self) -> bool:
        if self.bot_token:
            await self._entered(await self._login({"bot_token": self.bot_token}))
        else:
            self.account, self._is_bot = self.names.read()
            if self.account is None and self.session_string:
                await self._entered(await self._login({"session": self.session_string}))
        if self.account is None:
            return False
        if (self.proxy or self.transport) and self.account:
            await self.request("setProxy", {name: value for name, value in (("proxy", proxy_of(self.proxy)), ("transport", self.transport)) if value})
        try:
            self.me = await self.get_me()
        except errors.Unauthorized:
            self.account = None
            self.names.forget()
            return False
        return True

    @both
    async def connect(self) -> bool:
        if self.is_connected:
            raise ConnectionError("Client is already connected")
        self._loop = asyncio.get_running_loop()
        self.engine = Engine(self.folder, self.name, self._keys(), self.dispatcher.take, self._problem, self._came_back)
        try:
            await self.engine.open()
            known = await self._is_known()
        except BaseException:
            await self.engine.close()
            raise
        self.is_connected = True
        self.session = self.engine
        return known

    @both
    async def disconnect(self) -> None:
        if not self.is_connected:
            raise ConnectionError("Client is already disconnected")
        if self.is_initialized:
            raise ConnectionError("Can't disconnect an initialized client")
        await self.engine.close()
        self.is_connected, self.session = False, None

    async def _came_back(self) -> None:
        if self.bot_token:
            await self._entered(await self._login({"bot_token": self.bot_token}))
        if self.dispatcher.is_open:
            await self.dispatcher.listen()

    @both
    async def initialize(self) -> None:
        if not self.is_connected:
            raise ConnectionError("Can't initialize a disconnected client")
        if self.is_initialized:
            raise ConnectionError("Client is already initialized")
        self._load_plugins()
        await self.dispatcher.start()
        self.is_initialized = True

    @both
    async def terminate(self, clear_handlers: bool = True) -> None:
        if not self.is_initialized:
            raise ConnectionError("Client is already terminated")
        await self.dispatcher.stop(clear_handlers)
        self.is_initialized = False

    @both
    async def start(self, use_qr: bool = False, except_ids: Any = None) -> "Client":
        known = await self.connect()
        try:
            if not known:
                await self._authorize(use_qr)
                self.me = await self.get_me()
            await self.initialize()
        except BaseException:
            await self.engine.close()
            self.is_connected = False
            raise
        return self

    async def _ended(self, clear_handlers: bool) -> None:
        if self.is_initialized:
            await self.terminate(clear_handlers)
        await self.disconnect()

    @both
    async def stop(self, block: bool = True, clear_handlers: bool = True) -> "Client":
        if not self.is_connected:
            raise ConnectionError("Client is already terminated")
        if block:
            await self._ended(clear_handlers)
        else:
            self.background(self._ended(clear_handlers))
        return self

    @both
    async def restart(self, block: bool = True, clear_handlers: bool = False) -> "Client":
        async def again() -> None:
            await self._ended(clear_handlers)
            await self.start()

        if block:
            await again()
        else:
            self.background(again())
        return self

    @both
    async def reconnect(self) -> "Client":
        if not self.is_connected:
            raise ConnectionError("Client has not been started yet")
        try:
            await asyncio.wait_for(self.request("reconnect"), 10)
        except (errors.RPCError, asyncio.TimeoutError, OSError) as problem:
            log.warning("[%s] %s", self.name, problem)
        await self.dispatcher.renew()
        await self.engine.drop()
        return self

    def add_handler(self, handler: Any, group: int = 0) -> Any:
        for kind in ("Start", "Stop", "Connect", "Disconnect"):
            if type(handler).__name__ == kind + "Handler":
                setattr(self, kind.lower() + "_handler", handler.callback)
                return handler, group
        self.dispatcher.add_handler(handler, group)
        return handler, group

    def remove_handler(self, handler: Any, group: int = 0) -> None:
        for kind in ("Start", "Stop", "Connect", "Disconnect"):
            if type(handler).__name__ == kind + "Handler":
                return setattr(self, kind.lower() + "_handler", None)
        self.dispatcher.remove_handler(handler, group)

    def _kept(self, name: str) -> Any:
        def keep(func: Any) -> Any:
            setattr(self, name, func)
            return func

        return keep

    def on_start(self) -> Any:
        return self._kept("start_handler")

    def on_stop(self) -> Any:
        return self._kept("stop_handler")

    def on_connect(self) -> Any:
        return self._kept("connect_handler")

    def on_disconnect(self) -> Any:
        return self._kept("disconnect_handler")

    def on_error(self, exceptions: Any = None, filters: Any = None, group: int = 0) -> Any:
        from .handlers import ErrorHandler

        def keep(func: Any) -> Any:
            self.add_handler(ErrorHandler(func, exceptions, filters), group)
            return func

        return keep

    def _load_plugins(self) -> None:
        about = self.plugins
        if not about or not about.get("root") or about.get("enabled") is False:
            return
        from importlib import import_module

        root = about["root"].replace(".", "/")
        wanted = [word.split() for word in about.get("include", [])] or [[".".join(path.with_suffix("").parts)] for path in sorted(Path(root).rglob("*.py"))]
        left_out = [word.split()[0] for word in about.get("exclude", []) if len(word.split()) == 1]
        for place, *names in wanted:
            place = place if place.startswith(root.replace("/", ".")) else f"{root.replace('/', '.')}.{place}"
            if any(place.endswith(name) for name in left_out):
                continue
            module = import_module(place)
            for name in names or list(vars(module)):
                for handler, group in getattr(getattr(module, name), "handlers", None) or ():
                    self.add_handler(handler, group)

    def set_parse_mode(self, parse_mode: Any = enums.ParseMode.DEFAULT) -> None:
        self.parse_mode = parse_mode

    @staticmethod
    def stop_transmission() -> None:
        raise StopTransmission

    def run(self, use_qr: Any = False, except_ids: Any = None) -> None:
        work = use_qr if inspect.isawaitable(use_qr) else None
        loop = self.loop
        if work is not None:
            return loop.run_until_complete(work)  # type: ignore[arg-type]
        loop.run_until_complete(self._running(bool(use_qr)))
        return None

    async def _running(self, use_qr: bool) -> None:
        await self.start(use_qr)
        await idle()
        if self.is_connected:
            await self.stop()

    @both
    async def invoke(self, query: Any, retries: Any = None, timeout: Any = None, sleep_threshold: Any = None, retry_delay: Any = None, recaptcha_token: Any = None, business_connection_id: Any = None) -> Any:
        if not self.is_connected:
            raise ConnectionError("Client has not been started yet")
        method = raw.method_of(query)
        if method is None:
            raise TypeError("invoke() needs a function of raw.functions")
        params = raw.written(query)
        del params["_"]
        work = self.request("raw/" + method, params)
        return raw.read(await (asyncio.wait_for(work, timeout) if timeout else work))

    @both
    async def resolve_peer(self, peer_id: Any) -> Any:
        if peer_id is None:
            return None
        if isinstance(peer_id, raw.TLObject):
            return peer_id
        given = chat(peer_id) if isinstance(peer_id, str) else peer_id
        by_phone = isinstance(given, str) and given.startswith("+")
        answer = await self.request("resolvePeer", {"phone_number" if by_phone else "chat_id": given})
        return raw.read(answer["input_peer"])

    async def _authorize(self, use_qr: bool) -> None:
        ask = lambda words, hidden=False: asyncio.get_running_loop().run_in_executor(None, getpass.getpass if hidden else input, words)
        answer: Dict[str, Any] = {}
        if use_qr:
            answer = await self._login({"qr": True})
        while answer.get("state") != "ready":
            state = answer.get("state")
            about = {"login": answer.get("login")}
            try:
                if state == "qr":
                    print(f"Open this link with your Telegram app, or show it as a QR code: {answer['url']}")
                    answer = await self._login({**about, "timeout": 50})
                elif state == "code":
                    code, self.phone_code = self.phone_code or await ask(f"Enter the code Telegram sent ({answer.get('sent_by')}): "), None
                    answer = await self._login({**about, "code": code})
                elif state == "password":
                    word, self.password = self.password or await ask(f"Enter your password (hint: {answer.get('hint') or 'none'}): ", self.hide_password), None
                    answer = await self._login({**about, "password": word})
                else:
                    phone, self.phone_number = self.phone_number or await ask("Enter your phone number or bot token: "), None
                    if ":" in phone:
                        self.bot_token = phone.strip()
                        answer = await self._login({"bot_token": self.bot_token})
                    else:
                        answer = await self._login({"phone_number": phone})
            except errors.BadRequest as problem:
                print(problem)
        await self._entered(answer)


def alone(work: Any) -> Any:
    @functools.wraps(work)
    def called(*given: Any, **named: Any) -> Any:
        return work(*given, **named) if calls.is_running() else usual_loop().run_until_complete(work(*given, **named))

    return called


@alone
async def idle() -> None:
    loop, done = asyncio.get_running_loop(), asyncio.Event()
    kinds = [getattr(signal, name) for name in ("SIGINT", "SIGTERM", "SIGABRT") if hasattr(signal, name)]
    before = {}

    def told(number: int, _: Any = None) -> None:
        log.info("Stop signal received (%s). Exiting...", signal.Signals(number).name)
        loop.call_soon_threadsafe(done.set)

    for kind in kinds:
        before[kind] = signal.signal(kind, told)
    try:
        await done.wait()
    finally:
        for kind, handler in before.items():
            signal.signal(kind, handler)


@alone
async def compose(clients: Listing[Client], sequential: bool = False) -> None:
    if sequential:
        for client in clients:
            await client.start()
        await idle()
        for client in clients:
            await client.stop()
    else:
        await asyncio.gather(*(client.start() for client in clients))
        await idle()
        await asyncio.gather(*(client.stop() for client in clients))
