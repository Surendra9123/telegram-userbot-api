# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from telegram_userbot_api import ApiError, Client, filters

app = Client("my_account")
mine = filters.me
watched = filters.chat()

app.on_message(mine & filters.command("ping")).reply("pong")
app.on_message(mine & filters.command("save") & filters.reply).call("forwardMessage", chat_id="me", from_chat_id="{chat.id}", message_id="{reply_to_message.message_id}").delete()
app.on_message(watched).forward("me")
app.on_message_reaction().call("sendMessage", chat_id="me", text="{user.first_name} reacted to your message in {chat.title}{chat.first_name}")


@app.on_start()
def ready(client):
    print(f"{client.me.full_name} is ready. Write .ping, .save, .watch or .order in any chat, Ctrl+C ends the program", flush=True)


@app.on_message(mine & filters.command("watch"))
def watch(message):
    watched.add(message.chat.id)
    message.edit("New messages of this chat are now forwarded to Saved Messages")


@app.on_message(filters.command("order") & filters.private)
async def order(message):
    try:
        what = await message.ask("What do you want?", filters.text, timeout=60)
        count = await message.ask(f"How many times {what.text}?", filters.regex(r"^\d+$"), timeout=60)
        await message.answer(f"{count.matches[0]} times {what.text}, thank you!")
    except TimeoutError:
        await message.answer("Maybe another time")


@app.on_deleted_messages(filters.group | filters.channel)
def deleted(update):
    print(len(update.message_ids), "messages were deleted in", update.chat.title)


@app.on_new_login()
def login(update):
    print("Somebody has logged in to your account:", update.device, update.location)


@app.on_error(ApiError)
def refused(problem):
    print("Telegram says:", problem.description)


app.run()
