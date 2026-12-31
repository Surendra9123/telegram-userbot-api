# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import importlib, json, os, sys

lib, text = sys.argv[1:]
package = importlib.import_module(lib)
Client, filters = package.Client, package.filters
about = dict(api_id=int(os.environ["API_ID"]), api_hash=os.environ["API_HASH"], session_string=text)
app = Client("talker", **about)
who = lambda message: (message.from_user or message.sender_chat)
number = lambda message: getattr(message, "message_id", None) or message.id


def note(name, value=None):
    sys.stdout.write("NOTE " + json.dumps([name, value]) + "\n")
    sys.stdout.flush()


@app.on_video_chat_message(filters.command("hello"))
async def hello(client, message):
    sent = await message.answer("hi there")
    note("answered", [number(sent), sent.text, sent.chat.id, who(sent).id])


@app.on_video_chat_message(group=1)
async def every(client, message):
    note("message", [number(message), message.text, message.chat.title, getattr(who(message), "first_name", None) or who(message).title, message.is_from_admin, message.paid_star_count or 0, [str(getattr(e.type, "value", e.type)) for e in message.entities or []]])
    if message.text == "bad":
        note("removed", [await message.delete(), await client.delete_all_video_chat_messages(message.chat.id, who(message).id, report_spam=True), await client.set_video_chat_settings(message.chat.id, allow_messages=False)])


@app.on_video_chat_member()
async def came(client, member):
    person = getattr(member, "from_user", None) or getattr(member, "user", None)
    note("came", [member.status, person.first_name, member.chat.title, member.is_muted])


@app.on_deleted_video_chat_messages()
async def gone(client, what):
    note("gone", [what.chat.id, what.message_ids])


async def main():
    await app.start()
    note("up")
    await __import__("asyncio").to_thread(sys.stdin.readline)
    await app.stop()


app.run(main())
