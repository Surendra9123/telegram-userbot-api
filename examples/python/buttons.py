# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os

from telegram_userbot_api import Client, filters

app = Client("my_bot", bot_token=os.environ["BOT_TOKEN"])
FOOD = {"pizza": 12, "pasta": 9}


@app.on_message(filters.command("start") & filters.private)
def start(message):
    rows = [
        [{"text": name.title(), "callback_data": name, "style": "success"} for name in FOOD],
        [{"text": "Send to a friend", "switch_inline_query": "pizza"}],
    ]
    message.reply("What would you like?", reply_markup={"inline_keyboard": rows})


@app.on_callback_query(filters.regex("^(pizza|pasta)$"))
def chosen(query):
    query.answer(f"{query.data.title()} costs {FOOD[query.data]} stars")
    query.edit_text(f"{query.from_user.first_name} gets {query.data}.", reply_markup={"inline_keyboard": [[{"text": "Pay", "callback_data": f"pay {query.data}", "style": "primary"}]]})


@app.on_callback_query(filters.regex("^pay"))
def pay(query):
    name = query.data.split()[1]
    query.answer()
    app.send_invoice(query.message.chat.id, name.title(), "Hot and fresh", name, "XTR", [{"label": name.title(), "amount": FOOD[name]}])


@app.on_pre_checkout_query()
def checkout(query):
    query.answer(ok=query.invoice_payload in FOOD, error_message="This is sold out")


@app.on_message(filters.private)
def paid(message):
    if message.successful_payment:
        message.reply(f"Thank you! Your {message.successful_payment.invoice_payload} is on its way.")


@app.on_inline_query()
def asked(query):
    found = [name for name in FOOD if query.query.lower() in name]
    query.answer([{"type": "article", "id": name, "title": name.title(), "input_message_content": {"message_text": f"Let's eat {name}!"}} for name in found], cache_time=1)


app.run()
