# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, hashlib, inspect, io, json, os, subprocess, sys, threading, time

from telegram_userbot_api import ApiError, Client, filters

is_async, text = sys.argv[1] == "async", sys.argv[2]
app = Client("transfer", session_string=text)
sha = lambda data: hashlib.sha256(data).hexdigest()
found = threading.Event()
messages = []


def note(name, value=None):
    print("NOTE " + json.dumps([name, value]) + "\n", end="", flush=True)


@app.on_message(filters.document)
def keep(message):
    messages.append(message)
    found.set()


async def got(work):
    return await work if inspect.isawaitable(work) else work


async def joined(pieces, most=0):
    out = []
    if is_async:
        async for piece in pieces:
            out.append(piece)
            if most and len(out) == most:
                break
    else:
        for piece in pieces:
            out.append(piece)
            if most and len(out) == most:
                break
    return out


class Steps(list):
    def __call__(self, done, total):
        self.append([done, total])

    async def later(self, done, total):
        await asyncio.sleep(0.05)
        self.append([done, total])


def cut(data, size=70_001):
    for at in range(0, len(data), size):
        yield data[at:at + size]
        yield b""


async def cut_later(data):
    for piece in cut(data):
        await asyncio.sleep(0)
        yield piece


async def failed(work):
    try:
        await got(work() if callable(work) else work)
        return "nothing"
    except (Exception, asyncio.CancelledError) as problem:
        return [type(problem).__name__, str(problem)]


def broken(data):
    yield from cut(data)
    raise RuntimeError("the source has ended too early")


class Half:
    def __init__(self, data, later):
        self.data, self.later, self.name = io.BytesIO(data), later, "half.bin"

    def read(self, size):
        data = self.data.read(size // 3)

        async def answer():
            await asyncio.sleep(0)
            return data
        return answer() if self.later else data


async def tests():
    await got(asyncio.to_thread(found.wait) if is_async else found.wait())
    message = messages[0]
    steps = Steps()
    path = await got(message.download(progress=steps))
    data = open(path, "rb").read()
    note("downloaded", [sha(data), steps])

    whole = await joined(message.stream())
    note("stream", [sha(b"".join(whole)), max(map(len, whole)), len(whole)])
    middle = await joined(app.stream(message.document.file_id, offset=1_500_000, limit=3_000_000))
    note("middle", [b"".join(middle) == data[1_500_000:4_500_000], len((await joined(message.stream(), 2))), b"".join(await joined(message.stream(len(data) - 5, 100))) == data[-5:], await joined(message.stream(len(data), 100))])

    ends = ((-5, 0, data[-5:]), (-5, 5, data[-5:]), (-5, 3, data[-5:-2]), (-5, 99, data[-5:]), (-(2 << 20) - 3, 0, data[-(2 << 20) - 3:]), (-(3 << 20), (1 << 20) + 9, data[-(3 << 20):-(2 << 20) + 9]), (-len(data) - 7, 9, data[:9]), (-1, 0, data[-1:]))
    note("from the end", [b"".join(await joined(message.stream(offset, limit))) == wanted for offset, limit, wanted in ends])
    note("wrong limit", await failed(lambda: joined(message.stream(limit=-1))))

    async def sent(name, document, **more):
        steps = Steps()
        answer = await got(app.send_document("me", document, progress=steps.later if name == "path" else steps, **more))
        note(name, [answer.document.file_name, answer.document.file_size, steps])
        return answer
    await sent("path", path, thumbnail=b"\xff\xd8 small")
    await sent("generator", cut(data), file_name="made.bin")
    await sent("half", Half(data, is_async))
    await sent("later", cut_later(data) if is_async else cut(data))
    cat = subprocess.Popen(["cat", path], stdout=subprocess.PIPE)
    await sent("process", cat.stdout, file_name="cat.bin")
    cat.wait()
    await sent("passed on", message.stream(), file_name="passed.bin")
    await sent("small", cut(data[:10 << 20], 1 << 20), file_name="small.bin")
    photo = await got(app.send_photo("me", cut(b"\xff\xd8" + data[:9000], 1000), caption="streamed"))
    note("photo", [photo.caption, len(photo.photo) > 0])
    album = await got(app.send_media_group("me", [{"type": "document", "media": cut(data)}, {"type": "document", "media": path}], progress=(steps := Steps())))
    note("album", [[one.document.file_size for one in album], steps])

    note("broken", await failed(lambda: app.send_document("me", broken(data))))
    note("empty", await failed(lambda: app.send_document("me", iter(()))))
    note("words", await failed(lambda: app.send_document("me", iter(["words"]))))

    def enough(done, total):
        if done > 2 << 20:
            raise ValueError("enough")
    for name, work in (("stopped", lambda: app.send_document("me", path + ".copy", progress=enough)), ("stopped stream", lambda: app.send_document("me", cut(data), progress=enough)), ("stopped download", lambda: message.download("other.bin", progress=enough))):
        with open(path + ".copy", "wb") as file:
            file.write(data[:-1])
        await asyncio.sleep(0.2) if is_async else time.sleep(0.2)
        note(name, await failed(work))

    def slow(done, total):
        time.sleep(0.4)
        slow.steps.append([done, total])
    slow.steps = []
    await got(message.download("slow.bin", progress=slow))
    note("slow", slow.steps)
    if is_async:
        async def endless():
            for piece in cut(data):
                yield piece
            await asyncio.sleep(1000)
        for name, document in (("cancelled", path + ".copy"), ("cancelled stream", endless())):
            os.path.exists(path + ".copy") and os.utime(path + ".copy")
            await asyncio.sleep(0.2)
            begun = asyncio.Event()
            task = asyncio.ensure_future(app.send_document("me", document, progress=lambda done, total: app._loop.call_soon_threadsafe(begun.set)))
            await begun.wait()
            task.cancel()
            note(name, await failed(task))
            await asyncio.sleep(0.5)
    note("folders", [name for name in os.listdir(os.environ["TMPDIR"]) if name.startswith("telegram_userbot_api_")])
    note("threads", [one.name for one in threading.enumerate() if one.name in ("upload", "progress")])


if is_async:
    async def main():
        async with app:
            note("up")
            await tests()
    asyncio.run(main())
else:
    with app:
        note("up")
        try:
            tests().send(None)
        except StopIteration:
            pass
note("end")
