# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from telegram_userbot_api import Client, filters

app = Client("my_account")


@app.on_message(filters.me & filters.command("ping"))
def ping(message):
    message.reply("pong")


@app.on_message(filters.me & filters.command("save") & filters.reply)
def save(message):
    message.reply_to_message.forward("me")
    message.delete()


@app.on_message(filters.me & filters.command("who"))
def who(message):
    count = sum(1 for _ in app.members(message.chat.id)) if message.chat.type != "private" else 2
    message.edit(f"<b>{message.chat.full_name}</b>, {count} members", parse_mode="HTML")


@app.on_message(filters.private & filters.incoming & filters.photo)
async def keep(client, message):
    path = await message.download()
    print("Saved", path)


print("Write .ping in any chat, Ctrl+C ends the program", flush=True)
app.run()
