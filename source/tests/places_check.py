# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, sys
from importlib import import_module

lib, name, given, paths = sys.argv[1], sys.argv[2], json.loads(sys.argv[3]), json.loads(sys.argv[4])
Client = import_module(lib).Client


async def main():
    app = Client(name, **given)
    await app.start()
    sent = await app.send_document("me", "photo.jpg")
    load = app.download if lib == "telegram_userbot_api" else app.download_media
    found = [str(await load(sent, *([path] if path else []))) for path in paths]
    print("NOTE " + json.dumps(["done", [app.me.id, found]]) + "\n", end="", flush=True)
    await app.stop()


asyncio.run(main())
