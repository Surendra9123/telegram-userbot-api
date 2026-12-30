# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, hashlib, io, json, os, sys, time
from importlib import import_module

lib, text, *ids = sys.argv[1:]
Client, filters = (getattr(import_module(lib), name) for name in ("Client", "filters"))
functions = import_module(lib + ".raw").functions
app = Client("somebody", session_string=text, in_memory=True)
WAYS = {"document": "voice.bin", "voice": "voice.ogg", "audio": "song.mp3", "video": "video.mp4", "sticker": "one.webp"}


def note(name, value=None):
    sys.stdout.write("NOTE " + json.dumps([name, value]) + "\n")
    sys.stdout.flush()


async def tried(work):
    began = time.time()
    try:
        out = await work
        out = getattr(out, "text", None) or type(out).__name__
    except Exception as problem:
        out = [type(problem).__name__, getattr(problem, "value", None)]
    return [out, round(time.time() - began)]


async def peer(number):
    try:
        found = await app.storage.get_peer_by_id(number)
    except KeyError as problem:
        return ["KeyError", str(problem)]
    return [type(found).__name__, {name: getattr(found, name) for name in ("user_id", "chat_id", "channel_id", "access_hash") if hasattr(found, name)}]


async def kept(name, media):
    data = (await app.download_media(media, in_memory=True)).getvalue()
    return [name, len(data), hashlib.sha1(data).hexdigest()]


@app.on_message(filters.command("peers"))
async def peers(_, message):
    note("peers", [await peer(int(number)) for number in message.command[1:]])


@app.on_message(filters.command("send"))
async def send(_, message):
    how = {name: int(value) for name, _, value in (word.partition("=") for word in message.command[1:])}
    note("sent", await tried(app.invoke(functions.updates.GetState(), **how) if how else message.reply("told")))


@app.on_message(filters.command("files"))
async def files(_, message):
    out = {"photo": (await message.reply_photo("photo.jpg")).photo.file_id}
    for kind, name in WAYS.items():
        held = io.BytesIO(os.urandom(1) + kind.encode() * 90)
        held.name = name
        sent = await getattr(message, "reply_" + kind)(held, **({"thumb": "photo.jpg"} if kind == "video" else {}))
        media = getattr(sent, kind) or getattr(sent, sent.media.value)
        out[sent.media.value] = media.file_id
        if getattr(media, "thumbs", None):
            out["thumbnail"] = media.thumbs[0].file_id
    big = io.BytesIO(bytes(range(256)) * 13001)
    big.name = "big.bin"
    out["big"] = (await message.reply_document(big)).document.file_id
    note("files", out)


@app.on_message(filters.command("again"))
async def again(_, message):
    out = []
    for kind, file_id in json.loads(ids[0]).items():
        if kind != "thumbnail":
            way = "document" if kind == "big" else kind
            sent = await getattr(message, "reply_" + way)(file_id)
            cached = await app.send_cached_media(message.chat.id, file_id)
            out.append([kind, bool(getattr(sent, way)), bool(getattr(cached, way))])
        out.append(await kept(kind, file_id))
    note("again", out)


async def main():
    async with app:
        note("up")
        await asyncio.get_running_loop().run_in_executor(None, sys.stdin.readline)


asyncio.run(main())
