# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json
import os
import secrets
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import requests

API = os.environ.get("API", "http://127.0.0.1:8090")
TOKEN = os.environ["TOKEN"]
PORT = int(os.environ.get("PORT", 9000))
SECRET = secrets.token_urlsafe(24)


def call(method, **params):
    answer = requests.post(f"{API}/user{TOKEN}/{method}", json=params, timeout=90).json()
    if not answer["ok"]:
        raise RuntimeError(answer["description"])
    return answer["result"]


class Updates(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        if self.headers.get("X-Telegram-Bot-Api-Secret-Token") != SECRET:
            return self.answer(403)
        message = json.loads(body).get("message", {})
        if message.get("text") == ".ping" and message.get("from", {}).get("id") == me["id"]:
            reply = {"message_id": message["message_id"]}
            return self.answer(200, {"method": "sendMessage", "chat_id": message["chat"]["id"], "text": "pong", "reply_parameters": reply})
        self.answer(200)

    def answer(self, code, data=None):
        body = json.dumps(data).encode() if data else b""
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


me = call("getMe")
server = ThreadingHTTPServer(("127.0.0.1", PORT), Updates)
call("setWebhook", url=f"http://127.0.0.1:{PORT}/", secret_token=SECRET)
print("Write .ping in any chat, Ctrl+C ends the program")
try:
    server.serve_forever()
except KeyboardInterrupt:
    pass
finally:
    call("deleteWebhook")
