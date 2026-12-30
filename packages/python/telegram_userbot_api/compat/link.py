# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import hashlib
import itertools
import json
import logging
import os
import socket
import subprocess
import tempfile
import time
from contextlib import suppress
from pathlib import Path
from typing import Any, Awaitable, Callable, Dict, List, Optional, Tuple

from ..engine import kinds_in
from ..program import place, program_path, quiet_start
from . import errors

log = logging.getLogger(__name__)
SOCKET, LOCK, OWN_FOLDER = "engine.sock", "engine.start", "telegram_userbot_api"
START_LIMIT, LAST_WORDS, READY_LIMIT = 30, 10, 60
LONGEST_REST = 10
LONG_PATH = 100
IS_SHARED = hasattr(socket, "AF_UNIX") and os.name != "nt"


def usual_folder() -> Path:
    given = os.environ.get("USERBOT_API_FOLDER")
    if given:
        return Path(given).expanduser().absolute()
    home = os.environ.get("LOCALAPPDATA") if os.name == "nt" else os.environ.get("XDG_DATA_HOME")
    return Path(home or Path.home() / ".local" / "share") / "telegram_userbot_api"


def private(folder: Path) -> None:
    folder.mkdir(mode=0o700, parents=True, exist_ok=True)


def dial(folder: Path) -> Optional[socket.socket]:
    path = str(folder / SOCKET)
    wire = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    place = -1
    try:
        if len(os.fsencode(path)) > LONG_PATH and os.path.isdir("/proc/self/fd"):
            place = os.open(folder, os.O_RDONLY)
            path = f"/proc/self/fd/{place}/{SOCKET}"
        wire.connect(path)
        return wire
    except (FileNotFoundError, ConnectionError):
        wire.close()
        return None
    except BaseException:
        wire.close()
        raise
    finally:
        if place >= 0:
            os.close(place)


def reach(folder: Path, keys: Dict[str, str]) -> socket.socket:
    import fcntl

    private(folder)
    found = dial(folder)
    if found:
        return found
    with open(folder / LOCK, "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        found = dial(folder)
        if found:
            return found
        with tempfile.TemporaryFile() as words:
            command = [program_path(), "share", str(folder)]
            process = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=words, env={**os.environ, **keys}, start_new_session=True, cwd="/")
            end = time.monotonic() + START_LIMIT
            while time.monotonic() < end:
                found = dial(folder)
                if found:
                    log.debug("The engine %s was started with process id %s, its own log is %s", command[0], process.pid, folder / "userbot_api.log")
                    process.returncode = 0
                    return found
                if process.poll() is not None:
                    break
                time.sleep(0.02)
            words.seek(0)
            said = words.read().decode(errors="replace").strip().splitlines()
    raise ConnectionError(said[-1] if said else "the engine does not start")


class Wire(asyncio.Protocol):
    def __init__(self, line: Callable[[bytes], None], lost: Callable[["Wire"], None]) -> None:
        self.line, self.lost = line, lost
        self.parts: List[bytes] = []
        self.transport: Any = None

    def connection_made(self, transport: Any) -> None:
        self.transport = transport

    def data_received(self, data: bytes) -> None:
        *lines, rest = data.split(b"\n")
        if lines and self.parts:
            lines[0] = b"".join((*self.parts, lines[0]))
            self.parts = []
        for line in lines:
            self.line(line)
        if rest:
            self.parts.append(rest)

    def connection_lost(self, _: Optional[Exception]) -> None:
        self.lost(self)

    def write(self, data: bytes) -> None:
        self.transport.write(data)

    def close(self) -> None:
        self.transport.close()


class Piped(Wire, asyncio.SubprocessProtocol):
    def pipe_data_received(self, fd: int, data: bytes) -> None:
        if fd == 1:
            self.data_received(data)
        else:
            log.warning("%s", data.decode(errors="replace").strip())

    def process_exited(self) -> None:
        self.lost(self)

    def write(self, data: bytes) -> None:
        self.transport.get_pipe_transport(0).write(data)

    def close(self) -> None:
        self.transport.get_pipe_transport(0).close()


class Engine:
    def __init__(self, folder: Path, name: str, keys: Dict[str, str], on_update: Callable[[Dict[str, Any]], None], on_problem: Callable[[Dict[str, Any]], None], on_return: Callable[[], Awaitable[None]]) -> None:
        self.folder = folder if IS_SHARED else folder / hashlib.sha256(name.encode()).hexdigest()[:16]
        self.keys, self.on_update, self.on_problem, self.on_return = keys, on_update, on_problem, on_return
        self.numbers = itertools.count(1)
        self.answers: Dict[int, "asyncio.Future[Dict[str, Any]]"] = {}
        self.wire: Optional[Wire] = None
        self.is_wanted = False
        self.is_up = asyncio.Event()
        self.coming_back: Optional["asyncio.Task[None]"] = None

    async def _dial(self) -> None:
        loop = asyncio.get_running_loop()
        if IS_SHARED:
            wire = await asyncio.to_thread(reach, self.folder, self.keys)
            wire.setblocking(False)
            _, made = await loop.create_unix_connection(lambda: Wire(self._line, self._lost), sock=wire)
        else:
            private(self.folder)
            command = [program_path(), "pipe", str(self.folder)]
            _, made = await loop.subprocess_exec(lambda: Piped(self._line, self._lost), *command, env={**os.environ, **self.keys}, **quiet_start())  # type: ignore[assignment]
        self.wire = made
        log.debug("Connected to the engine in %s", self.folder)
        self.is_up.set()

    async def open(self) -> None:
        self.is_wanted = True
        await self._dial()

    def _line(self, raw: bytes) -> None:
        line = json.loads(raw)
        if "update" in line:
            if log.isEnabledFor(logging.DEBUG):
                log.debug("Update %s for account %s: %s", line["update"].get("update_id"), line.get("account"), kinds_in(line["update"]))
            self.on_update(line["update"])
        elif line.get("id") is None:
            self.on_problem(line)
        else:
            future = self.answers.pop(line["id"], None)
            if future is not None and not future.done():
                future.set_result(line)

    def _lost(self, wire: Wire) -> None:
        if wire is not self.wire:
            return
        self.wire = None
        self.is_up.clear()
        waiting, self.answers = self.answers, {}
        for future in waiting.values():
            if not future.done():
                future.set_result({"ok": False, "error_code": 503, "description": "Service Unavailable: the engine was restarted", "telegram_error": "503 ENGINE_RESTARTED"})
        if self.is_wanted and self.coming_back is None:
            log.warning("The connection to the engine is gone, opening it again")
            self.coming_back = asyncio.get_running_loop().create_task(self._come_back())

    async def _come_back(self) -> None:
        rest = 0.0
        try:
            while self.is_wanted:
                await asyncio.sleep(rest)
                try:
                    if self.wire is None:
                        await self._dial()
                    await self.on_return()
                    log.info("The engine is there again")
                    return
                except (OSError, errors.RPCError) as problem:
                    log.warning("The engine cannot be used yet: %s", problem)
                    rest = min(rest * 2 or 0.2, LONGEST_REST)
        finally:
            self.coming_back = None

    async def ask(self, method: str, params: Dict[str, Any], account: Optional[int] = None, dc: Optional[int] = None) -> Any:
        if self.wire is None:
            if not self.is_wanted:
                raise ConnectionError("Client has not been started yet")
            with suppress(asyncio.TimeoutError):
                await asyncio.wait_for(self.is_up.wait(), READY_LIMIT)
        wire = self.wire
        if wire is None:
            raise errors.of({"error_code": 503, "description": "the engine cannot be reached", "telegram_error": "503 ENGINE_AWAY"}, method)
        number, began = next(self.numbers), time.monotonic()
        future = self.answers[number] = asyncio.get_running_loop().create_future()
        about: Dict[str, Any] = {"id": number, "method": method, "params": params}
        if account is not None:
            about["account"] = account
        if dc is not None:
            about["dc"] = dc
        wire.write(json.dumps(about, separators=(",", ":")).encode() + b"\n")
        try:
            answer = await future
        except asyncio.CancelledError:
            if method == "downloadFile" and self.wire is wire:
                with suppress(errors.RPCError):
                    await self.ask("cancelDownload", {"id": number}, account)
            raise
        finally:
            self.answers.pop(number, None)
        if log.isEnabledFor(logging.DEBUG):
            said = "done" if answer["ok"] else answer.get("telegram_error") or answer["description"]
            log.debug("%s(%s) of account %s: %s after %.0f ms", method, ", ".join(params), account, said, (time.monotonic() - began) * 1000)
        if answer["ok"]:
            return answer["result"]
        raise errors.of(answer, method)

    async def drop(self) -> None:
        if self.wire is not None:
            self.wire.close()
        await asyncio.sleep(0)

    async def close(self) -> None:
        self.is_wanted = False
        log.debug("The connection to the engine is closed")
        if self.coming_back is not None:
            self.coming_back.cancel()
        wire, self.wire = self.wire, None
        self.is_up.clear()
        for future in self.answers.values():
            if not future.done():
                future.cancel()
        if wire is not None:
            wire.close()
            await asyncio.sleep(0)


def named_in(path: Path) -> Dict[str, Any]:
    try:
        about = json.loads(path.read_text(encoding="utf-8"))
        return {"name": about.get("name"), "id": int(about["id"]), "is_bot": bool(about.get("is_bot"))}
    except (OSError, ValueError, KeyError):
        return {}


class Names:
    def __init__(self, folder: Path, key: str, alone_as: str = "") -> None:
        self.folder, self.alone_as = folder, alone_as
        self.path = folder / "names" / (hashlib.sha256(key.encode()).hexdigest()[:32] + ".json")

    def _moved(self) -> List[Path]:
        return [path for path in sorted(self.path.parent.glob("*.json")) if named_in(path).get("name") == self.alone_as] if self.alone_as else []

    def read(self) -> Tuple[Optional[int], bool]:
        moved = [] if self.path.exists() else self._moved()
        about = named_in(moved[0] if len(moved) == 1 else self.path)
        return about.get("id"), about.get("is_bot", False)

    def write(self, name: str, number: int, is_bot: bool) -> None:
        if self.read() == (number, is_bot):
            return
        private(self.path.parent)
        new = self.path.with_suffix(f".{os.getpid()}")
        new.write_text(json.dumps({"name": name, "id": number, "is_bot": is_bot}), encoding="utf-8")
        os.replace(new, self.path)

    def forget(self) -> None:
        for path in {self.path, *self._moved()}:
            with suppress(FileNotFoundError):
                path.unlink()


def names_for(name: str, workdir: Path, folder: Any, is_own: bool) -> Names:
    usual = Names(place(folder).absolute() if folder else usual_folder(), f"{workdir}/{name}")
    if folder or os.environ.get("USERBOT_API_FOLDER"):
        return usual
    if is_own:
        return Names(workdir.absolute() / OWN_FOLDER, f"{workdir}/{name}", name)
    if not Path(name).parent.parts or usual.path.exists():
        return usual
    whole = (workdir / place(name)).absolute()
    return Names(whole.parent / OWN_FOLDER, str(whole), name)
