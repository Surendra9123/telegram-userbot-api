# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

import enum
from typing import Any, Dict, List

from .rows import by_name


class AutoName(enum.Enum):
    def __repr__(self) -> str:
        return f"pyrogram.enums.{self}"


def value_of(word: str) -> Any:
    name, is_other, value = word.partition("=")
    return name, None if value == "None" else int(value) if value.isdecimal() else value if is_other else name.lower()


def __getattr__(name: str) -> Any:
    if name == "__all__":
        return sorted(by_name("enums"))
    row = by_name("enums").get(name)
    if row is None:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    made = AutoName(name, [value_of(word) for word in row.split(" ")[1:]], module=__name__)
    made.__doc__ = f"The values of {name}."
    globals()[name] = made
    return made


def __dir__() -> List[str]:
    return sorted({"AutoName", *by_name("enums")})


def known(name: str) -> Dict[Any, Any]:
    return __getattr__(name)._value2member_map_ if name not in globals() else globals()[name]._value2member_map_
