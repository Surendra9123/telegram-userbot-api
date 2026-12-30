# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import sys

from . import enums, errors, filters, handlers, raw, session, types
from .bound import ContinuePropagation, StopPropagation
from .client import Client, StopTransmission, compose, idle

__version__ = "2.2.28"
__license__ = "MIT"
__all__ = ["Client", "ContinuePropagation", "StopPropagation", "StopTransmission", "as_pyrogram", "compose", "enums", "errors", "filters", "handlers", "idle", "raw", "session", "types"]


def as_pyrogram() -> None:
    for name, module in list(sys.modules.items()):
        if name == __name__ or name.startswith(__name__ + "."):
            sys.modules["pyrogram" + name[len(__name__) :]] = module
    Client.__module__ = "pyrogram.client"
