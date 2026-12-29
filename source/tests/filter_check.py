# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, re, sys
from types import SimpleNamespace
from telegram_userbot_api import filters
from telegram_userbot_api.objects import shaped

SHORT = {"privateChat": "private"}


def built(case):
    name, *given = case
    if name == "every":
        out = filters.all
        for one in given:
            out &= built(one)
        return out
    if name == "any":
        out = built(given[0])
        for one in given[1:]:
            out |= built(one)
        return out
    if name == "not":
        return ~built(given[0])
    if name == "regex":
        return filters.regex(given[0], sum(getattr(re, letter.upper()) for letter in given[1]))
    found = getattr(filters, SHORT.get(name, re.sub("([A-Z])", lambda m: "_" + m[1].lower(), name)))
    return found(*given) if given else found


given = json.load(sys.stdin)
cases = [built(case) for case in given["cases"]]
client = SimpleNamespace(me=SimpleNamespace(id=1001))
messages = [shaped(message, "Message", client) for message in given["messages"]]
print(json.dumps({"rules": [case.rule for case in cases], "fits": [[case(message) for case in cases] for message in messages]}))
