# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

import re
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

NAMES = Path(__file__).with_name("tables") / "errors.txt"
WITH_TEXT = ("APNS_VERIFY_CHECK_", "INTEGRITY_CHECK_CLASSIC_", "RECAPTCHA_CHECK_")
NUMBER = re.compile(r"_(\d+)")
TEXTS = {"FILE_MIGRATE_X": "The file to be accessed is currently stored in DC{value}"}
OWN = {
    "chat not found": "PEER_ID_INVALID", "user not found": "PEER_ID_INVALID", "bot not found": "PEER_ID_INVALID", "message not found": "MESSAGE_ID_INVALID", "message text is empty": "MESSAGE_EMPTY",
    "message to edit not found": "MESSAGE_ID_INVALID", "message to delete not found": "MESSAGE_ID_INVALID", "message to be replied not found": "REPLY_MESSAGE_ID_INVALID",
    "message is not modified": "MESSAGE_NOT_MODIFIED", "query is too old": "QUERY_ID_INVALID", "file_id": "FILE_ID_INVALID", "wrong file identifier": "FILE_ID_INVALID",
}
_ids: Dict[Tuple[int, str], str] = {}
_names: Dict[str, Tuple[int, str]] = {}
_groups: Dict[int, str] = {}


class RPCError(Exception):
    ID: Optional[str] = None
    CODE: Optional[int] = None
    NAME: Optional[str] = None
    MESSAGE = "{value}"

    def __init__(self, value: Any = None, rpc_name: Optional[str] = None, is_unknown: bool = False, is_signed: bool = False, raw_error: Any = None):
        words = self.MESSAGE.replace("{value}", str(value))
        super().__init__(f"Telegram says: [{'-' if is_signed else ''}{self.CODE} {self.ID or self.NAME}] - {words}" + (f' (caused by "{rpc_name}")' if rpc_name else ""))
        self.raw, self.is_unknown = raw_error, is_unknown
        self.parameter = None if is_unknown else int(value) if isinstance(value, str) and value.isdecimal() else value

    def __reduce__(self) -> Any:
        return again, (type(self).__name__, self.args, self.__dict__)

    @property
    def raw_text(self) -> Optional[str]:
        return f"[{self.raw}]" if self.raw else None

    @property
    def value(self) -> Any:
        return self.raw_text if self.is_unknown else self.parameter


class UnknownError(RPCError):
    CODE, NAME = 520, "Unknown error"


class BadMsgNotification(Exception):
    def __init__(self, code: int):
        super().__init__(f"[{code}] Telegram did not accept a packet")
        self.code = code


class IncompleteDownload(Exception):
    def __init__(self, received: int, expected: int):
        super().__init__(f"The download ended after {received} of {expected} bytes.")
        self.received, self.expected = received, expected


class SecurityError(Exception):
    pass


class SecurityCheckMismatch(SecurityError):
    pass


class CDNFileHashMismatch(SecurityError):
    pass


def load() -> None:
    for line in NAMES.read_text(encoding="utf-8").splitlines():
        number, group, *words = line.split(" ")
        code = int(number)
        _groups[code], _names[group] = group, (code, "")
        for word in words:
            name, is_other, known = word.partition("=")
            if not is_other:
                known = "".join(part.capitalize() for part in name.split("_") if part != "X")
                known = known if known not in _names and known != "UnknownError" else f"{known}{code}"
            _ids[code, name], _names[known] = known, (code, name)


def __getattr__(name: str) -> Any:
    if not _names:
        load()
    if name not in _names or name.startswith("__"):
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    code, about = _names[name]
    group = named(_groups[code]) if about else RPCError
    first = next((name[:-n] for n, end in ((3, str(code)), (1, "X")) if about and name.endswith(end) and name[:-n] in _names), "")
    bases = (named(first), group) if first else (group,)
    words = "".join(f" {part.lower()}" if part != "X" else " {value}" for part in about.split("_"))[1:]
    more = {"CODE": code, "__module__": __name__, "NAME": re.sub(r"(?<=[a-z])(?=[A-Z])", " ", _groups[code]), **({"ID": about, "MESSAGE": TEXTS.get(about) or f"{words[:1].upper()}{words[1:]}"} if about else {})}
    globals()[name] = type(name, bases, more)
    return globals()[name]


def __dir__() -> List[str]:
    if not _names:
        load()
    return sorted({*globals(), *_names} - {"_ids", "_names", "_groups"})


def named(name: str) -> Any:
    return globals()[name] if name in globals() else __getattr__(name)


def again(name: str, words: Tuple[Any, ...], about: Dict[str, Any]) -> Exception:
    problem = named(name).__new__(named(name), *words)
    problem.args = words
    problem.__dict__.update(about)
    return problem


def split(text: str) -> Tuple[str, Optional[str]]:
    for start in WITH_TEXT:
        if text.startswith(start):
            return start + "X", text[len(start):]
    found = NUMBER.search(text)
    return NUMBER.sub("_X", text), found and found[1]


def of(answer: Dict[str, Any], method: str) -> Exception:
    text = answer.get("description", "")
    code, _, name = answer.get("telegram_error", "").partition(" ")
    if not name:
        number, plain = answer.get("error_code", 0), text.partition(": ")[2] or text
        wait = answer.get("parameters", {}).get("retry_after")
        if wait:
            code, name = "420", f"FLOOD_WAIT_{wait}"
        elif number == 504:
            return TimeoutError(plain)
        else:
            code, name = str(number), next((there for start, there in OWN.items() if plain.startswith(start)), "")
    if not _names:
        load()
    number = abs(int(code or 0))
    about, value = split(name)
    known = _ids.get((number, about))
    if known:
        return named(known)(value, method, False, code.startswith("-"), f"{number} {name}")
    kind = named(_groups[number]) if number in _groups else UnknownError
    whole = f"{number} {name or text}"
    return kind(f"[{whole}]", method, True, code.startswith("-"), whole)
