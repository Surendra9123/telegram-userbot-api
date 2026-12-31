# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

import re
from typing import Any, Dict, List, Optional, Tuple

from .constants import ERRORS_WITH_TEXT, ERROR_NUMBER, ERROR_TEXTS, OWN_ERRORS
from .rows import rows

_ids: Dict[Tuple[int, str], str] = {}
_names: Dict[str, Tuple[int, str]] = {}
_groups: Dict[int, str] = {}


class RPCError(Exception):
    ID: Optional[str] = None
    CODE: Optional[int] = None
    NAME: Optional[str] = None
    MESSAGE = "{value}"
    outcome_unknown = False
    proxy_refused = False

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
        super().__init__(f"[{code}] Telegram did not accept a packet.")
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
    for line in rows("errors"):
        number, group, *words = line.split(" ")
        code = int(number)
        _groups[code], _names[group] = group, (code, "")
        for word in words:
            name, is_other, known = word.partition("=")
            if not is_other:
                known = "".join(part.capitalize() for part in name.split("_") if part != "X")
                known = known if known not in _names and known != "UnknownError" else f"{known}{code}"
            name = name.replace("~", " ")
            _ids[code, name], _names[known] = known, (code, name)


def __getattr__(name: str) -> Any:
    if not _names:
        load()
    if name == "__all__":
        return sorted({*_names, *(name for name, one in globals().items() if isinstance(one, type) and issubclass(one, Exception))})
    if name not in _names or name.startswith("__"):
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    code, about = _names[name]
    group = named(_groups[code]) if about else RPCError
    first = next((name[:-n] for n, end in ((3, str(code)), (1, "X")) if about and name.endswith(end) and name[:-n] in _names), "")
    bases = (named(first), group) if first else (group,)
    words = "".join(f" {part.lower()}" if part != "X" else " {value}" for part in about.split("_"))[1:]
    more = {"CODE": code, "__module__": __name__, "NAME": re.sub(r"(?<=[a-z])(?=[A-Z])", " ", _groups[code]), **({"ID": about, "MESSAGE": ERROR_TEXTS.get(about) or f"{words[:1].upper()}{words[1:]}"} if about else {})}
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
    for start in ERRORS_WITH_TEXT:
        if text.startswith(start):
            return start + "X", text[len(start):]
    found = ERROR_NUMBER.search(text)
    return ERROR_NUMBER.sub("_X", text), found and found[1]


def of(answer: Dict[str, Any], method: str) -> Exception:
    problem, about = matching(answer, method), answer.get("parameters", {})
    for name in ("outcome_unknown", "proxy_refused"):
        setattr(problem, name, bool(about.get(name)))
    return problem


def matching(answer: Dict[str, Any], method: str) -> Exception:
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
            code, name = str(number), next((there for start, there in OWN_ERRORS.items() if plain.startswith(start)), "")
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
