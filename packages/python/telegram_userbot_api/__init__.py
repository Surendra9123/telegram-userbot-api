# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

from importlib import import_module
from typing import TYPE_CHECKING, Any, List

if TYPE_CHECKING:
    from . import filters, handlers, types
    from .client import Client, compose
    from .objects import ContinuePropagation, StopPropagation
    from .program import ApiError, FloodWait, OutcomeUnknown
    from .types import Chat, Message, User

HOMES = {"Client": "client", "compose": "client", "ApiError": "program", "FloodWait": "program", "OutcomeUnknown": "program", "ContinuePropagation": "objects", "StopPropagation": "objects", "Chat": "types", "Message": "types", "User": "types"}
__all__ = ["ApiError", "Chat", "Client", "ContinuePropagation", "FloodWait", "Message", "OutcomeUnknown", "StopPropagation", "User", "compose", "filters", "handlers", "types"]


def __getattr__(name: str) -> Any:
    if name in HOMES:
        found = getattr(import_module("." + HOMES[name], __name__), name)
    elif name in ("client", "engine", "events", "filters", "handlers", "methods", "objects", "program", "types", "compat"):
        found = import_module("." + name, __name__)
    else:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    globals()[name] = found
    return found


def __dir__() -> List[str]:
    return sorted({*globals(), *__all__})
