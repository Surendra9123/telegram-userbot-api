# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, random, sys, time
from telegram_userbot_api import Client, filters

text, way = sys.argv[1:]
app = Client(way, session_string=text, in_order=way != "usual")


def note(name, value=None):
    print("NOTE " + json.dumps([name, value]) + "\n", end="", flush=True)


def pause_for(message):
    return {"slow": 1, "long": 3}.get(message.text) or random.random() / 50


if way in ("later", "closed"):
    @app.on_message(filters.incoming & filters.regex("^order"))
    async def order(message):
        note("asked", (await message.ask("Which size?", timeout=20)).text)

    @app.on_message(filters.incoming & filters.regex("^hurry"))
    async def hurry(message):
        try:
            note("hurried", (await message.ask("Quick?", timeout=0.5)).text)
        except Exception as problem:
            note("hurried", type(problem).__name__)

    @app.on_message(filters.incoming)
    async def got(message):
        await asyncio.sleep(pause_for(message))
        note("got", [message.chat.id, message.text])
else:
    @app.on_message(filters.incoming & filters.regex("^order"))
    def order(message):
        note("asked", message.ask("Which size?", filters.create(lambda answer: len(answer.text) == 1), timeout=20).text)

    @app.on_message(filters.incoming & filters.regex("^hurry"))
    def hurry(message):
        try:
            note("hurried", message.ask("Quick?", timeout=0.5).text)
        except Exception as problem:
            note("hurried", type(problem).__name__)

    @app.on_message(filters.incoming)
    def got(message):
        time.sleep(pause_for(message))
        note("got", [message.chat.id, message.text])

async def left_open():
    await app.start()
    note("up")
    await asyncio.to_thread(sys.stdin.readline)


if way == "closed":
    asyncio.run(left_open())
else:
    app.start()
    note("up")
    sys.stdin.readline()
    app.stop()
time.sleep(3.5)
note("down")
