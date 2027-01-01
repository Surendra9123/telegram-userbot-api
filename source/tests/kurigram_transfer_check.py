# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, io, json, os, sys, time
from importlib import import_module

lib, text = sys.argv[1:]
there = import_module(lib)
app = there.Client("transfer", api_id=12345, api_hash="0123456789abcdef" * 2, session_string=text, workdir=".")
messages = asyncio.Queue()


def note(name, value=None):
    print("NOTE " + json.dumps([name, value]) + "\n", end="", flush=True)


class Steps(list):
    def plain(self, done, total, *more):
        self.append([done, total, *more])

    async def later(self, done, total, *more):
        await asyncio.sleep(0.01)
        self.append([done, total, *more])


def shown(steps, *more):
    return [steps == sorted(steps), steps[-1:], len(steps) > 2, all(one[2:] == list(more) for one in steps)]


def enough(done, total):
    if done > 2 << 20:
        app.stop_transmission()


def at_the_end(done, total):
    if done == total:
        app.stop_transmission()


async def tests():
    message = await messages.get()
    steps = Steps()
    path = await message.download("here/whole.bin", progress=steps.plain, progress_args=("a", 1))
    data = open(path, "rb").read()
    note("downloaded", [len(data), shown(steps, "a", 1)])
    held = await app.download_media(message, in_memory=True, progress=(steps := Steps()).later)
    note("held", [held.name, held.getvalue() == data, shown(steps)])
    parts = [part async for part in app.stream_media(message)]
    note("stream", [b"".join(parts) == data, [len(part) for part in parts]])
    step = 1 << 20
    for limit, offset in ((3, 0), (0, 24), (2, 5), (0, -2), (1, -3), (0, 99)):
        found = b"".join([part async for part in app.stream_media(message, limit=limit, offset=offset)])
        begin = (offset if offset >= 0 else 26 + offset) * step
        note("part", [limit, offset, len(found), found == data[begin:begin + (limit * step or len(data))]])

    async def sent(name, method, *given, **more):
        steps = Steps()
        answer = await getattr(app, method)("me", *given, progress=steps.later, progress_args=(name,), **more)
        note(name, [type(answer).__name__, shown(steps, name)])
    await sent("path", "send_document", path)
    own = io.BytesIO(data[:-1])
    own.name = "own.bin"
    await sent("bytes", "send_document", own, thumb=io.BytesIO(b"\xff\xd8 small"))
    note("again", str((await app.send_document("me", message.document.file_id, progress=steps.plain)).document.file_size))
    with open("copy.bin", "wb") as file:
        file.write(data[:-2])
    await asyncio.sleep(0.2)
    note("stopped", await app.send_document("me", "copy.bin", progress=enough))
    note("stopped download", await message.download("here/other.bin", progress=enough))
    note("stopped memory", await message.download(in_memory=True, progress=enough))
    note("stopped late", [await message.download("here/late.bin", progress=at_the_end), await message.download(in_memory=True, progress=at_the_end)])
    saved = await app.save_file("copy.bin", progress=(steps := Steps()).plain)
    note("saved", [type(saved).__name__, saved.parts, saved.name, shown(steps)])
    os.utime("copy.bin")
    await asyncio.sleep(0.2)
    began = asyncio.Event()

    async def begin(done, total):
        began.set()
    task = asyncio.ensure_future(app.send_document("me", "copy.bin", progress=begin))
    await began.wait()
    task.cancel()
    try:
        await task
    except asyncio.CancelledError:
        note("cancelled")
    await asyncio.sleep(0.5)
    note("left", sorted(os.listdir("here")))


async def main():
    async def got(_, message):
        await messages.put(message)
    app.add_handler(there.handlers.MessageHandler(got, there.filters.document))
    await app.start()
    note("up")
    await tests()
    await app.stop()
    note("end")


asyncio.run(main())
