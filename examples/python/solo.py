# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import getpass
import itertools
import json
import os
import queue
import subprocess
import threading
import time
from concurrent.futures import Future

from userbot import ApiError, Userbot

HERE = os.path.dirname(os.path.abspath(__file__))


class Solo(Userbot):
    def __init__(self, folder, program=None, account=None):
        program = program or os.environ.get("PROGRAM", os.path.join(HERE, "../../source/bin/userbot_api"))
        self.account, self.handlers = account, []
        self.numbers, self.answers, self.updates = itertools.count(1), {}, queue.Queue()
        self.lock = threading.Lock()
        self.process = subprocess.Popen([program, "pipe", folder], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        for line in self.process.stdout:
            line = json.loads(line)
            if "update" in line:
                self.updates.put(line["update"])
            elif line.get("id") in self.answers:
                self.answers.pop(line["id"]).set_result(line)
            else:
                print("Problem:", line["description"])
        self.updates.put(None)
        for answer in list(self.answers.values()):
            answer.set_result({"ok": False, "description": "The program has ended."})

    def call(self, method, **params):
        while True:
            number, answer = next(self.numbers), Future()
            self.answers[number] = answer
            request = {"id": number, "account": self.account, "method": method, "params": params}
            try:
                with self.lock:
                    self.process.stdin.write(json.dumps(request).encode() + b"\n")
                    self.process.stdin.flush()
            except (OSError, ValueError):
                raise ApiError("The program has ended.") from None
            answer = answer.result()
            if answer["ok"]:
                return answer["result"]
            wait = answer.get("parameters", {}).get("retry_after")
            if not wait:
                raise ApiError(answer["description"])
            time.sleep(wait)

    def log_in(self):
        state = self.call("login", phone_number=input("Phone number with country code: "))
        while state["state"] != "ready":
            question = {"code": "Code: ", "password": "Password: "}[state["state"]]
            answer = getpass.getpass(question) if state["state"] == "password" else input(question)
            try:
                state = self.call("login", login=state["login"], **{state["state"]: answer})
            except ApiError as error:
                print("Problem:", error)
        return state["user"]

    def run(self):
        self.receive_updates(allowed_updates=["message", "channel_post"])
        try:
            while update := self.updates.get():
                self._handle(update.get("message") or update.get("channel_post"))
        except KeyboardInterrupt:
            pass

    def close(self):
        self.process.stdin.close()
        self.process.wait()


if __name__ == "__main__":
    app = Solo(os.environ.get("FOLDER", "solo_data"))
    if not app.call("admin/getAccounts")["accounts"]:
        app.log_in()
    me = app.get_me()
    print("Logged in as", me["first_name"])

    app.send_message(chat_id="me", text="Hello without a server")
    app.send_document(chat_id="me", document="file://" + os.path.abspath(__file__))

    @app.on_message(lambda message: message.get("text") == ".ping" and message.get("from", {}).get("id") == me["id"])
    def ping(message):
        app.send_message(chat_id=message["chat"]["id"], text="pong", reply_parameters={"message_id": message["message_id"]})

    print("Write .ping in any chat, Ctrl+C ends the program", flush=True)
    app.run()
    app.close()
