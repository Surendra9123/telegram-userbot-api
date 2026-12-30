# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, logging, sys

lib, text, way = sys.argv[1:]
asyncio.set_event_loop(asyncio.new_event_loop())
if lib != "pyrogram":
    from telegram_userbot_api.compat import as_pyrogram
    as_pyrogram()

from ntgcalls import MediaSegmentQuality
from pyrogram import Client, filters, raw
from pyrogram.session import Auth, Session
from pytgcalls import PyTgCalls

FEW = [raw.types.MessageService, raw.types.UpdateChannel, "updateChat", "UpdateGroupCall", "updateGroupCallParticipants"]
TEAM = -1000000000501


def note(name, value=None):
    sys.stdout.write("NOTE " + json.dumps([name, value]) + "\n")
    sys.stdout.flush()


class Complaints(logging.Handler):
    def emit(self, record):
        note("complaint", [record.name, record.getMessage(), record.exc_info and repr(record.exc_info[1])])
        print(self.format(record), flush=True)


logging.getLogger().addHandler(Complaints(logging.ERROR))
app = Client("assistant", session_string=text, in_memory=True, **({"raw_updates": FEW} if way == "few" else {}))
calls = PyTgCalls(app)
bridge = calls._app._bind_client


@calls.on_update()
async def changed(_, update):
    who = getattr(update, "participant", None)
    note("update", [type(update).__name__, update.chat_id, str(getattr(update, "status", None) or update.action), who and [who.user_id, who.muted]])


@app.on_raw_update(group=5)
async def everything(_, update, users, chats):
    note("raw", [type(update).__name__, type(getattr(update, "message", None)).__name__])


@app.on_message(filters.command("state"))
async def state(_, message):
    note("state", [[chat, call.id, call.input.access_hash] for chat, call in sorted(bridge._cache._calls.items())])


@app.on_message(filters.command("peers"))
async def peers(_, message):
    out = []
    for who in (1001, "me", "self", 1002, TEAM, -301):
        found = await app.resolve_peer(who)
        out.append([str(who), type(found).__name__, {name: getattr(found, name, None) for name in ("user_id", "chat_id", "channel_id", "access_hash")}])
    note("peers", [out, bridge.chat_id(await bridge.resolve_peer(await calls._app.get_id()))])


@app.on_message(filters.regex("^rights"))
async def rights(_, message):
    known = message.chat.permissions
    note("rights", [message.chat.id, known and {name: value for name, value in vars(known).items() if name.startswith("can_")} if lib == "pyrogram" else known and {name: getattr(known, name) for name in type(known)._fields}])


@app.on_message(filters.command("stream"))
async def stream(_, message):
    first = [await bridge.get_stream_timestamp(TEAM)]
    for channel, quality in ((None, MediaSegmentQuality.NONE), (1, MediaSegmentQuality.FULL)):
        first.append((await bridge.download_stream(TEAM, 5000, 1024, channel, quality) or b"").decode())
    made = Session(app, 4, await Auth(app, 4, False).create(), False, is_media=True)
    await made.start()
    again = await made.invoke(raw.functions.phone.GetGroupCallStreamChannels(call=bridge._cache.get_call(TEAM).input))
    await made.stop()
    note("stream", [*first, len(again.channels), app.media_sessions.get(4) is app.media_sessions[4]])


async def main():
    await calls.start()
    note("up", [await calls._app.get_id(), bridge.chat_id(calls.cache_peer)])
    await asyncio.to_thread(sys.stdin.readline)
    await app.stop()


asyncio.get_event_loop().run_until_complete(main())
