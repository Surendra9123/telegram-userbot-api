# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

from functools import lru_cache
from pathlib import Path
from typing import Dict, Tuple

FOLDER = Path(__file__).with_name("tables")


@lru_cache(maxsize=None)
def rows(table: str) -> Tuple[str, ...]:
    return tuple((FOLDER / f"{table}.txt").read_text(encoding="utf-8").splitlines())


@lru_cache(maxsize=None)
def by_name(table: str, end: str = " ") -> Dict[str, str]:
    return {row.partition(end)[0]: row for row in rows(table)}
