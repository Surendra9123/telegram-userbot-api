# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import re
import time

from userbot import ApiError, Userbot

app = Userbot()
me = app.get_me()
UNITS = {"s": 1, "m": 60, "h": 3600, "d": 86400}


def command(name):
    def test(message):
        words = message.get("text", "").split()
        return bool(words) and words[0] == "." + name and message.get("from", {}).get("id") == me["id"]
    return app.on_message(test)


def words_of(message):
    return message["text"].split()[1:]


def replied(message):
    if "reply_to_message" not in message:
        raise ApiError("reply to a message with this command")
    return message["reply_to_message"]["message_id"]


def answer(message, text):
    app.edit_message_text(chat_id=message["chat"]["id"], message_id=message["message_id"], text=text)


@command("ping")
def ping(message):
    began = time.time()
    app.invoke("help.getNearestDc")
    answer(message, f"pong, {(time.time() - began) * 1000:.0f} ms to Telegram and back")


@command("id")
def show_id(message):
    name = (words_of(message) or [message["chat"]["id"]])[0]
    peer = app.resolve_peer(chat_id=name)
    answer(message, f"id: {peer['chat']['id']}\naccess hash: {peer.get('access_hash', 'none')}")


@command("who")
def who(message):
    if words_of(message):
        name = words_of(message)[0]
    else:
        original = app.get_messages(chat_id=message["chat"]["id"], message_id=replied(message))[0]
        name = original.get("from", me)["id"]
    user = app.get_users(user_id=name)[0]
    chats = app.get_common_chats(user_id=user["id"])
    marks = [mark[3:] for mark in ("is_contact", "is_premium", "is_verified", "is_bot") if user.get(mark)]
    answer(message, f"{user['first_name']} ({user['id']})\n{user.get('status', 'bot')}\n{', '.join(marks) or 'nothing special'}\n{len(chats)} common chats")


@command("count")
def count(message):
    found = app.search_messages(chat_id=message["chat"]["id"], query=" ".join(words_of(message)), limit=1)
    answer(message, f"{found['total_count']} messages found")


@command("translate")
def translate(message):
    language = (words_of(message) or ["en"])[0]
    text = app.translate_text(chat_id=message["chat"]["id"], message_id=replied(message), to_language_code=language)
    answer(message, text["text"])


@command("save")
def save(message):
    app.forward_messages(chat_id="me", from_chat_id=message["chat"]["id"], message_ids=[replied(message)])
    app.delete_message(chat_id=message["chat"]["id"], message_id=message["message_id"])


@command("remind")
def remind(message):
    found = re.fullmatch(r"\.remind (\d+)([smhd]) (.+)", message["text"], re.DOTALL)
    if not found:
        return answer(message, "like this: .remind 20m drink some water")
    seconds = max(int(found[1]) * UNITS[found[2]], 15)
    app.send_message(chat_id="me", text=found[3], schedule_date=int(time.time()) + seconds)
    answer(message, f"in {found[1]}{found[2]} in Saved Messages: {found[3]}")


@command("mute")
def mute(message):
    app.mute_chat(chat_id=message["chat"]["id"], duration=3600)
    answer(message, "muted for an hour")


@command("clean")
def clean(message):
    chat, most = message["chat"]["id"], int((words_of(message) or ["10"])[0])
    mine = [m["message_id"] for m in app.search(chat, from_user_id="me", limit=min(most, 99) + 1)]
    app.delete_messages(chat_id=chat, message_ids=mine)


print("Logged in as", me["first_name"])
print("Unread chats:", ", ".join(c["chat"].get("title") or c["chat"].get("first_name", "?") for c in app.chats(limit=100) if c["unread_count"]) or "none")
print("Write .ping, .id, .who, .count, .translate, .save, .remind, .mute or .clean in any chat, Ctrl+C ends the program")
app.run()
