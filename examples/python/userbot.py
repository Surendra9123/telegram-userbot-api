# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json
import os
import time

import requests


class ApiError(Exception):
    pass


class Userbot:
    def __init__(self, token=None, api=None):
        token = token or os.environ["TOKEN"]
        self.base = f"{api or os.environ.get('API', 'http://127.0.0.1:8090')}/user{token}/"
        self.http = requests.Session()
        self.handlers = []

    def call(self, method, **params):
        params = {name: value for name, value in params.items() if value is not None}
        files = {name: params.pop(name) for name in list(params) if hasattr(params[name], "read") or isinstance(params[name], bytes)}
        if files:
            fields = {name: json.dumps(value) if isinstance(value, (dict, list, bool)) else value for name, value in params.items()}
            body = {"data": fields, "files": files}
        else:
            body = {"json": params}
        while True:
            answer = self.http.post(self.base + method, timeout=120, **body).json()
            if answer["ok"]:
                return answer["result"]
            wait = answer.get("parameters", {}).get("retry_after")
            if not wait or files:
                raise ApiError(answer["description"])
            time.sleep(wait)

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)
        first, *others = name.split("_")
        method = first + "".join(word.capitalize() for word in others)
        return lambda **params: self.call(method, **params)

    def invoke(self, method, **params):
        return self.call("raw/" + method, **params)

    def chats(self, **params):
        while True:
            page = self.get_chats(**params)
            yield from page["chats"]
            if "next_offset" not in page:
                return
            params["offset"] = page["next_offset"]

    def history(self, chat_id, limit=0, **params):
        yield from self._pages(self.get_chat_history, limit, chat_id=chat_id, **params)

    def search(self, chat_id, query="", limit=0, **params):
        yield from self._pages(self.search_messages, limit, chat_id=chat_id, query=query, **params)

    def _pages(self, method, limit, **params):
        count = 0
        while True:
            page = method(limit=min(limit - count, 100) if limit else 100, **params)["messages"]
            yield from page
            count += len(page)
            if not page or limit and count >= limit:
                return
            params["offset_id"] = page[-1]["message_id"]

    def on_message(self, test=lambda message: True):
        def add(handler):
            self.handlers.append((test, handler))
            return handler
        return add

    def run(self):
        offset = 0
        while True:
            try:
                for update in self.get_updates(offset=offset, timeout=50, allowed_updates=["message", "channel_post"]):
                    offset = update["update_id"] + 1
                    message = update.get("message") or update.get("channel_post")
                    if message:
                        self._handle(message)
            except KeyboardInterrupt:
                return
            except (requests.RequestException, ApiError) as error:
                print("Problem:", type(error).__name__ if isinstance(error, requests.RequestException) else error)
                time.sleep(2)

    def _handle(self, message):
        for test, handler in self.handlers:
            if test(message):
                try:
                    return handler(message)
                except ApiError as error:
                    print("Problem:", error)
                    return
