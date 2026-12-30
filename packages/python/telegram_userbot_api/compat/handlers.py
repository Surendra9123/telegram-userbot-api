# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import inspect
from typing import Any, Callable, Dict, Tuple

from .constants import HANDLER_KINDS


def is_async(work: Any) -> bool:
    return inspect.iscoroutinefunction(work) or inspect.iscoroutinefunction(getattr(work, "__call__", None))


async def run(client: Any, work: Callable[..., Any], *given: Any) -> Any:
    known = getattr(work, "_is_async", None)
    if is_async(work) if known is None else known:
        return await work(*given)
    found = await asyncio.get_running_loop().run_in_executor(client.executor, work, *given)
    return await found if inspect.isawaitable(found) else found


class Handler:
    kinds: Tuple[str, ...] = ()

    def __init__(self, callback: Callable[..., Any], filters: Any = None) -> None:
        self.callback, self.filters = callback, filters

    async def check(self, client: Any, update: Any) -> bool:
        if self.filters is None:
            return True
        fast = getattr(self.filters, "fast", None)
        if fast is not None:
            return bool(fast(client, update))
        return bool(await run(client, self.filters, client, update)) if callable(self.filters) else True


for _name, _kinds in HANDLER_KINDS.items():
    globals()[_name + "Handler"] = type(_name + "Handler", (Handler,), {"kinds": _kinds, "__module__": __name__, "__doc__": f"Handles {_name}."})


def _error(self: Any, callback: Callable[..., Any], exceptions: Any = None, filters: Any = None) -> None:
    Handler.__init__(self, callback, filters)
    self.exceptions = tuple(exceptions) if isinstance(exceptions, (list, tuple, set)) else (exceptions or Exception,)


globals()["ErrorHandler"].__init__ = _error


__all__ = [_name for _name in globals() if _name.endswith("Handler")]


def __getattr__(name: str) -> Any:
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
