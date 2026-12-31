# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os, re
from collections import defaultdict

import calls, examples, facts, parts, values
from calls import camel
from constants import ABOUT_TYPES, CONTENT_FILTERS, FIELD_WORDS, FLOW_GROUPS, KIND_WORDS, LAST_GROUPS, LONG_ANSWER, MIN_GROUP, REPOSITORY, ROOT, SERVICE_FILTERS, TRANSFER_WORDS, WHO_FILTERS
from parts import badge, box, escape, first, folded, heading, item, items, kinds, lead, need, rows, sentence, usable

SETTING = re.compile(r"\b[A-Z]+_[A-Z_]+\b|\b[A-Z]{4,}=\w+|\b\w+://(?:\S+:port\b|\w+@\w+\b)?|\b\w+_\w+\b|\b[a-z]+[A-Z]\w+\b|\b(?:\d+\.){3}\d+|::1")

class Reference:
    def __init__(self, view):
        self.view, self.facts, self.edition = view, view.facts, view.edition
        self.line = view.simple.line
        self.made = {"methods": self.methods, "types": self.types, "updates": self.updates, "filters": self.filters, "client": self.client, "settings": self.settings, "languages": self.languages}

    def kind(self, kind):
        if kind.endswith("[][]"):
            return ("rows of " if kind == "Button[][]" else "list of lists of ") + self.kind(kind[:-4])
        if kind.endswith("[]"):
            return "list of " + self.kind(kind[:-2])
        words = FIELD_WORDS[self.edition].get(kind)
        return f"<code>{words}</code>" if words else self.view.link("type", kind)

    def words(self, kind):
        return " <i>or</i> ".join(f"<code>{escape(word)}</code>" for word in dict.fromkeys(kind.split(" | ")))

    def param(self, one):
        return item(one.name, one.name, self.line(one.about), kinds(self.words(KIND_WORDS[self.edition].get(one.kind, one.kind))) + (need() if one.needed else ""))

    def params(self, method):
        if not method.params:
            return heading("Parameters") + "<p>This method takes none.</p>\n"
        needed, free = ([one for one in method.params if one.needed is wanted] for wanted in (True, False))
        sizes = defaultdict(int)
        for one in free:
            sizes[one.origin] += 1
        apart = {origin: FLOW_GROUPS[origin] for origin in LAST_GROUPS if sizes[origin] >= MIN_GROUP}
        plain = [one for one in free if one.origin not in apart]
        out = [heading("Parameters")] + ([items(map(self.param, needed))] if needed else [])
        if plain:
            out += [heading("Optional", level=3), items(map(self.param, plain))]
        for title in dict.fromkeys(apart.values()):
            out += [heading(title, level=3), items(self.param(one) for one in free if apart.get(one.origin) == title)]
        if method.name in self.facts.uploading and TRANSFER_WORDS[self.edition]:
            out += [heading("During the upload", level=3), items(item(name, name, self.line(about), kinds(self.words(kind))) for name, (kind, about) in TRANSFER_WORDS[self.edition].items())]
        return "".join(out)

    def answer(self, gives):
        kind = gives.replace("[]", "")
        if gives == "bool":
            return heading("Returns") + f"<p>{self.view.word('true')}. With {self.view.word('false')} Telegram took the request, but there was nothing to do.</p>\n"
        about = self.facts.types[kind][0]["about"] if kind in self.facts.types else ""
        shown = self.kind(gives)
        out = [heading("Returns"), f"<p>{shown[:1].upper() + shown[1:]}.{' ' + self.line(first(about)) if about else ''}</p>\n"]
        if kind in self.facts.objects and kind != "Object":
            value = self.facts.samples.example(kind)
            text = calls.json_text([value] if gives.endswith("[]") else value) if len(values.short(value)) < LONG_ANSWER else values.written(value)
            out.append(folded("Example of an answer", self.view.code("json", text), self.edition == "languages"))
        return "".join(out)

    def signature(self, name, method):
        needed = [one.name for one in method.params if one.needed]
        more = len(method.params) > len(needed)
        if self.edition == "languages":
            return ""
        script = self.edition == "javascript"
        inside = ", ".join([*needed, *(["{ … }" if script else "…"] if more else [])])
        return f'<p class="signature"><code><i>{"await " if script else ""}app.</i><b>{self.view.name("method", name)}</b>({escape(inside)})</code></p>\n'

    def method(self, name):
        method, view = self.facts.methods[name], self.view
        out = [self.signature(name, method), lead(self.line(method.about)), usable(method.mark)]
        if method.careful:
            out.append(box("warning", "Careful", "This cannot be undone."))
        out += [box("note", "Note", self.line(one)) for one in method.notes]
        out += [heading("Example"), view.call_block([(name, self.facts.example(name))])]
        if self.edition == "python":
            out.append(f'<p class="hint">Inside <code>async def</code> write <code>await</code> in front of it, see <a href="{view.needed_url("page", "async")}">With async</a>.</p>\n')
        out += [self.params(method), self.answer(method.gives), self.shorter(name), self.around(name)]
        return "".join(out)

    def shorter(self, name):
        found = self.facts.bound.get(name, [])
        if not found or self.edition == "languages":
            return ""
        out = []
        for owner, given, fixed in found:
            left = [one.name for one in self.facts.methods[name].params if one.needed and one.name not in fixed]
            word = camel(given) if self.edition == "javascript" else given
            out.append(f'<li><a href="{self.view.needed_url("type", owner, word)}"><code>{escape(self.view.bound(owner, given))}({escape(", ".join(left))})</code></a></li>\n')
        return heading("Shortcuts") + "<p>An object that you have already knows the rest:</p>\n" + '<ul class="short">\n' + "".join(out) + "</ul>\n"

    def around(self, name):
        raw, out = self.view.site.behind.get(name), []
        if raw:
            out.append(("Telegram's own method", [self.view.link("raw", raw)]))
        if name in self.view.site.mentions.get(self.edition, {}):
            out.append(("Read more", self.view.site.mentions[self.edition][name]))
        return heading("See also") + parts.ways(out) if out else ""

    def methods(self):
        shown = [(group, [name for name in names if self.view.there("method", name)]) for group, names in self.facts.groups]
        out = []
        for group, names in shown:
            if names:
                out += [heading(group.title, group.key), f"<p>{self.line(group.about)}</p>\n"]
                out.append(rows(("", self.view.link("method", name), self.line(self.facts.methods[name].about) + badge(self.facts.methods[name].mark)) for name in names))
        return "".join(out)

    def types(self):
        out = [f"<p>{self.line(ABOUT_TYPES[self.edition])}</p>\n"]
        for page in self.facts.type_pages:
            out += [heading(page["title"], page["file"]), f"<p>{self.line(sentence(page['about']))}</p>\n"]
            out.append(rows(("", self.view.link("type", one["name"]), self.line(first(one["about"]))) for one in page["types"]))
        return "".join(out)

    def field(self, field, kind, free, about):
        return item(field, self.view.name("field", field), self.line(sentence(about)), kinds(self.kind(kind)) + (parts.free() if free else ""))

    def type(self, name):
        one, _ = self.facts.types[name]
        out = [lead(self.line(sentence(one["about"]))), self.ways(name)]
        for title, fields in one["parts"]:
            if fields:
                out += [heading(title or "Fields", level=3 if title and out[2:] else 2), items(self.field(*field) for field in fields)]
        bound = [(given, method, fixed) for owner, given, method, fixed in self.facts.shortcuts if owner == name]
        if bound and self.edition != "languages":
            out += [heading("What it can do"), items(self.bound(name, *some) for some in bound)]
        out += [heading("Example"), self.view.code("json", values.written(self.facts.samples.example(name)))]
        return "".join(out)

    def bound(self, owner, given, method, fixed):
        word = camel(given) if self.edition == "javascript" else given
        about = self.facts.methods[method]
        left = [one.name for one in about.params if one.needed and one.name not in fixed]
        inside = ", ".join([*left, *(["…"] if len(about.params) > len(left) + len(fixed) else [])])
        return item(word, escape(f"{word}({inside})"), f"{self.line(about.about)} The same as {self.view.link('method', method)}.")

    def ways(self, name):
        givers = [method for method, one in self.facts.methods.items() if one.gives and one.gives.replace("[]", "") == name and self.view.there("method", method)]
        events = [one.name for one in self.facts.events if (self.facts.updates.get(one.name) or ("", ""))[1] == name]
        inside = [other for other, fields in self.facts.objects.items() if other not in (name, "Update") and any(kind.replace("[]", "") == name for _, kind, _ in fields)]
        return parts.ways([(title, [self.view.link(kind, one) for one in all]) for title, all, kind in (("Returned by", givers, "method"), ("Comes with", events, "event"), ("Part of", inside, "type"))])

    def event(self, name):
        entry = next(one for one in self.facts.events if one.name == name)
        found, shape = self.facts.updates.get(name, ([name], None))
        view, python = self.view, self.edition == "python"
        shown, out = view.name("event", name), []
        if self.edition != "languages":
            head = (f'on_update</b>("{name}", ' if python else f'onUpdate</b>("{name}", ') if name not in self.facts.updates else f"{shown}</b>("
            out.append(f'<p class="signature"><code><i>{"@" if python else ""}app.</i><b>{head}{"filters, group=0" if python else "…filters, function"})</code></p>\n')
        out += [lead(self.line(entry.about)), usable(entry.mark), *(box("note", "Note", self.line(one)) for one in entry.notes), heading("Example"), examples.event(view, name, found, shape), heading("What you get")]
        if shape in self.facts.types:
            out.append(f"<p>{self.kind(shape)}: {self.line(first(self.facts.types[shape][0]['about']))}</p>\n")
        else:
            out.append(f'<p>An object as Telegram sends it. <a href="{view.needed_url("raw", "")}">Telegram\'s own types</a></p>\n')
        if self.edition == "languages":
            out.append(examples.update(view, found[0], shape))
            out.append(f"<p>In <code>allowed_updates</code> it is called {' or '.join(f'<code>{kind}</code>' for kind in found)}.</p>\n")
        actions = [given for owner, given, method, _ in self.facts.shortcuts if owner == shape and not method.startswith(("get", "translate"))]
        if actions and self.edition != "languages":
            names = [camel(given) if self.edition == "javascript" else given for given in actions]
            out += [heading("Actions"), f'<p>These can stand behind it instead of a function, see <a href="{view.needed_url("page", "actions")}">Actions</a>.</p>\n', '<p class="names">', " ".join(view.link("type", shape, word, word) for word in names), "</p>\n"]
        return "".join(out)

    def updates(self):
        out, there = [], [one for one in self.facts.events if self.view.there("event", one.name)]
        for title, mark in (("For everybody", None), ("Only for user accounts", "users"), ("Only for bots", "bots")):
            out += [heading(title), rows(("", self.view.link("event", one.name), self.line(one.about)) for one in there if one.mark == mark)]
        if self.edition != "languages":
            life = [one for one in self.facts.functions.entries if re.fullmatch(r"on_(start|stop|connect|disconnect|error|update)", one.name)]
            names = [self.view.name("function", one.name) for one in life]
            out += [heading("Start, stop, connection, errors"), rows(("", self.view.link("page", "client", name, name), self.line(one.about)) for name, one in zip(names, life))]
        return "".join(out)

    def filters(self):
        there = facts.python_filters() if self.edition == "python" else facts.script_filters()
        left, out = [(self.view.filter_name(one.name), one) for one in self.facts.filters.entries], []
        left = [(name, one) for name, one in left if name in there]
        sorts = [
            ("With a value", lambda name, one: "(" in there[name]), ("Who and where", lambda name, one: one.name in WHO_FILTERS), ("What is in it", lambda name, one: one.name in CONTENT_FILTERS),
            ("Messages by Telegram itself", lambda name, one: one.name in SERVICE_FILTERS), ("More", lambda name, one: True),
        ]
        for title, test in sorts:
            some = [pair for pair in left if test(*pair)]
            left = [pair for pair in left if pair not in some]
            out += [heading(title), items(item(name, escape("filters." + short_script(there[name], "function ")), self.line(one.about)) for name, one in some)]
        return "".join(out)

    def client(self):
        python, out = self.edition == "python", []
        if python:
            given = {name: (kind, usual) for name, kind, usual in facts.python_params(facts.python_functions("client.py", "Client")["__init__"])}
        else:
            given = {"name": ("string", '"my_account"')} | {name: (kind, None) for name, kind in facts.script_options().items()}
        for one in self.facts.options.entries:
            name = self.view.name("option", one.name)
            if name in given:
                kind, usual = given[name]
                shown = parts.usual(usual) if usual not in (None, "None") else ""
                out.append(item(name, name, self.line(one.about), kinds(self.words(short_kind(kind))) + shown))
        functions = [item(self.view.name("function", one.name), escape(head), self.line(one.about)) for one in self.facts.functions.entries for head in self.heads(one.name)]
        return "".join([heading("Settings"), f"<p>{self.line(self.facts.options.about)}</p>\n", items(out), heading("Functions"), f"<p>{self.line(self.facts.functions.about)}</p>\n", items(functions)])

    def heads(self, name):
        if self.edition == "python":
            found = facts.python_functions("client.py", "Client").get(name)
            if found:
                return [f"{name}({', '.join(one if usual is None else f'{one}={usual}' for one, _, usual in facts.python_params(found))})"]
            return [name if name == "me" else "on_error(*errors)" if name == "on_error" else f"{name}(function)" if name != "on_update" else "on_update(kinds, filters=None, group=0)"]
        found = facts.script_functions().get(camel(name))
        return [short_script(found[0])] if found else []

    def settings(self):
        with open(os.path.join(ROOT, ".env.example"), encoding="utf-8") as file:
            blocks = file.read().split("\n\n")[1:]
        out = []
        for block in blocks:
            head, *lines = block.strip().splitlines()
            title, _, more = head[2:].partition(" (0 = no limit)")
            out += [heading(title), f"<p>0 means no limit{more or '.'}</p>\n" if "(0" in head else ""]
            made, about = [], ""
            for line in lines:
                if line.startswith("# "):
                    about = line[2:]
                    continue
                name, usual = line.lstrip("#").split("=", 1)
                careful = re.search(r" \[(\w+)\]$", about)
                shown = (parts.usual(usual) if usual else "") + (parts.usual(careful[1], "with PUBLIC=yes") if careful else "")
                about = SETTING.sub(r"`\g<0>`", re.sub(r" \[\w+\]$", "", about)).replace(" given in brackets below", " shown below")
                made.append(item(name.lower(), name, self.line(about.replace("my.telegram.org", "[my.telegram.org](https://my.telegram.org)")), shown))
            out.append(items(made))
        return "".join(out)

    def languages(self):
        return '<ul class="cards">\n' + "".join(f'<li><a href="{self.view.needed_url("page", key)}"><b>{escape(title)}</b><span>{escape(about)}</span></a></li>\n' for key, title, about in self.view.site.languages) + "</ul>\n"

    def missing(self):
        python = self.edition == "python"
        if self.edition == "languages":
            return []
        there = {*(facts.python_filters() if python else facts.script_filters())}
        out = [f"packages/client.txt: the filter {name} is missing" for name in there - {self.view.filter_name(one.name) for one in self.facts.filters.entries}]
        options = {name for name, *_ in facts.python_params(facts.python_functions("client.py", "Client")["__init__"]) if name != "*"} if python else {*facts.script_options()}
        out += [f"packages/client.txt: the setting {name} is missing" for name in options - {self.view.name("option", one.name) for one in self.facts.options.entries}]
        public = {name for name in facts.python_functions("client.py", "Client") if name[0] != "_"} if python else {name for name in facts.script_functions() if name not in ("constructor", "name")}
        return out + [f"packages/client.txt: the function {name} is missing" for name in public - {self.view.name("function", one.name) for one in self.facts.functions.entries}]


def short_kind(kind):
    kind = re.sub(r"\{[^}]*\}", "object", kind.replace("Record<string, any>", "object")).replace("(string | object)[]", "array")
    kind = kind.replace("Sequence[any]", "list")
    return "string" if all(one[0] == '"' for one in kind.split(" | ")) else kind


def short_script(text, _=""):
    name, rest = re.fullmatch(r"(\w+)(.*)", text, re.S).groups()
    if ":" not in rest:
        return name + rest if rest.startswith("(") else name
    inside = re.sub(r"\): [^()]*$|\)$", "", rest[1:]) if rest.startswith("(") else None
    if inside is None:
        return name
    names, depth, last = [], 0, ""
    for sign in inside + ",":
        depth += (sign in "([{<") - (sign in ")]}>" and not last.endswith("="))
        if sign == "," and depth <= 0:
            names.append(re.match(r"\s*(\.\.\.)?(\w+)", last))
            last = ""
        else:
            last += sign
    return f"{name}({', '.join(('…' if found[1] else '') + found[2] for found in names if found)})"
