# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import json
import os
from typing import IO, Any, AsyncIterable, Callable, Dict, Iterable, List, Optional, TypeVar, Union

from .constants import OTHER_NAMES

T = TypeVar("T")
Who = Union[int, str]
InputFile = Union[str, os.PathLike[str], bytes, IO[bytes], Iterable[bytes], AsyncIterable[bytes]]
Progress = Callable[[int, int], Any]
KINDS: Dict[str, type] = {}


class StopPropagation(Exception):
    pass


class ContinuePropagation(Exception):
    pass


class Many(List[T]):
    def __await__(self):
        return self
        yield


class Object:
    _fields: Dict[str, str] = {}
    command: Optional[List[str]] = None
    matches: Any = None

    def __init_subclass__(cls, **more):
        super().__init_subclass__(**more)
        KINDS[cls.__name__] = cls

    def __init__(self, data: Dict[str, Any], client: Any = None):
        self.__dict__.update(_data=data, _client=client)

    def __await__(self):
        return self
        yield

    def __getattr__(self, name: str) -> Any:
        if name.startswith("_"):
            raise AttributeError(name)
        there = OTHER_NAMES.get(name, name)
        if there in self._data:
            value = shaped(self._data[there], self._fields.get(there, ""), self._client)
        elif there in self._fields:
            value = None
        else:
            problem = AttributeError(f"{type(self).__name__} has no {name!r}, it has: {', '.join(self._names())}")
            problem.name, problem.obj = name, self
            raise problem
        self.__dict__[name] = value
        return value

    def __getitem__(self, name: str) -> Any:
        if name not in self._data:
            raise KeyError(name)
        return shaped(self._data[name], self._fields.get(name, ""), self._client)

    def __contains__(self, name: str) -> bool:
        return name in self._data

    def __dir__(self):
        return [*super().__dir__(), *self._names()]

    def __repr__(self) -> str:
        return json.dumps(self._data, indent=2, ensure_ascii=False)

    def _names(self) -> List[str]:
        shown = {there: name for name, there in OTHER_NAMES.items()}
        return sorted(shown.get(name, name) for name in {*self._data, *self._fields})

    def stop_propagation(self) -> None:
        raise StopPropagation

    def continue_propagation(self) -> None:
        raise ContinuePropagation

    def get(self, name: str, default: Any = None) -> Any:
        return self[name] if name in self else default

    def to_dict(self) -> Dict[str, Any]:
        return self._data


def shaped(value: Any, kind: str, client: Any) -> Any:
    if isinstance(value, list):
        return Many(shaped(one, kind[:-2], client) for one in value)
    if isinstance(value, dict):
        return KINDS.get(kind, Object)(value, client)
    return value


class User_(Object):
    @property
    def full_name(self) -> str:
        return " ".join(part for part in (self.first_name, self.last_name) if part)

    def ask(self, text: str, filters: Any = None, timeout: Optional[float] = None, **more: Any) -> Any:
        return self._client.ask(self.id, text, filters, timeout, **more)


class Chat_(Object):
    @property
    def full_name(self) -> str:
        return self.title or " ".join(part for part in (self.first_name, self.last_name) if part)

    def ask(self, text: str, filters: Any = None, timeout: Optional[float] = None, **more: Any) -> Any:
        return self._client.ask(self.id, text, filters, timeout, **more)


class Message_(Object):
    @property
    def id(self) -> int:
        return self.message_id

    @property
    def is_mine(self) -> bool:
        sender = self.from_user
        return bool(self.outgoing) or bool(sender and self._client.me and sender.id == self._client.me.id)

    def ask(self, text: str, filters: Any = None, timeout: Optional[float] = None, **more: Any) -> Any:
        from .filters import all, user
        sender = None if self.is_mine else self.from_user
        return self._client.ask(self.chat.id, text, (filters or all) & user(sender.id) if sender else filters, timeout, **more)

    def download(self, path: Optional[Union[str, "os.PathLike[str]"]] = None, progress: Optional[Progress] = None) -> Any:
        return self._client.download(self, path, progress)

    def stream(self, offset: int = 0, limit: int = 0) -> Any:
        return self._client.stream(self, offset, limit)
