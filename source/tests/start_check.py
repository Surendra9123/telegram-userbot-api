# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, os, sys, time
from importlib import import_module

lib = import_module(sys.argv[1])

for line in sys.stdin:
    given = json.loads(line)
    first, *values = given.pop("first", ["start"])
    app = lib.Client(given.pop("folder"), **given, api_id=12345, api_hash="0123456789abcdef" * 2)
    began, problem = time.time(), None
    try:
        getattr(app, first)(*values)
        name = app.me.first_name
        app.stop()
    except Exception as e:
        name, problem = None, [type(e).__name__, str(e), getattr(e, "proxy_refused", None)]
    print("NOTE " + json.dumps(["start", [name, problem, round(time.time() - began, 1)]]) + "\n", end="", flush=True)
