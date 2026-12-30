# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

from typing import Any, Dict

__all__ = ["Auth", "Session"]


class Auth:
    def __init__(self, client: Any, dc_id: int, *_: Any, **__: Any) -> None:
        self.client, self.dc_id = client, dc_id

    async def create(self) -> bytes:
        return b""


class Session:
    def __init__(self, client: Any, dc_id: int, *_: Any, **__: Any) -> None:
        self.client, self.dc_id = client, int(dc_id)

    async def start(self) -> None:
        pass

    async def stop(self) -> None:
        pass

    async def invoke(self, query: Any, retries: Any = None, timeout: Any = None, sleep_threshold: Any = None, retry_delay: Any = None) -> Any:
        return await self.client._ask_raw(query, retries, timeout, sleep_threshold, self.dc_id)


class Sessions(Dict[int, Session]):
    def __init__(self, client: Any) -> None:
        super().__init__()
        self.client = client

    def __missing__(self, dc_id: int) -> Session:
        made = self[dc_id] = Session(self.client, dc_id)
        return made

    def get(self, dc_id: int, _: Any = None) -> Session:  # type: ignore[override]
        return self[dc_id]
