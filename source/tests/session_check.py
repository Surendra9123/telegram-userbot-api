# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, os, sys
from importlib import import_module

lib, text, leave = sys.argv[1], sys.argv[2], sys.argv[3:] == ["leave"]
Client = import_module(lib).Client


async def main():
    app = Client("somebody", session_string=text, **({"in_memory": True} if lib != "telegram_userbot_api" else {}))
    await app.start()
    me = app.me
    sent = await app.send_message("@ben_b", f"with {lib}")
    out = await app.export_session_string(**({"remove": True} if leave else {}))
    print("NOTE " + json.dumps(["done", [me.id, bool(me.is_bot), sent.text, out, bool(getattr(app, "is_connected", None))]]) + "\n", end="", flush=True)
    if not leave or lib == "telegram_userbot_api":
        await app.stop()


asyncio.run(main())
