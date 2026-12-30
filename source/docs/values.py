# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json

from constants import PLAIN_KINDS, VALUE_WIDTH


class Values:
    def __init__(self, objects, fields, shown, inner):
        self.objects, self.fields, self.shown, self.inner = objects, fields, shown, inner

    def example(self, kind, top=True):
        shown = (self.shown if top else self.inner).get(kind, [])
        return {field: self.value(kind, field, inner) for field, inner, free in self.objects[kind] if not free or field in shown}

    def value(self, owner, field, kind):
        for name in (f"{owner}.{field}", field):
            if name in self.fields and (kind in PLAIN_KINDS or isinstance(self.fields[name], list)):
                return self.fields[name]
        if kind.endswith("[]"):
            return [self.value(owner, "", kind[:-2])]
        if kind in self.objects:
            return self.example(kind, False)
        if kind == "bool":
            return False
        raise SystemExit(f"packages/samples.txt: there is no example for {owner}.{field}")

    def problems(self):
        known = {(owner, field) for owner, fields in self.objects.items() for field, _, _ in fields}
        names = {field for _, field in known}
        out = [f"packages/samples.txt: there is no field {name}" for name in self.fields if (tuple(name.split(".")) not in known if "." in name else name not in names)]
        for kind, fields in [*self.shown.items(), *self.inner.items()]:
            out += [f"packages/samples.txt: {kind} has no field {field}" for field in fields if (kind, field) not in known]
        return out


def short(value):
    return json.dumps(value, ensure_ascii=False)


def written(value):
    if not value:
        return "{}"
    lines = []
    for name, one in value.items():
        whole = short(one)
        if len(whole) > VALUE_WIDTH and isinstance(one, dict):
            whole = "{\n" + ",\n".join(f"    {short(key)}: {short(inner)}" for key, inner in one.items()) + "\n  }"
        elif len(whole) > VALUE_WIDTH and isinstance(one, list):
            whole = "[\n" + ",\n".join(f"    {short(inner)}" for inner in one) + "\n  ]"
        lines.append(f"  {short(name)}: {whole}")
    return "{\n" + ",\n".join(lines) + "\n}"
