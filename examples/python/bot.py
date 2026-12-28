# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os
import time

import requests

API = os.environ.get("API", "http://127.0.0.1:8090")
TOKEN = os.environ["TOKEN"]


def call(method, files=None, **params):
    url = f"{API}/user{TOKEN}/{method}"
    while True:
        body = {"data": params, "files": files} if files else {"json": params}
        answer = requests.post(url, timeout=90, **body).json()
        if answer["ok"]:
            return answer["result"]
        wait = answer.get("parameters", {}).get("retry_after")
        if not wait:
            raise RuntimeError(answer["description"])
        time.sleep(wait)


def on_message(message):
    if message.get("text") == ".ping" and message.get("from", {}).get("id") == me["id"]:
        call("sendMessage", chat_id=message["chat"]["id"], text="pong", reply_parameters={"message_id": message["message_id"]})


me = call("getMe")
print("Logged in as", me["first_name"])

call("sendMessage", chat_id="me", text="Hello from <b>Python</b>", parse_mode="HTML")
call("sendDocument", files={"document": ("hello.txt", b"Hello from Python\n")}, chat_id="me", caption="A file from Python")

print("Write .ping in any chat, Ctrl+C ends the program")
offset = 0
while True:
    try:
        for update in call("getUpdates", offset=offset, timeout=50):
            offset = update["update_id"] + 1
            if "message" in update:
                on_message(update["message"])
    except KeyboardInterrupt:
        break
    except (requests.RequestException, RuntimeError) as error:
        print("Problem:", type(error).__name__ if isinstance(error, requests.RequestException) else error)
        time.sleep(2)
