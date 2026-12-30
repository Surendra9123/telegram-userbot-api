# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, os, sys, time
from importlib import import_module

lib, text = sys.argv[1:]
there = import_module(lib)
is_compat = lib.endswith("compat")
app = there.Client("cancel", session_string=text)


def note(name, value=None):
    print("NOTE " + json.dumps([name, value]) + "\n", end="", flush=True)


async def begun(name):
    while not os.path.exists(name + ".part"):
        await asyncio.sleep(0.01)


async def ended(name, work):
    began, got = time.time(), None
    try:
        got = await work
    except BaseException as problem:
        got = type(problem).__name__
    if not is_compat:
        await asyncio.sleep(0.3)
    note(name, [got, [one for one in sorted(os.listdir("files")) if one != "whole.bin"], time.time() - began < 2])
    await asyncio.sleep(1)


async def cancelled(name, work):
    task = asyncio.ensure_future(work)
    await begun(name)
    task.cancel()
    return await task


def stop(now, size):
    if now > 1 << 20:
        app.stop_transmission()


async def tests(message):
    os.makedirs("files", exist_ok=True)
    place = os.path.abspath("files") + "/"
    load = message.download if is_compat else lambda path, **more: app.download(message, path)
    await ended("cancel", cancelled(place + "a.bin", load(place + "a.bin")))
    await ended("limit", asyncio.wait_for(load(place + "b.bin"), 0.5))
    if is_compat:
        await ended("stop", load(place + "c.bin", progress=stop))
        await ended("watched", cancelled(place + "d.bin", load(place + "d.bin", progress=lambda now, size: None)))
        await ended("memory", asyncio.wait_for(load("e.bin", in_memory=True), 0.5))
    note("whole", os.path.getsize(await load(place + "whole.bin")))


if is_compat:
    app.add_handler(there.handlers.MessageHandler(lambda _, message: tests(message), there.filters.document))
else:
    app.on_message(lambda message: bool(message.document))(tests)


async def main():
    await app.start()
    note("up")
    await asyncio.to_thread(sys.stdin.readline)
    await app.stop()


asyncio.run(main())
