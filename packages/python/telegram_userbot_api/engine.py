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
from binascii import b2a_base64
from collections import deque
from concurrent.futures import Future
from contextlib import suppress
from functools import partial
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional

from .constants import LAST_UPDATES, LAST_WORDS, OUTCOME_UNKNOWN_TEXT, SMALL_PARTS, UPLOAD_PART, UPLOADS_AT_ONCE, USUAL_NAMES
from .methods import FILES, LISTS
from .objects import Object
from .program import ApiError, FloodWait, OutcomeUnknown, program_path, quiet_start
from .transfer import Meter, Stream, held_back, loop_here

PATHS = FILES | {"media", "file"}
log = logging.getLogger("telegram_userbot_api")


def kinds_in(update: Dict[str, Any]) -> str:
    return ", ".join(name for name in update if name != "update_id")


def address_of(value: Any) -> str:
    if isinstance(value, Stream):
        return value.address
    raise TypeError(f"Object of type {type(value).__name__} is not JSON serializable")


encoded = json.JSONEncoder(default=address_of).encode


def watched(method: str, names: List[str], began: float, future: "Future[Any]") -> None:
    log.debug("%s(%s) took %.0f ms: %s", method, ", ".join(names), (time.monotonic() - began) * 1000, future.exception() or "done")


def error_of(answer: Dict[str, Any]) -> ApiError:
    about = answer.get("parameters", {})
    wait = about.get("retry_after")
    kind = FloodWait if wait else OutcomeUnknown if about.get("outcome_unknown") else ApiError
    problem = kind(answer["description"], answer.get("error_code", 0), wait)
    problem.proxy_refused = bool(about.get("proxy_refused"))
    return problem


class Params:
    def __init__(self, given: Dict[str, Any], loop: Any = None):
        self.loop = loop
        self.folders: List[str] = []
        self.streams: List[Stream] = []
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
        if (name in PATHS or hasattr(value, "read")) and Stream.fits(value):
            own = getattr(value, "name", "")
            self.streams.append(Stream(value, os.path.basename(own) if own and isinstance(own, str) else USUAL_NAMES.get(name, "file"), self.loop))
            return self.streams[-1]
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


class Asked(Future):
    def __init__(self, engine: "Engine", request: Dict[str, Any], shape: Callable[[Any], Any], progress: Any, loop: Any):
        super().__init__()
        self.set_running_or_notify_cancel()
        self.engine, self.request, self.shape = engine, request, shape
        self.meter = Meter(progress, loop, self.cancel) if callable(progress) else None
        self.streams: List[Stream] = []
        self.number = 0
        self.unwanted = False

    def cancel(self) -> bool:
        if not self.done() and not self.unwanted:
            self.unwanted = True
            for stream in self.streams:
                stream.stop()
            self.engine.cancel(self)
        return False

    def end(self, value: Any = None, problem: Optional[BaseException] = None) -> None:
        then = partial(self._end, value, problem)
        self.meter.finish(then) if self.meter else then()

    def _end(self, value: Any, problem: Optional[BaseException]) -> None:
        wrong = self.meter.problem if self.meter else None
        if problem:
            return self.set_exception(wrong or problem)
        if wrong:
            log.error("The progress function has failed after the transfer.", exc_info=wrong)
        try:
            self.set_result(self.shape(value))
        except Exception as problem:
            self.set_exception(problem)


class Engine:
    loop: Any = None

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
        log.debug("The engine %s runs with process id %s; see %s for its own log.", self.command[0], process.pid, os.path.join(self.command[2], "userbot_api.log"))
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
                    log.debug("Update %s came a second time and is left out.", line["update"].get("update_id"))
                    continue
                self.last_updates.append(same)
                if log.isEnabledFor(logging.DEBUG):
                    log.debug("Update %s for account %s: %s, for handlers %s.", line["update"].get("update_id"), line.get("account"), kinds_in(line["update"]), line.get("for"))
                try:
                    self.on_update(line["update"], line.get("for", []))
                except Exception:
                    log.exception("An update cannot be handed over.")
            elif line.get("id") not in self.answers:
                self.on_problem(error_of(line))
            elif "progress" in line:
                self.answers[line["id"]].meter.tell(**line["progress"])
            else:
                self._answered(self.answers.pop(line["id"]), line)
        process.wait()
        errors.join(2)
        log.debug("The engine has ended with code %s.", process.returncode)
        why = self.last_words[-1] if self.last_words else "The program has ended."
        with self.lock:
            lost, self.answers = list(self.answers.values()), {}
            with suppress(OSError, ValueError):
                process.stdin.close()
        for asked in lost:
            asked.end(problem=OutcomeUnknown(why.rstrip(".") + OUTCOME_UNKNOWN_TEXT) if self.worked else ApiError(why))
        if self.ending or not self.worked:
            return
        log.error("%s. Starting it again.", why.rstrip("."))
        time.sleep(self.rest)
        self.rest = min(self.rest * 2, 30)
        with self.lock:
            if self.ending:
                return
            self.process = self._start()
        self.on_restart()

    def _answered(self, asked: Asked, answer: Dict[str, Any]) -> None:
        if answer["ok"]:
            return asked.end(answer["result"])
        problem = error_of(answer)
        if problem.retry_after and problem.retry_after <= self.patience and not asked.unwanted:
            log.info("%s: Telegram asks to wait %s seconds.", asked.request["method"], problem.retry_after)
            again = threading.Timer(problem.retry_after, self._send, (asked,))
            again.daemon = True
            return again.start()
        asked.end(problem=problem)

    def _send(self, asked: Asked) -> None:
        asked.number = number = next(self.numbers)
        line = encoded({"id": number, **asked.request}).encode() + b"\n"
        try:
            with self.lock:
                if not asked.unwanted:
                    self.answers[number] = asked
                    self.process.stdin.write(line)
                    self.process.stdin.flush()
        except (OSError, ValueError):
            if self.answers.pop(number, None):
                asked.end(problem=ApiError(self.last_words[-1] if self.last_words else "The program has ended."))
        if asked.unwanted and self.answers.get(number) is not asked and not asked.done():
            asked.end(problem=ApiError("The request was cancelled."))

    def ask(self, method: str, params: Dict[str, Any], shape: Callable[[Any], Any] = lambda result: result, account: Optional[int] = None) -> Asked:
        loop = loop_here() or self.loop
        request = {"method": method} if account is None else {"method": method, "account": account}
        asked = Asked(self, request, shape, params.get("progress"), loop)
        try:
            given = Params({name: value for name, value in params.items() if name != "progress"} if asked.meter else params, loop)
        except OSError as problem:
            asked.end(problem=problem)
            return asked
        request["params"] = given.ready
        if asked.meter:
            request["progress"] = True
        if given.folders or given.streams:
            asked.add_done_callback(given.clean)
        if log.isEnabledFor(logging.DEBUG):
            asked.add_done_callback(partial(watched, method, sorted(given.ready), time.monotonic()))
        if given.streams:
            asked.streams = given.streams
            threading.Thread(target=self._pump, args=(asked, given), name="upload", daemon=True).start()
        else:
            self._send(asked)
        return asked

    def _pump(self, asked: Asked, given: Params) -> None:
        try:
            for stream in given.streams:
                stream.address = self._upload(asked, given, stream)
            self._send(asked)
        except BaseException as problem:
            asked.end(problem=problem)

    def _upload(self, asked: Asked, given: Params, stream: Stream) -> str:
        about = {"upload_id": int.from_bytes(os.urandom(7), "big") + 1, "name": stream.name}
        send = lambda part, **more: self.ask("uploadPart", {**about, "part": part, "data": b2a_base64(data, newline=False).decode(), **more}, account=asked.request.get("account"))
        flying: "deque[Future[Any]]" = deque()
        done = 0

        def confirmed() -> None:
            nonlocal done
            done += flying.popleft().result()["size"]
            if asked.meter:
                asked.meter.tell(done, 0)
        for number, (data, is_last) in enumerate(held_back(stream.parts(), SMALL_PARTS)):
            if asked.unwanted:
                raise ApiError("The upload was cancelled.")
            if is_last and not number:
                return given.copy(io.BytesIO(data), stream.name)
            while len(flying) >= (1 if is_last else UPLOADS_AT_ONCE):
                confirmed()
            if not is_last:
                flying.append(send(number))
        file = send(number, file_size=done + len(data)).result()["file"]
        if asked.meter:
            asked.meter.tell(done + len(data), done + len(data))
            asked.meter.before += done + len(data)
        return file

    def cancel(self, asked: Asked) -> None:
        with self.lock:
            is_sent = self.answers.get(asked.number) is asked
        if is_sent:
            self.ask("cancelTransfer", {"id": asked.number}, account=asked.request.get("account"))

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
