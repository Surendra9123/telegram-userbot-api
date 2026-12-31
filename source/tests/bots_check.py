# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, json, os, sys, time

import telegram_userbot_api

if sys.argv[1] == "names":
    telegram_userbot_api.compat.as_pyrogram()
    from pyrogram import Client, compose, filters
    from pyrogram.errors import MessageIdInvalid, RPCError
    from pyrogram.raw import functions, types as raw_types
    from pyrogram.types import Message
else:
    from telegram_userbot_api.compat import Client, compose, filters
    from telegram_userbot_api.compat.errors import MessageIdInvalid, RPCError
    from telegram_userbot_api.compat.raw import functions, types as raw_types
    from telegram_userbot_api.compat.types import Message

way, tokens = sys.argv[1], sys.argv[2:]
about = dict(api_id=12345, api_hash="0123456789abcdef" * 2, sleep_threshold=0)


def note(name, value=None):
    sys.stdout.write("NOTE " + json.dumps([name, value], ensure_ascii=False) + "\n")
    sys.stdout.flush()


def bot(token, **more):
    return Client("bot_" + token.split(":")[0], bot_token=token, **about, **more)


def answering(token):
    app = bot(token, workers=4)

    @app.on_message(filters.private & filters.text)
    async def said(client, message):
        note("got", [client.me.id, message.text])
        try:
            sent = await message.reply(f"{client.me.id}: {message.text}")
            note("told", [client.me.id, message.text, sent.text])
        except RPCError as problem:
            note("trouble", [client.me.id, message.text, type(problem).__name__])

    @app.on_message(filters.command("again"), group=1)
    async def again(client, message):
        note("again", [client.me.id, (await client.reconnect()) is client])

    @app.on_connect()
    async def connected(client):
        note("connected", client.me.id)

    return app


async def many():
    apps = [answering(token) for token in tokens]
    await asyncio.gather(*(app.start() for app in apps))
    note("up", [app.me.id for app in apps])
    await asyncio.get_running_loop().run_in_executor(None, sys.stdin.readline)
    await asyncio.gather(*(app.stop() for app in apps))
    note("down", [app.is_connected for app in apps])


async def errors():
    app = bot(tokens[0])
    await app.start()
    await app.get_users(1001)
    note("up")
    while (what := (await asyncio.get_running_loop().run_in_executor(None, sys.stdin.readline)).strip()) in ("go", "link"):
        try:
            await (app.send_message(1001, "x") if what == "go" else app.create_chat_invite_link(-1000000000501))
        except Exception as problem:
            note("error", [type(problem).__name__, getattr(problem, "value", None) if "Wait" in type(problem).__name__ else None, [k.__name__ for k in type(problem).__mro__ if k.__module__.endswith("errors")], [problem.outcome_unknown, problem.proxy_refused]])
    await app.stop()


def composed():
    def started(client):
        note("up", client.me.id)
        time.sleep(0.5)
        note("ready", client.me.id)

    apps = [answering(token) for token in tokens]
    for app in apps:
        app.on_start()(started)
        app.on_stop()(lambda client: note("down", client.me.id))
    compose(apps)
    note("over")


def without_asyncio():
    with bot(tokens[0]) as app:
        note("me", app.get_me().id)
        sent = app.send_message(1001, "**plain** call")
        note("sent", [type(sent) is Message, sent.text.markdown, app.get_messages(1001, sent.id).text])
        note("members", [one.user.id for one in app.get_chat_members(-1000000000501)])
        note("raw", app.invoke(functions.users.GetUsers(id=[raw_types.InputUserSelf()]))[0].id)
        try:
            app.edit_message_text(1001, 99999, "x")
        except MessageIdInvalid as problem:
            note("refused", [problem.CODE, problem.ID, str(problem)])
        note("edited", sent.edit_text("other").text)
        note("deleted", sent.delete())
    note("down", app.is_connected)


def with_plugins():
    app = bot(tokens[0], plugins=dict(root="parts", exclude=["left_out"]))

    @app.on_message(filters.command("end"))
    def end(client, message):
        note("end", message.command)
        message.stop_propagation()

    app.on_connect()(lambda client: note("connected", client.me.id))
    note("groups", sorted(app.dispatcher.groups))
    app.run()
    note("over", sorted(app.dispatcher.groups))


async def fresh():
    chats = {"channel": -1000000000501, "group": -77, "person": 1002, "me": "me", "no channel": -1000000999999, "no group": -999, "no person": 999999}
    async with bot(tokens[0]) as app:
        sent = await app.send_message(chats["channel"], "after a new login")
        note("sent", [sent.chat.title, sent.text])
        note("chat", (await app.get_chat(-1000000000502)).title)
    for name, chat in chats.items():
        async with Client(f"fresh {name}", bot_token=tokens[0], in_memory=True, **about) as app:
            try:
                peer = await app.resolve_peer(chat)
                note(name, [type(peer).__name__, getattr(peer, "access_hash", None)])
            except RPCError as problem:
                note(name, [type(problem).__name__])
    async with Client("somebody", session_string=tokens[1], in_memory=True, **about) as app:
        note("reset", await app.reset_session(5))


if way in ("many", "names"):
    asyncio.run(many())
elif way == "fresh":
    asyncio.run(fresh())
elif way == "errors":
    asyncio.run(errors())
elif way == "compose":
    composed()
elif way == "plain":
    without_asyncio()
else:
    with_plugins()
