# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import importlib
import inspect
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any, Callable, Dict, Generic, Iterable, List, Optional, Sequence, Tuple, Type, TypeVar, Union

from .engine import ApiError, Params
from .filters import field, is_async, made, wants

if TYPE_CHECKING:
    from .client import Client

F = TypeVar("F", bound=Callable[..., Any])
A = TypeVar("A", bound="Actions")


class Handler:
    kinds: Tuple[str, ...] = ()
    shape = ""

    def __init__(self, callback: Optional[Callable[..., Any]], filters: Optional[Callable[..., Any]] = None):
        if callback is not None and not callable(callback):
            raise TypeError(f"{callback!r} is not a function.")
        self.callback, self.filters = callback, None if filters is None else made(filters)
        self.count, self.waits = wants(callback, 2) if callback else 0, is_async(callback)
        self.simple = not self.waits and (self.filters is None or self.filters.simple)
        self.actions: List[Tuple[str, Dict[str, Any]]] = []

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {getattr(self.callback, '__name__', self.callback)}>"

    def given(self, client: "Client", update: Any) -> Tuple[Any, ...]:
        return (client, update)[2 - self.count:]

    def wish(self, client: "Client", number: int, group: int) -> Dict[str, Any]:
        actions = [{"method": method, "params": Params(client._styled(params)).ready} for method, params in self.actions]
        return {"id": number, "group": group, "kinds": self.kinds, "filter": self.filters and self.filters.rule, "actions": actions}


class LifeHandler(Handler):
    def given(self, client: "Client", update: Any) -> Tuple[Any, ...]:
        return (client,)[:self.count]


class StartHandler(LifeHandler):
    pass


class StopHandler(LifeHandler):
    pass


class ConnectHandler(LifeHandler):
    kinds = ("connection",)

    def __init__(self, callback: Callable[..., Any]):
        super().__init__(callback, field("is_connected", True))


class DisconnectHandler(LifeHandler):
    kinds = ("connection",)

    def __init__(self, callback: Callable[..., Any]):
        super().__init__(callback, field("is_connected", False))


class ErrorHandler(Handler):
    def __init__(self, callback: Callable[..., Any], exceptions: Union[None, Type[Exception], Iterable[Type[Exception]]] = None, filters: Optional[Callable[..., Any]] = None):
        super().__init__(callback, filters)
        self.count = wants(callback, 3)
        self.exceptions = (Exception,) if exceptions is None else (exceptions,) if isinstance(exceptions, type) else tuple(exceptions)

    def given(self, client: "Client", update: Any) -> Tuple[Any, ...]:
        problem, update = update
        return (problem,) if self.count == 1 else (client, problem, update)[:self.count]


class Actions:
    def __init__(self, client: "Optional[Client]", kind: Type[Handler], filters: Any = None, group: int = 0):
        self._client, self._kind, self._filters, self._group = client, kind, filters, group
        self._handler: Optional[Handler] = None
        self.handlers: List[Tuple[Handler, int]] = []

    def __call__(self, callback: F) -> F:
        handler = self._kind(callback, self._filters)
        if self._client:
            self._client.add_handler(handler, self._group)
        else:
            callback.handlers = [*getattr(callback, "handlers", []), (handler, self._group)]
        return callback

    def call(self: A, method: str, /, **params: Any) -> A:
        return self._act(method, {}, **params)

    def _act(self: A, method: str, more: Dict[str, Any], /, **params: Any) -> A:
        params.update(more)
        tried = Params(params)
        if tried.folders or tried.streams:
            tried.clean()
            raise ApiError("An action needs the path, link or file_id of a file, not its content.")
        to = params.get("chat_id")
        if self._handler is None:
            self._handler = self._kind(None, self._filters)
            self.handlers.append((self._handler, self._group))
            if self._client:
                self._client.add_handler(self._handler, self._group)
        self._handler.actions += [(method, {**params, "chat_id": one}) for one in (to if isinstance(to, (list, tuple, set)) else [to])]
        if self._client:
            self._client._listen()
        return self


class Placing(Generic[A]):
    def __init__(self, client: "Optional[Client]", event: "Event[A]"):
        self._client, self._event = client, event

    def __call__(self, filters: Any = None, group: int = 0) -> A:
        return self._event.actions(self._client, self._event.handler, filters, group)


class Event(Generic[A]):
    def __init__(self, handler: Type[Handler], actions: Type[A]):
        self.handler, self.actions = handler, actions

    def __get__(self, client: "Optional[Client]", owner: Any = None) -> Placing[A]:
        return Placing(client, self)


class Registering:
    def __init__(self, client: "Optional[Client]", make: Callable[..., Handler]):
        self._client, self._make = client, make

    def __call__(self, *given: Any, group: int = 0, **named: Any) -> Callable[[F], F]:
        return Actions(self._client, lambda callback, _: self._make(callback, *given, **named), group=group)


class Life:
    def __init__(self, handler: Callable[..., Handler]):
        self.handler = handler

    def __get__(self, client: "Optional[Client]", owner: Any = None) -> Registering:
        return Registering(client, self.handler)


def plugins(given: Union[str, Dict[str, Any]]) -> Iterable[Tuple[Handler, int]]:
    about = {"root": given} if isinstance(given, str) else given
    folder = Path(about["root"]).resolve()
    if not folder.is_dir():
        folder = Path(*about["root"].split(".")).resolve()
    if not folder.is_dir():
        raise ApiError(f"There is no folder {folder} with plugins.")
    if str(folder.parent) not in sys.path:
        sys.path.insert(0, str(folder.parent))
    only: Sequence[str] = about.get("include") or []
    without: Sequence[str] = about.get("exclude") or []
    seen = set()
    for path in sorted(folder.rglob("*.py")):
        parts = path.relative_to(folder).with_suffix("").parts
        inside = ".".join(parts[:-1] if parts[-1] == "__init__" else parts)
        listed = lambda names: any(inside == name or inside.startswith(name + ".") for name in names)
        if only and not listed(only) or listed(without):
            continue
        for one in list(vars(importlib.import_module(".".join(filter(None, (folder.name, inside))))).values()):
            placed = one.handlers if isinstance(one, Actions) or inspect.isfunction(one) and hasattr(one, "handlers") else []
            for handler, group in placed:
                if id(handler) not in seen:
                    seen.add(id(handler))
                    yield handler, group
