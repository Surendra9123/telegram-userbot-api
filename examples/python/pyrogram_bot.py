# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os

from telegram_userbot_api.compat import Client, enums, filters
from telegram_userbot_api.compat.errors import MessageNotModified
from telegram_userbot_api.compat.types import InlineKeyboardButton, InlineKeyboardMarkup

app = Client("my_bot", api_id=os.environ["API_ID"], api_hash=os.environ["API_HASH"], bot_token=os.environ["BOT_TOKEN"])


def rows(count):
    return InlineKeyboardMarkup([[
        InlineKeyboardButton("−", callback_data=f"set_{count - 1}", style=enums.ButtonStyle.DANGER),
        InlineKeyboardButton("+", callback_data=f"set_{count + 1}", style=enums.ButtonStyle.SUCCESS),
        InlineKeyboardButton("0", callback_data="set_0"),
    ]])


@app.on_message(filters.command("count"))
async def count(client, message):
    await message.reply_text(f"**0** for {message.from_user.mention}", reply_markup=rows(0))


@app.on_callback_query(filters.regex(r"^set_(-?\d+)$"))
async def pressed(client, query):
    number = int(query.matches[0].group(1))
    try:
        await query.message.edit_text(f"**{number}** for {query.from_user.mention}", reply_markup=rows(number))
    except MessageNotModified:
        await query.answer("It is 0 already", show_alert=True)
    else:
        await query.answer()


app.run()
