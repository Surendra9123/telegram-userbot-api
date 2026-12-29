# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

from pathlib import Path
from typing import Any, List as Listing

from . import objects
from .objects import Link, List, Object, Str

ROWS = Path(__file__).with_name("tables") / "types.txt"
READY = {"Object": Object, "List": List, "Str": Str, "Link": Link}


def made(name: str) -> Any:
    from . import bound

    text = "\n" + ROWS.read_text(encoding="utf-8")
    at = text.find(f"\n{name}(")
    if at < 0:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    head, _, rest = text[at + 1 : text.index("\n", at + 1)].partition(")")
    base = head.partition("(")[2]
    words = rest.split()
    fixed = dict(word[1:].split("=", 1) for word in words if word.startswith("+"))
    parents = [getattr(bound, name, None), __getattr__(base) if base not in ("", "object") else Object]
    names = {
        "__module__": __name__,
        "__doc__": f"{name} of Telegram, with the fields {', '.join(word.split(':')[0].split('<')[0].split('=')[0] for word in words if word[0] != '+')}.",
        "_fields": {field.name: field for field in (objects.Field(word) for word in words if not word.startswith("+"))},
        "_fixed": {key: value == "true" or value for key, value in fixed.items()},
    }
    return type(name, tuple(parent for parent in parents if parent), names)


def __getattr__(name: str) -> Any:
    if name.startswith("_"):
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    found = globals()[name] = READY.get(name) or made(name)
    return found


def __dir__() -> Listing[str]:
    return sorted(line.split("(", 1)[0] for line in ROWS.read_text(encoding="utf-8").splitlines())
