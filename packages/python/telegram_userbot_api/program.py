# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import os
import subprocess
from pathlib import Path
from typing import Any, Dict, Optional

HERE = Path(__file__).resolve().parent


class ApiError(Exception):
    proxy_refused = False

    def __init__(self, description: str, code: int = 0, retry_after: Optional[int] = None):
        super().__init__(description)
        self.description, self.code, self.retry_after = description, code, retry_after


class FloodWait(ApiError):
    pass


class OutcomeUnknown(ApiError):
    pass


def place(path: Any) -> Path:
    given = Path(path)
    return given if given.exists() else given.expanduser()


def program_path() -> str:
    name = "userbot_api.exe" if os.name == "nt" else "userbot_api"
    path = os.environ.get("USERBOT_API_PROGRAM") or HERE / "bin" / name
    if not os.path.isfile(path):
        raise ApiError(f"The program is missing; it should be at {path}. Install the package again with --force-reinstall: https://surendra9123.github.io/telegram-userbot-api/python/")
    return str(path)


def quiet_start() -> Dict[str, Any]:
    return {"creationflags": subprocess.CREATE_NO_WINDOW} if os.name == "nt" else {}
