# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import re

import values
from constants import SHAPE_WORDS, UPDATE_NUMBER


def subject(shape):
    return SHAPE_WORDS.get(shape, "update")


def filters_of(view, text):
    out = []
    for one in filter(None, text.split(" & ")):
        name, given = re.fullmatch(r"(\w+)(.*)", one).groups()
        out.append(f"filters.{view.filter_name(name)}{given}")
    return out


def path_of(view, word, path):
    names = [("fullName" if name == "full_name" else name) if view.edition == "javascript" else view.name("field", name) for name in path.split(".")]
    return ".".join([word, *names])


def event(view, name, kinds, shape):
    scene, word = view.facts.scenes.get(name, {"show": [], "name": "changed"}), subject(shape)
    fits, shown = filters_of(view, scene.get("filter", "")), ", ".join(path_of(view, word, path) for path in scene["show"]) or word
    if view.edition == "python":
        on = f"on_{name}({' & '.join(fits)})" if name in view.facts.updates else f'on_update("{name}")'
        return view.code("python", f"@app.{on}\ndef {scene['name']}({word}):\n    print({shown})")
    if view.edition == "javascript":
        on = f"{view.name('event', name)}(" if name in view.facts.updates else f'onUpdate("{name}", '
        return view.code("javascript", f"app.{on}{''.join(one + ', ' for one in fits)}({word}) => {{\n  console.log({shown});\n}});")
    return view.call_block([("getUpdates", {"timeout": 30, "allowed_updates": kinds})])


def update(view, kind, shape):
    example = view.facts.samples.example(shape) if shape in view.facts.types else {}
    return view.code("json", values.written({"update_id": UPDATE_NUMBER, kind: example}))
