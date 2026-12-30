# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import collections, json, os, re, sys, urllib.request

from constants import ROOT, TELEGRAM
from raw_values import ALSO, GROUPS, MANY, NUMBERS, OBJECTS, PLAIN, TEXTS, WORDS

sys.path.insert(0, os.path.join(ROOT, "source", "tests"))
import tl

LIST = os.path.join(ROOT, "source", "schema", "api.tl")
ABOUT = os.path.join(ROOT, "source", "schema", "methods.txt")
PEOPLE = ("InputPeer", "InputUser", "InputChannel")
FILLED = ("filled in", "empty", "no filter")


def texts():
    group, methods, params = None, {}, {}
    with open(ABOUT, encoding="utf-8") as file:
        for number, line in enumerate(file, 1):
            if line.startswith("["):
                group = line.strip()[1:-1]
            elif group == "parameters":
                name, text = line.strip().split(": ", 1)
                params[name] = text
            else:
                name, mark, text = re.match(r"(\w+)([:!]) (.+)", line).groups()
                methods[name if group == "other" else f"{group}.{name}"] = (text, mark == "!", number)
    return methods, params


def inner(kind):
    found = re.match(r"^[Vv]ector<(.*)>$", kind)
    return found and found[1]


def core(kind):
    return core(inner(kind)) if inner(kind) else kind


def reads(method):
    return not method.startswith("auth.") and method.split(".")[-1].startswith(("get", "search", "resolve", "check"))


def group_of(name):
    return name.split(".")[0] if "." in name else "other"


def described():
    try:
        with urllib.request.urlopen(TELEGRAM + "s", timeout=15) as answer:
            return set(re.findall(r'href="/method/([\w.]+)"', answer.read().decode()))
    except (OSError, ValueError):
        return set()


class Raw:
    def __init__(self):
        self.about, self.meanings = texts()
        self.names = tl.Schema(LIST).by_name
        with open(LIST, encoding="utf-8") as file:
            self.layer = re.search(r"// LAYER (\d+)", file.read())[1]
        self.of_type = collections.defaultdict(list)
        self.methods, self.groups = {}, collections.defaultdict(list)
        for one in self.names.values():
            if one[4]:
                self.methods[one[0]] = one
            else:
                self.of_type[one[3]].append(one)
        for name in sorted(self.methods, key=str.lower):
            self.groups[group_of(name)].append(name)
        self.groups = {name: self.groups[name] for name in sorted(self.groups, key=lambda name: (name == "other", name))}
        self.asked = self.reached()
        self.takers, self.givers, self.holders = (collections.defaultdict(list) for _ in range(3))
        for name in sorted(self.methods, key=str.lower):
            self.givers[core(self.methods[name][3])].append(name)
            for kind in dict.fromkeys(core(kind) for _, kind, _ in self.methods[name][2]):
                self.takers[kind].append(name)
        for owner in sorted(self.of_type, key=str.lower):
            for kind in dict.fromkeys(core(kind) for one in self.of_type[owner] for _, kind, _ in one[2]):
                if kind != owner:
                    self.holders[kind].append(owner)

    def reached(self):
        seen, left = set(), {core(kind) for one in self.methods.values() for _, kind, _ in one[2]}
        while left:
            name = left.pop()
            if name in self.of_type and name not in seen:
                seen.add(name)
                left |= {core(kind) for one in self.of_type[name] for _, kind, _ in one[2]}
        return seen

    def usual(self, method, field, kind, top=True):
        if field == "random_id" and (kind == "long" or inner(kind) and any(name == "id" for name, _, _ in self.names[method][2])):
            return "filled in"
        if field == "hash" and kind in ("long", "int") and (not top or reads(method)):
            return "0"
        if not top or not reads(method):
            return None
        edge = field.startswith(("offset", "max", "min", "add"))
        if kind == "int" and field == "limit":
            return "100"
        if kind in ("int", "long") and (edge or not field.endswith("id")):
            return "0"
        if kind == "string" and (field == "q" or edge) or kind == "InputPeer" and field.startswith("offset"):
            return "empty"
        return "no filter" if kind == "MessagesFilter" else None

    def cost(self, name, above=()):
        return 1 + sum(self.least(core(kind), above) for _, kind, flag in self.names[name][2] if kind != "#" and not flag)

    def least(self, kind, above=()):
        if kind in PLAIN or kind in OBJECTS or kind not in self.of_type or kind in PEOPLE:
            return 1
        return 1000 if kind in above else min(self.cost(one[0], (*above, kind)) for one in self.of_type[kind])

    def sample(self, method, field, kind):
        if inner(kind):
            return [self.sample(method, field, inner(kind))]
        if kind in PEOPLE:
            if field in ("bot", "group"):
                return f"@your_{field}"
            own = kind != "InputChannel" and method.split(".")[-1].startswith("send") or kind == "InputUser" and reads(method)
            return "me" if own else "@telegram" if reads(method) else "@your_channel" if kind == "InputChannel" else "@username"
        if kind in PLAIN or kind in OBJECTS:
            return PLAIN.get(kind, OBJECTS.get(kind))
        if kind == "string":
            return TEXTS.get(field, f"<{field}>")
        if kind in ("int", "long"):
            if field in NUMBERS:
                return NUMBERS[field]
            if field.startswith(("offset", "add")):
                return 0
            return 42 if kind == "int" and field.endswith("id") or field.startswith(("max", "min")) else 1234567890 if kind == "long" else 1
        useful = [one for one in self.of_type[kind] if not re.search(r"(Empty|Unspecified|Default)$", one[0])] or self.of_type[kind]
        return self.made(min(useful, key=lambda one: self.cost(one[0], (kind,))), method)

    def made(self, one, method=""):
        name, _, fields, _, _ = one
        value = lambda field, kind: NUMBERS[field] if kind == "double" and field in NUMBERS else self.sample(method, field, kind)
        return {"_": name, **{field: value(field, kind) for field, kind, flag in fields if kind != "#" and not flag and not self.usual(name, field, kind, False)}}

    def example(self, method):
        name, _, fields, _, _ = self.methods[method]
        wanted = lambda field, kind, flag: field in ALSO.get(name, ()) if flag else field == "limit" or not self.usual(name, field, kind)
        return {field: self.sample(name, field, kind) for field, kind, flag in fields if kind != "#" and wanted(field, kind, flag)}

    def needed(self, method):
        return [field for field, kind, flag in self.methods[method][2] if kind != "#" and not flag and not self.usual(method, field, kind)]

    def words(self, method):
        if method in self.about:
            return self.about[method][:2]
        simple = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", method.split(".")[-1])
        return simple[0].upper() + simple[1:].lower() + ".", False

    def meaning(self, method, field, kind):
        names = [f"{method} {field}", *([f"get {field}:{kind}", f"get {field}"] if reads(method) else []), field]
        return next((self.meanings[name] for name in names if name in self.meanings), "")

    def problems(self):
        return [f"source/schema/methods.txt: {name} should be {'added' if name in self.methods else 'removed'}" for name in sorted({*self.about} ^ {*self.methods})]

    def tested(self):
        return json.dumps([[name, self.example(name), self.needed(name)] for name in self.methods])


class RawPages:
    def __init__(self, view, raw, known):
        import parts
        self.view, self.raw, self.known, self.parts = view, raw, known, parts
        self.line = view.simple.line
        self.made = {"raw": self.groups, "raw-types": self.types}

    def kind(self, kind, short=False):
        if inner(kind):
            few = MANY.get(inner(kind)) if not (short and inner(kind) in self.raw.of_type) else None
            return "list of " + (self.line(few) if few else self.kind(inner(kind), short))
        if kind in WORDS and not (short and kind in self.raw.of_type):
            return self.line(WORDS[kind])
        return self.view.link("raw-type", kind) if kind in self.raw.of_type else f"<code>{kind}</code>"

    def methods_of(self, names):
        return self.parts.rows((self.old(name), self.view.link("raw", name), self.line(self.raw.words(name)[0])) for name in names)

    def old(self, name):
        return re.sub(r"\W", "", name).lower()

    def groups(self):
        out = [f"<p>{len(self.raw.methods)} methods of layer {self.raw.layer}:</p>\n", '<ul class="cards small">\n']
        out += [f'<li><a href="{self.view.needed_url("raw-group", name)}"><b>{name}</b><span>{len(names)}</span></a></li>\n' for name, names in self.raw.groups.items()]
        return "".join([*out, "</ul>\n"])

    def group(self, name):
        names = self.raw.groups[name]
        out = [self.parts.lead(f"{len(names)} {'method' if len(names) == 1 else 'methods'} of Telegram itself.")]
        if name in GROUPS:
            out.append(self.parts.box("note", "Note", self.line(GROUPS[name])))
        return "".join([*out, self.methods_of(names)])

    def types(self):
        out = []
        for title, names in (("Taken by methods", self.raw.asked), ("Only in answers", {*self.raw.of_type} - self.raw.asked)):
            shown = ((self.old(name), self.view.link("raw-type", name), ", ".join(f"<code>{one[0]}</code>" for one in self.raw.of_type[name][:6]) + (f" and {len(self.raw.of_type[name]) - 6} more" if len(self.raw.of_type[name]) > 6 else "")) for name in sorted(names, key=lambda name: ("." in name, name.lower())))
            out += [self.parts.heading(title), self.parts.rows(shown)]
        return "".join(out)

    def param(self, method, fields, field, kind, flag):
        usual = None if flag else self.raw.usual(method, field, kind)
        friends = [name for name, other, sign in fields if flag and sign == flag and name != field and other != "true"] if kind != "true" else []
        text = self.line(self.parts.sentence(self.raw.meaning(method, field, kind))) if self.raw.meaning(method, field, kind) else ""
        if friends:
            text += f" Only together with {', '.join(f'<code>{name}</code>' for name in friends)}."
        extra = self.parts.free() if flag else self.parts.need() if usual is None else f' <span class="usual">{usual}</span>' if usual in FILLED else self.parts.usual(usual)
        return self.parts.item(field, field, text, self.parts.kinds(self.kind(kind)) + extra)

    def method(self, name):
        _, _, fields, gives, _ = self.raw.methods[name]
        fields = [one for one in fields if one[1] != "#"]
        text, careful = self.raw.words(name)
        out = [self.parts.lead(self.line(text))] + ([self.parts.box("warning", "Careful", "This cannot be undone, or it changes something important.")] if careful else [])
        out += [self.parts.heading("Example"), self.view.call_block([(f"raw/{name}", self.raw.example(name))])]
        needs = lambda one: bool(one[2] or self.raw.usual(name, one[0], one[1]))
        out.append(self.parts.heading("Parameters"))
        out.append(self.parts.items(self.param(name, fields, *one) for one in sorted(fields, key=needs)) if fields else "<p>This method takes none.</p>\n")
        shown = "That of the other method" if gives == "X" else self.kind(gives, True)
        out += [self.parts.heading("Returns"), f"<p>{shown[:1].upper() + shown[1:]}.</p>\n"]
        easier = [one for one, raw in self.view.site.behind.items() if raw == name]
        more = [("Easier with", [self.view.link("method", one) for one in easier]), ("Telegram's own words", [f'<a href="{TELEGRAM}/{name}" rel="noopener">core.telegram.org</a>'] if name in self.known else [])]
        return "".join([*out, self.parts.heading("See also") + self.parts.ways(more) if any(links for _, links in more) else ""])

    def type(self, name):
        link = lambda kind, all: [self.view.link(kind, one) for one in all]
        out = [self.parts.ways([("Taken by", link("raw", self.raw.takers[name])), ("Returned by", link("raw", self.raw.givers[name])), ("Part of", link("raw-type", self.raw.holders[name]))])]
        if name in PEOPLE:
            out.append(self.parts.box("tip", "Easier", self.line("A number, a `@username` or `me` is enough.")))
        for one in self.raw.of_type[name]:
            fields = [field for field in one[2] if field[1] != "#"]
            out.append(self.parts.heading(one[0], one[0]))
            if name in self.raw.asked and name not in PEOPLE:
                out.append(self.view.code("json", json.dumps(self.raw.made(one), ensure_ascii=False)))
            out.append(self.parts.items(self.parts.item(f"{one[0]}-{field}", field, "", self.parts.kinds(self.kind(kind, True)) + (self.parts.free() if flag else "")) for field, kind, flag in fields) if fields else "<p>It has no fields.</p>\n")
        return "".join(out)
