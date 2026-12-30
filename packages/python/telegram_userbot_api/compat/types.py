# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

from typing import Any, List as Listing

from . import objects
from .constants import SAME_TYPES
from .objects import Link, List, Object, Str
from .rows import by_name

READY = {"Object": Object, "List": List, "Str": Str, "Link": Link}


def made(name: str) -> Any:
    from . import bound

    row = by_name("types", "(").get(name)
    if row is None:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    head, _, rest = row.partition(")")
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
    if name == "__all__":
        return __dir__()
    if name.startswith("_"):
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    found = globals()[name] = READY.get(name) or (__getattr__(SAME_TYPES[name]) if name in SAME_TYPES else made(name))
    return found


def __dir__() -> Listing[str]:
    return sorted({*READY, *SAME_TYPES, *by_name("types", "(")})
