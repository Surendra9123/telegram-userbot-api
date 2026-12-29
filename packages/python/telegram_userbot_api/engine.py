# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import io
import itertools
import json
import logging
import os
import shutil
import subprocess
import tempfile
import threading
import time
from collections import deque
from concurrent.futures import Future
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional

from .methods import FILES, LISTS
from .objects import Object

HERE = Path(__file__).resolve().parent
PATHS = FILES | {"media"}
USUAL_NAMES = {"photo": "photo.jpg", "video": "video.mp4", "audio": "audio.mp3", "voice": "voice.ogg", "animation": "animation.mp4", "video_note": "video.mp4", "sticker": "sticker.webp", "thumbnail": "photo.jpg", "cover": "photo.jpg"}
LAST_WORDS = 20
LAST_UPDATES = 500
log = logging.getLogger("telegram_userbot_api")


class ApiError(Exception):
    def __init__(self, description: str, code: int = 0, retry_after: Optional[int] = None):
        super().__init__(description)
        self.description, self.code, self.retry_after = description, code, retry_after


class FloodWait(ApiError):
    pass


def error_of(answer: Dict[str, Any]) -> ApiError:
    wait = answer.get("parameters", {}).get("retry_after")
    kind = FloodWait if wait else ApiError
    return kind(answer["description"], answer.get("error_code", 0), wait)


def program_path() -> str:
    name = "userbot_api.exe" if os.name == "nt" else "userbot_api"
    path = os.environ.get("USERBOT_API_PROGRAM") or HERE / "bin" / name
    if not os.path.isfile(path):
        raise ApiError(f"the program is missing, there should be {path}. Install the package again: pip install --force-reinstall telegram-userbot-api")
    return str(path)


def quiet_start() -> Dict[str, Any]:
    return {"creationflags": subprocess.CREATE_NO_WINDOW} if os.name == "nt" else {}


class Params:
    def __init__(self, given: Dict[str, Any]):
        self.folders: List[str] = []
        self.ready = {name: self.value(name, [value] if name in LISTS and isinstance(value, (int, str)) else value) for name, value in given.items() if value is not None}

    def value(self, name: str, value: Any) -> Any:
        if isinstance(value, Object):
            return value.to_dict()
        if isinstance(value, dict):
            return {key: self.value(key, one) for key, one in value.items() if one is not None}
        if isinstance(value, (list, tuple, set, range)):
            return [self.value("", one) for one in value]
        if isinstance(value, (bytes, bytearray)):
            return self.copy(io.BytesIO(value), USUAL_NAMES.get(name, "file"))
        if hasattr(value, "read"):
            return self.copy(value, os.path.basename(str(getattr(value, "name", ""))) or USUAL_NAMES.get(name, "file"))
        if isinstance(value, os.PathLike):
            return "file://" + os.path.abspath(value)
        if name in PATHS and isinstance(value, str) and "://" not in value and os.path.isfile(value):
            return "file://" + os.path.abspath(value)
        return value

    def copy(self, source: Any, name: str) -> str:
        folder = tempfile.mkdtemp(prefix="telegram_userbot_api_")
        self.folders.append(folder)
        path = os.path.join(folder, name)
        with open(path, "wb") as file:
            shutil.copyfileobj(source, file)
        return "file://" + path

    def clean(self, *_: Any) -> None:
        for folder in self.folders:
            shutil.rmtree(folder, ignore_errors=True)


class Engine:
    def __init__(self, folder: Path, environment: Dict[str, str], patience: float, on_update: Callable[[Dict[str, Any], List[int]], None], on_problem: Callable[[ApiError], None], on_restart: Callable[[], None]):
        self.command, self.environment = [program_path(), "pipe", str(folder)], {**os.environ, **environment}
        self.patience, self.on_update, self.on_problem, self.on_restart = patience, on_update, on_problem, on_restart
        self.numbers, self.answers = itertools.count(1), {}
        self.lock = threading.Lock()
        self.ending = self.worked = False
        self.rest = 1
        self.last_words: List[str] = []
        self.last_updates: "deque[bytes]" = deque(maxlen=LAST_UPDATES)
        self.process = self._start()

    def _start(self) -> subprocess.Popen:
        pipe = subprocess.PIPE
        process = subprocess.Popen(self.command, stdin=pipe, stdout=pipe, stderr=pipe, env=self.environment, **quiet_start())
        errors = threading.Thread(target=self._read_errors, args=(process,), daemon=True)
        errors.start()
        threading.Thread(target=self._read, args=(process, errors), daemon=True).start()
        return process

    def _read_errors(self, process: subprocess.Popen) -> None:
        for line in process.stderr:
            self.last_words = [*self.last_words, line.decode(errors="replace").strip()][-5:]

    def _read(self, process: subprocess.Popen, errors: threading.Thread) -> None:
        before = set(self.last_updates)
        for raw in process.stdout:
            self.worked, self.rest = True, 1
            line = json.loads(raw)
            if "update" in line:
                same = raw.partition(b'"update":')[2]
                if same in before:
                    continue
                self.last_updates.append(same)
                try:
                    self.on_update(line["update"], line.get("for", []))
                except Exception:
                    log.exception("An update cannot be handed over")
            elif line.get("id") in self.answers:
                self._answered(*self.answers.pop(line["id"]), line)
            else:
                self.on_problem(error_of(line))
        process.wait()
        errors.join(2)
        why = self.last_words[-1] if self.last_words else "the program has ended"
        with self.lock:
            lost, self.answers = list(self.answers.values()), {}
        for _, future, _ in lost:
            future.set_exception(ApiError(why))
        if self.ending or not self.worked:
            return
        log.error("%s, starting it again", why)
        time.sleep(self.rest)
        self.rest = min(self.rest * 2, 30)
        with self.lock:
            if self.ending:
                return
            self.process = self._start()
        self.on_restart()

    def _answered(self, request: Dict[str, Any], future: "Future[Any]", shape: Callable[[Any], Any], answer: Dict[str, Any]) -> None:
        if answer["ok"]:
            try:
                future.set_result(shape(answer["result"]))
            except Exception as problem:
                future.set_exception(problem)
            return
        problem = error_of(answer)
        if problem.retry_after and problem.retry_after <= self.patience:
            log.info("%s: Telegram asks to wait %s seconds", request["method"], problem.retry_after)
            again = threading.Timer(problem.retry_after, self._send, (request, future, shape))
            again.daemon = True
            return again.start()
        future.set_exception(problem)

    def _send(self, request: Dict[str, Any], future: "Future[Any]", shape: Callable[[Any], Any]) -> None:
        number = next(self.numbers)
        try:
            with self.lock:
                self.answers[number] = (request, future, shape)
                self.process.stdin.write(json.dumps({"id": number, **request}).encode() + b"\n")
                self.process.stdin.flush()
        except (OSError, ValueError):
            if self.answers.pop(number, None):
                future.set_exception(ApiError(self.last_words[-1] if self.last_words else "the program has ended"))

    def ask(self, method: str, params: Dict[str, Any], shape: Callable[[Any], Any] = lambda result: result, account: Optional[int] = None) -> "Future[Any]":
        future: "Future[Any]" = Future()
        future.set_running_or_notify_cancel()
        try:
            given = Params(params)
        except OSError as problem:
            future.set_exception(problem)
            return future
        if given.folders:
            future.add_done_callback(given.clean)
        request = {"method": method, "params": given.ready}
        self._send(request if account is None else {**request, "account": account}, future, shape)
        return future

    def stop(self) -> None:
        with self.lock:
            self.ending = True
        try:
            self.process.stdin.close()
        except OSError:
            pass
        try:
            self.process.wait(LAST_WORDS)
        except subprocess.TimeoutExpired:
            self.process.kill()
