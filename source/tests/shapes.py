# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import collections, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
PACKAGES = next(folder for folder in (os.path.join(HERE, *up, "packages") for up in ([".."] * 3, [".."] * 2)) if os.path.exists(os.path.join(folder, "types.txt")))
SIMPLE = {"str": str, "int": int, "float": (int, float), "bool": bool, "Object": dict}

sys.dont_write_bytecode = True
sys.path.insert(0, PACKAGES)
import build

_, objects, methods, _, _ = build.read()
answers = {name.lower(): about[3] for name, about in methods.items()} | {name.lower(): gives for name, gives in build.server().items()}
fields = {name: {field: (kind, free) for field, kind, free in all} for name, all in objects.items()}
wrong, seen = collections.Counter(), collections.Counter()


def look(value, kind, place):
    if kind.endswith("[]"):
        if not isinstance(value, list):
            wrong[f"{place}: {json.dumps(value)[:80]} is not {kind}"] += 1
            return
        for one in value:
            look(one, kind[:-2], place)
    elif kind in fields:
        if not isinstance(value, dict):
            wrong[f"{place}: {json.dumps(value)[:80]} is not {kind}"] += 1
            return
        for name, one in value.items():
            if name not in fields[kind]:
                wrong[f"{kind}.{name} (in {place}) is not described: {json.dumps(one)[:80]}"] += 1
            elif one is not None:
                seen[f"{kind}.{name}"] += 1
                look(one, fields[kind][name][0], f"{kind}.{name}")
        for name, (_, free) in fields[kind].items():
            if not free and value.get(name) is None:
                wrong[f"{kind}.{name} is missing in {place}"] += 1
    elif kind != "Any" and (not isinstance(value, SIMPLE[kind]) or isinstance(value, bool) and kind != "bool"):
        wrong[f"{place}: {json.dumps(value)[:80]} is not {kind}"] += 1


def answer(method, value):
    kind = answers.get(method.lower())
    if kind == "Translation" and isinstance(value, list):
        kind = "Translation[]"
    if kind == "MessageId[]" and value and "chat" in value[0]:
        kind = "Message[]"
    if kind:
        look(value, kind, method)


def update(value):
    look(value, "Update", "update")


def problems():
    if os.environ.get("SEEN"):
        with open(os.path.join(HERE, "out", f"seen-{os.getpid()}-{sys.argv[1]}.json"), "w") as file:
            json.dump([seen, wrong], file)
    return "\n".join(f"packages/types.txt: {text} ({count} times)" for text, count in wrong.most_common(int(os.environ.get("MOST", "20"))))
