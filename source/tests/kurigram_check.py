# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, enum, hashlib, inspect, io, json, os, sys, time
from importlib import import_module

lib, text, *ids = sys.argv[1:]
Client, ContinuePropagation, filters = (getattr(import_module(lib), name) for name in ("Client", "ContinuePropagation", "filters"))
functions = import_module(lib + ".raw").functions
types, enums, handlers, errors = (import_module(f"{lib}.{name}") for name in ("types", "enums", "handlers", "errors"))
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


@app.on_message(filters.command("rawpeers"))
async def raw_peers(_, message):
    team, person, itself = [await app.resolve_peer(who) for who in (int(message.command[1]), int(message.command[2]), "me")]
    whole = await app.invoke(functions.channels.GetFullChannel(channel=team))
    rooms = await app.invoke(functions.channels.GetChannels(id=[team]))
    about = await app.invoke(functions.users.GetFullUser(id=person))
    people = await app.invoke(functions.users.GetUsers(id=[person, itself]))
    note("rawpeers", [whole.full_chat.id, [one.id for one in rooms.chats], about.full_user.id, [one.id for one in people]])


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


with open("known.json") as known:
    KNOWN, FILTERS = json.load(known)


async def fits(wanted, message):
    found = wanted(app, message)
    return bool(await found if inspect.isawaitable(found) else found)


def plain(value):
    if isinstance(value, enum.Enum):
        return str(value)
    if isinstance(value, bytes):
        return value.hex()
    if isinstance(value, (list, tuple)):
        return [plain(one) for one in value]
    if value is None or isinstance(value, (bool, int, float, str)):
        return str(value) if isinstance(value, str) else value
    name = type(value).__name__
    found = {one: getattr(value, one) for one in KNOWN.get(name, [])}
    return {one: "filled" if one in ("id", "date") else plain(what) for one, what in found.items() if one != "raw" and what is not None and what not in ("", [])} or name


@app.on_message(filters.media | filters.regex("^plain"))
async def named(_, message):
    kind = message.media.value if message.media else "text"
    media = getattr(message, kind, None)
    if hasattr(media, "file_id"):
        note("ids", [kind, media.file_id, media.file_unique_id, [[one.file_id, one.file_unique_id] for one in getattr(media, "thumbs", None) or []]])
    note("fields", [message.id, kind, plain(message), [name for name in FILTERS if await fits(getattr(filters, name), message)]])


@app.on_message(filters.command("look"))
async def look(_, message):
    photo = (await app.get_chat(int(message.command[1]))).photo
    note("look", [photo.small_file_id, photo.small_photo_unique_id, photo.big_file_id, photo.big_photo_unique_id, await kept("small", photo.small_file_id), await kept("big", photo)])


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


@app.on_message(filters.command("member"))
async def member(_, message):
    out = []
    for word in message.command[1:]:
        chat, who = (int(one) for one in word.split(":"))
        try:
            out.append([word, str((await app.get_chat_member(chat, who)).status)])
        except Exception as problem:
            out.append([word, type(problem).__name__, isinstance(problem, errors.UserNotParticipant), getattr(problem, "ID", None), getattr(problem, "value", None)])
    note("member", out)


@app.on_message(filters.command("links"))
async def links(_, message):
    address = message.command[1]
    one = await message.reply_photo(address + "one.jpg", caption="by link", has_spoiler=True)
    two = await message.reply_media_group([types.InputMediaPhoto(address + "one.jpg", caption="first"), types.InputMediaPhoto(address + "two.jpg")])
    new = await one.edit_media(types.InputMediaPhoto(address + "two.jpg", caption="other"))
    note("links", [[sent.photo.file_size, sent.caption, bool(sent.has_media_spoiler)] for sent in (one, *two, new)])


guests, told = filters.user([1002]), []
rules = [
    filters.command("shared") & filters.private & ~guests, filters.private & ~guests & filters.command("other"), filters.private & ~guests & filters.command("shared"), filters.private & ~guests & filters.command("shared"),
    filters.private & guests, ~guests, filters.group | guests, filters.regex(r"w(o)rd") & guests, filters.text & ~filters.group & filters.command("word", ""), filters.command("shared"),
]


def telling(number):
    async def told_of(_, message):
        told.append([number, message.command, [one.group() for one in message.matches or []]])
        if number == 2:
            guests.add(1001)
        if number == 4 and (message.command or [""])[0] == "shared":
            message.text = "word 5"
        raise ContinuePropagation

    return told_of


for place, rule in enumerate(rules):
    app.add_handler(handlers.MessageHandler(telling(place), rule), 50 + place // 4)
    app.add_handler(handlers.MessageHandler(telling(100 + place), rule), 60 + place // 4)


@app.on_message(filters.command("shared"), group=49)
async def begin(_, message):
    told.clear()


@app.on_message(filters.regex("^word 5$"), group=70)
async def shared(_, message):
    note("shared", told)


def names():
    for part in (types, enums, handlers, errors):
        given = {}
        exec(f"from {part.__name__} import *", given)
        words = sorted(word for word, one in given.items() if word[0].isupper() and isinstance(one, type) and one.__module__.startswith(lib))
        yield [part.__name__[len(lib) + 1:], words]


async def main():
    note("names", [*names(), types.ChatPrivileges is types.ChatAdministratorRights])
    async with app:
        note("up")
        await asyncio.get_running_loop().run_in_executor(None, sys.stdin.readline)


asyncio.run(main())
