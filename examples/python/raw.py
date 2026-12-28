# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from userbot import Userbot

app = Userbot()

me = app.invoke("users.getUsers", id=["me"])[0]
print("Logged in as", me["first_name"])

history = app.invoke("messages.getHistory", peer="me", limit=3)
print("Last messages:", [message["id"] for message in history["messages"]])

sent = app.invoke(
    "messages.sendMessage",
    peer="me",
    message="Hello from a raw method",
    entities=[{"_": "messageEntityBold", "offset": 0, "length": 5}],
)
number = sent.get("id") or next(update["id"] for update in sent["updates"] if update["_"] == "updateMessageID")
print("Sent:", number)

app.invoke("messages.editMessage", peer="me", id=number, message="Changed by a raw method")
print("Changed")

deleted = app.invoke("messages.deleteMessages", id=[number])
print("Deleted:", deleted["pts_count"])
