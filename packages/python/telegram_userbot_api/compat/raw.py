# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import base64
import json
import sys
from functools import lru_cache
from types import ModuleType
from typing import Any, Dict, List as Listing, Optional

from . import rows as tables
from .constants import OTHER_FIELD_NAMES, SECRET_FIELDS

_made: Dict[str, Any] = {}


@lru_cache(maxsize=None)
def rows() -> str:
    return "\n" + (tables.FOLDER / "raw.txt").read_text(encoding="utf-8")


def big(name: str) -> str:
    space, dot, last = name.rpartition(".")
    return f"{space}{dot}{last[:1].upper()}{last[1:]}"


def small(name: str) -> str:
    space, dot, last = name.rpartition(".")
    return f"{space}{dot}{last[:1].lower()}{last[1:]}"


class List(list):
    def __str__(self) -> str:
        return json.dumps(self, indent=4, default=TLObject.default, ensure_ascii=False)

    def __repr__(self) -> str:
        return f"pyrogram.raw.core.List([{','.join(map(repr, self))}])"


class TLObject:
    QUALNAME = "Base"
    _name = ""
    _fields: Dict[str, str] = {}

    def __init__(self, **given: Any) -> None:
        for name in given:
            if name not in self._fields:
                raise TypeError(f"{type(self).__name__}.__init__() got an unexpected keyword argument {name!r}")
        self.__dict__.update((name, given.get(name)) for name in self._fields)

    @staticmethod
    def default(value: Any) -> Any:
        if not isinstance(value, TLObject):
            return repr(value)
        return {"_": value.QUALNAME, **{name: "*" * 9 if name in SECRET_FIELDS else one for name, one in value.__dict__.items() if one is not None}}

    def __str__(self) -> str:
        return json.dumps(self, indent=4, default=TLObject.default, ensure_ascii=False)

    def __repr__(self) -> str:
        return f"pyrogram.raw.{self.QUALNAME}({', '.join(f'{name}={value!r}' for name, value in self.__dict__.items() if value is not None)})"

    def __eq__(self, other: object) -> bool:
        return type(other) is type(self) and self.__dict__ == other.__dict__

    __hash__ = None  # type: ignore[assignment]

    def __reduce__(self) -> Any:
        return again, (self.QUALNAME, self.__dict__)


def made(qualname: str) -> Any:
    if qualname in _made:
        return _made[qualname]
    kind, _, name = qualname.partition(".")
    start = f"\n{kind[0]} {small(name)} "
    text = rows()
    at = text.find(start)
    if at < 0:
        return None
    fields = text[at + len(start) : text.index("\n", at + 1)].split()
    known = {OTHER_FIELD_NAMES.get(word.rstrip("!?"), word.rstrip("!?")): word[len(word.rstrip("!?")) :] for word in fields}
    there = {"QUALNAME": qualname, "_name": small(name), "_fields": known, "__module__": f"{__name__}.{qualname.rpartition('.')[0]}", "__doc__": f"{small(name)} of Telegram, with the fields {', '.join(known) or 'none'}."}
    _made[qualname] = type(name.rpartition(".")[2], (TLObject,), there)
    return _made[qualname]


def again(qualname: str, about: Dict[str, Any]) -> TLObject:
    return made(qualname)(**about)


def read(value: Any) -> Any:
    if isinstance(value, list):
        return List(read(one) for one in value)
    if not isinstance(value, dict) or "_" not in value:
        return value
    kind = made(f"types.{big(value['_'])}")
    if kind is None:
        return value
    out = kind.__new__(kind)
    for name, mark in kind._fields.items():
        found = value.get("self" if name == "is_self" else "from" if name == "is_from" else name)
        if mark == "?":
            found = bool(found)
        elif mark == "!" and found is not None:
            found = base64.b64decode(found) if isinstance(found, str) else [base64.b64decode(one) for one in found]
        else:
            found = read(found)
        out.__dict__[name] = found
    return out


def written(value: Any) -> Any:
    if isinstance(value, TLObject):
        out = {"_": value._name}
        for name, one in value.__dict__.items():
            if one is not None and not (value._fields.get(name) == "?" and not one):
                out["self" if name == "is_self" else "from" if name == "is_from" else name] = written(one)
        return out
    if isinstance(value, (bytes, bytearray)):
        return base64.b64encode(value).decode()
    if isinstance(value, (list, tuple, set)):
        return [written(one) for one in value]
    return value


class Space(ModuleType):
    def __init__(self, name: str, inside: str) -> None:
        super().__init__(name, f"The {inside.replace('.', ' of ')} of Telegram's own interface.")
        self.__dict__.update(_inside=inside, __path__=[])

    def __getattr__(self, name: str) -> Any:
        if name == "__all__":
            return dir(self)
        if name.startswith("_"):
            raise AttributeError(f"module {self.__name__!r} has no attribute {name!r}")
        found = made(f"{self.__dict__['_inside']}.{name}")
        if found is None:
            raise AttributeError(f"module {self.__name__!r} has no attribute {name!r}")
        self.__dict__[name] = found
        return found

    def __dir__(self) -> Listing[str]:
        kind, _, space = self.__dict__["_inside"].partition(".")
        names = [line[2:].split(" ", 1)[0] for line in rows().splitlines() if line.startswith(kind[0] + " ")]
        parts = [name for name, one in self.__dict__.items() if isinstance(one, Space)]
        return sorted([*parts, *(big(name).rpartition(".")[2] for name in names if name.rpartition(".")[0] == space)])


class Base(ModuleType):
    def __getattr__(self, name: str) -> Any:
        if name.startswith("_"):
            raise AttributeError(name)
        return TLObject if name[:1].isupper() else self


def space(kind: str) -> Space:
    whole = Space(f"{__name__}.{kind}", kind)
    sys.modules[whole.__name__] = whole
    head = next(line for line in rows().splitlines() if line.startswith(f"{kind[0]}: "))
    for name in head[3:].split():
        part = Space(f"{whole.__name__}.{name}", f"{kind}.{name}")
        sys.modules[part.__name__] = whole.__dict__[name] = part
    return whole


__all__ = ["base", "core", "functions", "types"]
__path__: Listing[str] = []
types, functions = space("types"), space("functions")
base = Base(f"{__name__}.base")
core = ModuleType(f"{__name__}.core")
core.__dict__.update(TLObject=TLObject, List=List, __path__=[])
all = ModuleType(f"{__name__}.all")
all.__dict__["layer"] = int(rows()[1:].split("\n", 1)[0])
sys.modules.update({one.__name__: one for one in (base, core, all)})


def type_of(given: Any) -> str:
    known = small(given) if isinstance(given, str) and made(f"types.{big(given)}") else given._name if getattr(given, "QUALNAME", "").startswith("types.") else None
    if not known:
        raise TypeError(f"raw_updates needs types of raw.types or their names, not {given!r}.")
    return known


def method_of(query: Any) -> Optional[str]:
    return query._name if isinstance(query, TLObject) and query.QUALNAME.startswith("functions.") else None
