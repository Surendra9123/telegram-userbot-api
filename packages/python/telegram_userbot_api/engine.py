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
from contextlib import suppress
from functools import partial
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional

from .methods import FILES, LISTS
from .objects import Object
from .program import ApiError, FloodWait, OutcomeUnknown, program_path, quiet_start

PATHS = FILES | {"media"}
USUAL_NAMES = {"photo": "photo.jpg", "video": "video.mp4", "audio": "audio.mp3", "voice": "voice.ogg", "animation": "animation.mp4", "video_note": "video.mp4", "sticker": "sticker.webp", "thumbnail": "photo.jpg", "cover": "photo.jpg"}
LAST_WORDS = 20
UNKNOWN = ", it is unknown whether this request was carried out"
LAST_UPDATES = 500
log = logging.getLogger("telegram_userbot_api")


def kinds_in(update: Dict[str, Any]) -> str:
    return ", ".join(name for name in update if name != "update_id")


def watched(method: str, names: List[str], began: float, future: "Future[Any]") -> None:
    log.debug("%s(%s): %s after %.0f ms", method, ", ".join(names), future.exception() or "done", (time.monotonic() - began) * 1000)


def error_of(answer: Dict[str, Any]) -> ApiError:
    about = answer.get("parameters", {})
    wait = about.get("retry_after")
    kind = FloodWait if wait else OutcomeUnknown if about.get("outcome_unknown") else ApiError
    return kind(answer["description"], answer.get("error_code", 0), wait)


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
        log.debug("The engine %s runs with process id %s, its own log is %s", self.command[0], process.pid, os.path.join(self.command[2], "userbot_api.log"))
        errors = threading.Thread(target=self._read_errors, args=(process,), daemon=True)
        errors.start()
        threading.Thread(target=self._read, args=(process, errors), daemon=True).start()
        return process

    def _read_errors(self, process: subprocess.Popen) -> None:
        for line in process.stderr:
            self.last_words = [*self.last_words, line.decode(errors="replace").strip()][-5:]
            log.debug("The engine says: %s", self.last_words[-1])

    def _read(self, process: subprocess.Popen, errors: threading.Thread) -> None:
        before = set(self.last_updates)
        for raw in process.stdout:
            self.worked, self.rest = True, 1
            line = json.loads(raw)
            if "update" in line:
                same = raw.partition(b'"update":')[2]
                if same in before:
                    log.debug("Update %s came a second time and is left out", line["update"].get("update_id"))
                    continue
                self.last_updates.append(same)
                if log.isEnabledFor(logging.DEBUG):
                    log.debug("Update %s for account %s: %s, for handlers %s", line["update"].get("update_id"), line.get("account"), kinds_in(line["update"]), line.get("for"))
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
        log.debug("The engine has ended with code %s", process.returncode)
        why = self.last_words[-1] if self.last_words else "the program has ended"
        with self.lock:
            lost, self.answers = list(self.answers.values()), {}
            with suppress(OSError, ValueError):
                process.stdin.close()
        for _, future, _ in lost:
            future.set_exception(OutcomeUnknown(why + UNKNOWN) if self.worked else ApiError(why))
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
        if log.isEnabledFor(logging.DEBUG):
            future.add_done_callback(partial(watched, method, sorted(given.ready), time.monotonic()))
        request = {"method": method, "params": given.ready}
        self._send(request if account is None else {**request, "account": account}, future, shape)
        return future

    def cancel(self, future: "Future[Any]") -> None:
        with self.lock:
            found = [(number, request.get("account")) for number, (request, waiting, _) in self.answers.items() if waiting is future]
        for number, account in found:
            self.ask("cancelDownload", {"id": number}, account=account)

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
