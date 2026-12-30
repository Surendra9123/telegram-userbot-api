# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, os, re

import calls, marks
from calls import camel, snake
from constants import EDITIONS, OF_EDITION, RAW, RAW_TABS, REPOSITORY, ROOT, TABS
from parts import escape

CONSTANTS = {"python": {"true": "True", "false": "False", "none": "None"}, "javascript": {"none": "undefined"}}


class View:
    def __init__(self, site, edition):
        self.site, self.facts, self.edition = site, site.facts, edition
        self.simple = marks.Marks(self)
        facts, name = self.facts, self.name
        self.methods = {name("method", one): one for one in facts.methods if self.there("method", one)}
        self.events = {name("event", one.name): one.name for one in facts.events if one.name in facts.updates}
        self.filters = {self.filter_name(one.name): one.name for one in facts.filters.entries}
        self.functions = {name("function", one.name): one.name for one in facts.functions.entries}
        self.gives = {}
        for owner, given, method, _ in facts.shortcuts:
            self.gives.setdefault(camel(given) if edition == "javascript" else given, []).append(owner)

    def there(self, kind, name):
        return (self.edition, kind, name) in self.site.places

    def filter_name(self, name):
        return ("privateChat" if name == "private" else camel(name)) if self.edition == "javascript" else name

    def name(self, kind, name):
        python, script = self.edition == "python", self.edition == "javascript"
        if kind == "method":
            return snake(name) if python else name
        if kind == "event":
            return f"on_{name}" if python else camel(f"on_{name}") if script else name
        if kind in ("option", "function", "bound"):
            return camel(name) if script else name
        if kind == "field":
            return "from_user" if python and name == "from" else name
        return self.filter_name(name) if kind == "filter" else name

    def url(self, kind, name, part=""):
        order = [self.edition, *(("languages", "python", "javascript") if self.edition == RAW else ("python", "javascript", "languages")), RAW]
        found = next((self.site.places[one, kind, name] for one in order if (one, kind, name) in self.site.places), None)
        return None if found is None else f"@/{found}" + (f"#{part}" if part else "")

    def needed_url(self, kind, name, part=""):
        found = self.url(kind, name, part)
        if found is None:
            raise SystemExit(f"docs: there is no {kind} {name}, needed for {self.edition}")
        return found

    def goal(self, href):
        kind, colon, rest = href.partition(":")
        name, _, part = rest.partition("#")
        if not colon or kind in ("http", "https", "mailto"):
            return href
        if kind == "repo":
            return f"{REPOSITORY}/{'tree' if name.endswith('/') else 'blob'}/main/{rest}"
        if kind == "site":
            return f"@/{rest}"
        return self.needed_url({"guide": "page"}.get(kind, kind), name, part)

    def link(self, kind, name, shown=None, part="", code=True):
        to, shown = self.url(kind, name, part), escape(shown or self.name(kind, name))
        inside = f"<code>{shown}</code>" if code else shown
        about = self.about(kind, name)
        return inside if to is None else f'<a href="{escape(to)}"' + (f' title="{escape(about)}"' if about else "") + f">{inside}</a>"

    def about(self, kind, name):
        if kind == "method" and name in self.facts.methods:
            return re.sub(r"[`{}]|\[|\]\([^)]*\)", "", self.facts.methods[name].about)
        return ""

    def choice(self, parts):
        parts = [part.strip() for part in parts]
        at = [*EDITIONS].index(self.edition) if self.edition in EDITIONS else 2
        return parts[at] if at < len(parts) else "" if len(parts) == 2 and at == 2 else parts[-1]

    def bound(self, owner, given):
        first = owner[0].lower() + owner[1:]
        return {"python": f"{snake(first)}.{given}", "javascript": f"{first}.{camel(given)}"}.get(self.edition, f"{first}.{given}")

    def mark(self, text):
        text = text.strip()
        for start, kind in (("on ", "event"), (":", "option"), ("raw ", "raw")):
            if text.startswith(start):
                name = text[len(start):]
                part = snake(name) if kind == "option" else ""
                return self.link("page", "client", self.name("option", name), self.name("option", name)) if kind == "option" else self.link(kind, name, None, part) if self.url(kind, name) else None
        if text in ("true", "false", "none"):
            return f"<code>{CONSTANTS.get(self.edition, {}).get(text, text)}</code>"
        if text in self.facts.methods:
            return self.link("method", text)
        if text in self.facts.types:
            return self.link("type", text)
        if text.startswith("filters.") and any(one.name == text[8:] for one in self.facts.filters.entries):
            name = self.name("filter", text[8:])
            return self.link("page", "filter-list", f"filters.{name}", name)
        if text.startswith("client.") and any(one.name == text[7:] for one in self.facts.functions.entries):
            name = self.name("function", text[7:])
            return self.link("page", "client", f"app.{name}()", name)
        owner, _, given = text.partition(".")
        owner = owner[:1].upper() + owner[1:]
        if any(one == owner and word == given for one, word, _, _ in self.facts.shortcuts):
            return self.link("type", owner, self.bound(owner, given), camel(given) if self.edition == "javascript" else given)
        return None

    def word(self, text, exact=False):
        if exact:
            return f"<code>{escape(text)}</code>"
        if text in self.facts.methods:
            return self.link("method", text)
        if text in ("true", "false"):
            return self.mark(text)
        if text in self.facts.types:
            return self.link("type", text)
        if text[:1] in "{[":
            value = marks.json_or_none(text)
            if isinstance(value, (dict, list)) and value:
                text = {"python": calls.python_value, "javascript": calls.script_value}.get(self.edition, calls.json_text)(value)
        return f"<code>{escape(text)}</code>"

    def goal_in_code(self, before, name):
        if before.endswith("filters.") and name in self.filters:
            return self.url("page", "filter-list", name), ""
        if re.search(r"\b(app|client|other|bot|Client)\.$", before):
            if name in self.functions:
                return self.url("page", "client", name), ""
            if name in self.events:
                return self.url("event", self.events[name]), ""
            if name in self.methods:
                return self.url("method", self.methods[name]), self.about("method", self.methods[name])
        elif before.endswith(".") and name in self.gives:
            owners = self.gives[name]
            word = re.search(r"(\w+)\.$", before)
            wanted = {"message": "Message", "query": "CallbackQuery", "story": "Story", "call": "Call", "album": "Album", "chat": "Chat", "from_user": "User", "from": "User", "user": "User", "login": "NewLogin", "gift": "OwnedGift"}.get(word[1] if word else "", "Message")
            return self.url("type", wanted if wanted in owners else owners[0], name), ""
        return None, ""

    def linked(self, language):
        if OF_EDITION.get(language) == self.edition:
            def link(value, before, _):
                found = re.fullmatch(r"(@?[\w.]*\.)?(\w+)", value)
                to, about = self.goal_in_code(before + (found[1] or ""), found[2]) if found else (None, "")
                return to and f'{escape(found[1] or "")}<a href="{escape(to)}"' + (f' title="{escape(about)}"' if about else "") + f">{found[2]}</a>"
            return link
        if self.edition == "languages" and (language in TABS or language in ("json", "bash")):
            def link(value, *_):
                change = lambda m: self.link("method", m[0], code=False) if m[0] in self.facts.methods else m[0]
                return re.sub(r"\b[a-z]+[A-Z]\w+\b", change, escape(value, quote=False))
            return link
        return None

    def code(self, language, text, title=""):
        return marks.block(language, marks.colored(language, text, self.linked(language)), title)

    def calls(self, text):
        known, lines = self.facts, [line.split(" ", 1) for line in text.strip().splitlines()]
        given = [(name, json.loads(rest[0]) if rest else {}) for name, *rest in lines]
        for name, params in given:
            unknown = {*params} - {one.name for one in known.methods[name].params} if name in known.methods else {name} if not name.startswith("raw/") else {}
            if unknown:
                raise SystemExit(f"docs: {name} does not know {', '.join(unknown)}")
        return self.call_block(given)

    def call_block(self, given):
        raw = lambda name: name.removeprefix("raw/") if name.startswith("raw/") else None
        python = lambda name, params: calls.python_raw(raw(name), params) if raw(name) else calls.python(name, params, known.needed(name))
        script = lambda name, params: calls.script_raw(raw(name), params) if raw(name) else calls.script(name, params, known.needed(name))
        known, of = self.facts, {"python": python, "javascript": script}
        whole = lambda make: "\n".join(make(name, params) for name, params in given)
        if self.edition in of:
            return self.code(self.edition, whole(of[self.edition]))
        names = RAW_TABS if self.edition == RAW else TABS
        panes = {}
        for key in names:
            text = whole(of.get(key) or (lambda name, params: calls.other(key, raw(name) or name, params, raw(name) is not None)))
            panes[key] = marks.colored(key, text, self.linked(key))
        return marks.tabs(panes, names)

    def included(self, path):
        with open(os.path.join(ROOT, path), encoding="utf-8") as file:
            text = marks.without_licence(file.read())
        language = path.rsplit(".", 1)[1]
        language = {"py": "python", "mjs": "javascript", "sh": "bash", "rb": "ruby", "cs": "csharp", "rs": "rust"}.get(language, language)
        inside = marks.colored(language, text, self.linked(language))
        return f'<div class="code long"><div class="bar"><a href="{REPOSITORY}/blob/main/{path}" rel="noopener">{path}</a><button class="copy" type="button">Copy</button></div><pre><code>{inside}</code></pre></div>\n'
