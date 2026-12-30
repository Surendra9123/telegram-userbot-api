# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os, re, sys
from collections import namedtuple

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bench"))
import facts, marks, raw
import page as bench
from constants import (
    AREAS, EDITIONS, FRONT, GUIDES, LANGUAGE_CARDS, LANGUAGE_PAGE, LANGUAGE_STARTS, LONG_NAME, LOST, PEOPLE_EDITIONS, RAW, RAW_TABS, REPOSITORY, ROOT, SEARCH_WORDS, SITE, TABS, THEME, TITLE,
)
from parts import escape, first, plain, soft
from reference import Reference
from view import View

Page = namedtuple("Page", "area kind name path title about source make")
Guide = namedtuple("Guide", "key file title menu about editions text")
HEAD = re.compile(r'<h([23]) id="([^"]+)"><a class="anchor"[^>]*>#</a>(.*?)</h\1>', re.S)


def text_of(path):
    with open(path, encoding="utf-8") as file:
        return file.read()


def guides():
    out = []
    for place, folders, names in os.walk(GUIDES):
        folders.sort()
        for name in sorted(name for name in names if name.endswith(".md")):
            path = os.path.join(place, name)
            _, head, text = re.split(r"^---\n", text_of(path), maxsplit=2, flags=re.M)
            given = dict(line.split(": ", 1) for line in head.strip().splitlines())
            wanted = given.get("for", " ".join(EDITIONS)).split()
            editions = [one for word in wanted for one in PEOPLE_EDITIONS.get(word, [word])]
            out.append(Guide(name.split(".")[0], os.path.relpath(path, ROOT), given["title"], given.get("menu", given["title"]), given["about"], editions, text))
    return out


def menu():
    out = []
    for line in text_of(os.path.join(GUIDES, "menu.txt")).splitlines():
        if line.startswith("["):
            out.append((line[1:-1], []))
        elif line.strip():
            out[-1][1].extend(line.split())
    return out


def languages():
    out = []
    for line in text_of(os.path.join(GUIDES, "languages.txt")).splitlines():
        if line.strip():
            key, *rest = [part.strip() for part in line.split("|")]
            out.append((key, dict(zip(LANGUAGE_PAGE, rest))))
    return out


class Site:
    def __init__(self, speed=None, known=None):
        self.speed = speed
        self.facts, self.raw = facts.Facts(), raw.Raw()
        self.behind = {name: one for name, one in facts.rust_rows().items() if one in self.raw.methods}
        self.guides, self.menu, self.own = guides(), menu(), languages()
        self.languages = [(key, one["title"], one["card"]) for key, one in self.own]
        self.places, self.pages, self.mentions = {}, [], {}
        self.placed()
        self.views = {area: View(self, area) for area in (*AREAS, FRONT)}
        for area, view in self.views.items():
            view.made = {**(raw.RawPages(view, self.raw, known or set()) if area == RAW else Reference(view)).made, "start": self.start, "speed": lambda view=view: marks.Marks(view).page(bench.text(self.speed))}
        self.books = {area: Reference(self.views[area]) for area in EDITIONS}
        self.raw_book = raw.RawPages(self.views[RAW], self.raw, known or set())
        self.written()
        self.by_path = {page.path: page for page in self.pages}
        self.order = {area: self.flat(area) for area in AREAS}
        self.noted()

    def placed(self):
        put = lambda area, kind, name, path: self.places.__setitem__((area, kind, name), path)
        for one in self.guides:
            for area in one.editions:
                start = one.key == ("raw" if area == RAW else "home")
                put(area, *(("raw", "") if start and area == RAW else ("page", one.key)), f"{area}/" + ("" if start else f"{one.key.removeprefix('raw-') if area == RAW else one.key}/"))
        for key, _ in self.own:
            put("languages", "page", key, f"languages/{key}/")
        for area in EDITIONS:
            shown = View.name
            fake = type("Name", (), {"edition": area, "filter_name": View.filter_name})()
            for name, method in self.facts.methods.items():
                if area == "languages" or method.group != "receive":
                    put(area, "method", name, f"{area}/methods/{shown(fake, 'method', name)}/")
            for name in self.facts.types:
                put(area, "type", name, f"{area}/types/{name}/")
            for one in self.facts.events:
                put(area, "event", one.name, f"{area}/{'updates' if area == 'languages' else 'handlers'}/{shown(fake, 'event', one.name)}/")
        for group, names in self.raw.groups.items():
            put(RAW, "raw-group", group, f"raw/{group}/")
            for name in names:
                put(RAW, "raw", name, f"raw/{group}/{name.split('.')[-1]}/")
        for name in self.raw.of_type:
            put(RAW, "raw-type", name, f"raw/types/{name}/")

    def written(self):
        for area, view in self.views.items():
            for one in self.guides:
                if area in one.editions:
                    self.guide(view, one)
        template = next(one for one in self.guides if one.key == "language")
        for key, given in self.own:
            given["menu"] = template.menu.replace("%title%", given["title"])
            fill = lambda text: re.sub(r"%(\w+)%", lambda found: given[found[1]], text)
            text = re.sub(r"^%\?(\w+)% (.*)\n", lambda found: found[2] + "\n" if given[found[1]] else "", template.text, flags=re.M)
            self.guide(self.views["languages"], template._replace(key=key, title=fill(template.title), menu=fill(template.menu), about=fill(template.about), text=fill(text)))
        for area, book in self.books.items():
            view = self.views[area]
            for name, method in self.facts.methods.items():
                if view.there("method", name):
                    self.add(view, "method", name, view.name("method", name), plain(view.simple.line(first(method.about))), f"packages/words.txt#L{method.line}", lambda book=book, name=name: book.method(name))
            for name, (one, _) in self.facts.types.items():
                self.add(view, "type", name, name, plain(view.simple.line(first(one["about"]))), "packages/types.txt", lambda book=book, name=name: book.type(name))
            for one in self.facts.events:
                self.add(view, "event", one.name, view.name("event", one.name), plain(view.simple.line(first(one.about))), f"packages/client.txt#L{one.line}", lambda book=book, name=one.name: book.event(name))
        view, book = self.views[RAW], self.raw_book
        for group, names in self.raw.groups.items():
            self.add(view, "raw-group", group, group, f"The {len(names)} methods of the group {group}.", "source/schema/methods.txt", lambda group=group: book.group(group))
            for name in names:
                self.add(view, "raw", name, name, plain(self.raw.words(name)[0]), f"source/schema/methods.txt#L{self.raw.about[name][2]}", lambda name=name: book.method(name))
        for name in self.raw.of_type:
            self.add(view, "raw-type", name, name, f"The type {name} of Telegram itself.", "source/schema/api.tl", lambda name=name: book.type(name))

    def add(self, view, kind, name, title, about, source, make):
        self.pages.append(Page(view.edition, kind, name, self.places[view.edition, kind, name], title, about, source, make))

    def guide(self, view, one):
        if one.key == "language" or view.edition == FRONT:
            return
        one = one._replace(text=one.text.replace("%version%", self.facts.version))
        kind, name = ("raw", "") if one.key == "raw" and view.edition == RAW else ("page", one.key)
        shared = len({*one.editions} & {*EDITIONS}) > 1
        words = lambda text: re.sub(r"\{\{(.*?)\}\}", lambda found: view.choice(found[1].split("||")), text)
        self.add(view, kind, name, words(one.title), words(one.about), one.file, lambda: marks.Marks(view, shared).page(one.text))

    def noted(self):
        for area in EDITIONS:
            back = {self.places[area, "method", name]: name for name in self.facts.methods if (area, "method", name) in self.places}
            found = self.mentions[area] = {}
            for page in self.pages:
                if page.area == area and page.kind == "page" and page.name not in ("methods", *(key for key, _ in self.own)):
                    for path in dict.fromkeys(re.findall(r'href="@/([^"#]+)', page.make())):
                        if path in back:
                            found.setdefault(back[path], []).append(f'<a href="@/{page.path}">{escape(page.title)}</a>')

    def menu_title(self, area, key):
        view, one = self.views[area], next((one for one in self.guides if one.key == key and area in one.editions), None)
        if one:
            return re.sub(r"\{\{(.*?)\}\}", lambda found: view.choice(found[1].split("||")), one.menu)
        return self.by_path[self.places[area, "page", key]].title

    def flat(self, area):
        out = []
        if area == RAW:
            out += [page for page in self.pages if page.area == RAW and page.kind in ("page",) or page.area == RAW and page.name == ""]
            for group, names in self.raw.groups.items():
                out += [self.by_path[self.places[RAW, "raw-group", group]]] + [self.by_path[self.places[RAW, "raw", name]] for name in names]
            return out
        for _, keys in self.menu:
            for key in keys:
                for one in ([key for key, _ in self.own] if key == "language" and area == "languages" else [key]):
                    path = self.places.get((area, "page", one))
                    if path in self.by_path and self.by_path[path].area == area:
                        out.append(self.by_path[path])
                kinds = {"methods": [("method", name) for _, names in self.facts.groups for name in names], "types": [("type", name) for name in self.facts.types], "updates": [("event", one.name) for one in self.facts.events]}
                out += [self.by_path[self.places[area, kind, name]] for kind, name in kinds.get(key, []) if (area, kind, name) in self.places]
        return out

    def side(self, page):
        if page.area == FRONT:
            return ""
        if page.area == RAW:
            return self.raw_side(page)
        out = []
        for title, keys in self.menu:
            links = []
            for key in keys:
                if key == "language":
                    links += [self.entry(page, self.places["languages", "page", one], given["menu"], one) for one, given in self.own if page.area == "languages"]
                    continue
                if key == "raw":
                    links.append(self.entry(page, "raw/", "Telegram's own methods"))
                    continue
                path = self.places.get((page.area, "page", key))
                if path is None:
                    continue
                links.append(self.entry(page, path, self.menu_title(page.area, key)) + self.under(page, key))
            if links:
                out.append(f"<h2>{escape(title)}</h2>\n<ul>\n{''.join(f'<li>{link}</li>{chr(10)}' for link in links)}</ul>\n")
        return "".join(out)

    def entry(self, page, path, title, language=None):
        here = ' class="here" aria-current="page"' if path == page.path else ""
        only = f' data-for="{language}"' if language else ""
        return f'<a href="@/{path}"{here}{only}>{soft(title) if len(title) > LONG_NAME else escape(title)}</a>'

    def under(self, page, key):
        view = self.views[page.area]
        if key == "methods" and (page.kind == "method" or page.name == "methods" and page.kind == "page"):
            out = []
            for group, names in self.facts.groups:
                names = [name for name in names if view.there("method", name)]
                if not names:
                    continue
                inside = "".join(f"<li>{self.entry(page, self.places[page.area, 'method', name], view.name('method', name))}</li>\n" for name in names) if page.name in names else ""
                out.append(f'<li><a href="@/{self.places[page.area, "page", "methods"]}#{group.key}"{" class=open" if inside else ""}>{escape(group.title)}</a>{f"<ul class=code-names>{chr(10)}{inside}</ul>" if inside else ""}</li>\n')
            return "<ul>\n" + "".join(out) + "</ul>\n"
        if key == "types" and (page.kind == "type" or page.name == "types" and page.kind == "page"):
            out = []
            for one in self.facts.type_pages:
                names = [each["name"] for each in one["types"]]
                inside = "".join(f"<li>{self.entry(page, self.places[page.area, 'type', name], name)}</li>\n" for name in names) if page.name in names and page.kind == "type" else ""
                out.append(f'<li><a href="@/{self.places[page.area, "page", "types"]}#{one["file"]}"{" class=open" if inside else ""}>{escape(one["title"])}</a>{f"<ul class=code-names>{chr(10)}{inside}</ul>" if inside else ""}</li>\n')
            return "<ul>\n" + "".join(out) + "</ul>\n"
        if key == "updates" and page.kind == "event":
            return "<ul class=code-names>\n" + "".join(f"<li>{self.entry(page, self.places[page.area, 'event', one.name], view.name('event', one.name))}</li>\n" for one in self.facts.events) + "</ul>\n"
        return ""

    def raw_side(self, page):
        group = page.name if page.kind == "raw-group" else raw.group_of(page.name) if page.kind == "raw" and page.name else None
        out = ['<a class="back" href="@/languages/" data-back>← Back to the docs</a>\n<h2>Telegram\'s own methods</h2>\n<ul>\n', f'<li>{self.entry(page, "raw/", "How to call them")}</li>\n', f'<li>{self.entry(page, self.places[RAW, "page", "raw-types"], "Types")}</li>\n</ul>\n<h2>Groups</h2>\n<ul>\n']
        for name, names in self.raw.groups.items():
            inside = "".join(f"<li>{self.entry(page, self.places[RAW, 'raw', one], one.split('.')[-1])}</li>\n" for one in names) if name == group else ""
            out.append(f"<li>{self.entry(page, self.places[RAW, 'raw-group', name], name)}{f'<ul class=code-names>{chr(10)}{inside}</ul>' if inside else ''}</li>\n")
        return "".join([*out, "</ul>\n"])

    def crumbs(self, page):
        if page.area == FRONT:
            return ""
        if page.area == RAW and page.kind == "raw" and not page.name:
            return ""
        out = [("", AREAS[page.area], self.places.get((page.area, "page", "home"), "raw/"))]
        if page.kind == "method":
            group = next(group for group, names in self.facts.groups if page.name in names)
            out += [("", "Methods", self.places[page.area, "page", "methods"]), ("", group.title, f"{self.places[page.area, 'page', 'methods']}#{group.key}")]
        elif page.kind == "type":
            one = self.facts.types[page.name][1]
            out += [("", "Types", self.places[page.area, "page", "types"]), ("", one["title"], f"{self.places[page.area, 'page', 'types']}#{one['file']}")]
        elif page.kind == "event":
            out.append(("", self.menu_title(page.area, "updates"), self.places[page.area, "page", "updates"]))
        elif page.kind == "raw" and page.name:
            out.append(("", raw.group_of(page.name), self.places[RAW, "raw-group", raw.group_of(page.name)]))
        elif page.kind == "raw-type":
            out.append(("", "Types", self.places[RAW, "page", "raw-types"]))
        elif page.kind == "page" and page.name != "home":
            title = next((title for title, keys in self.menu if page.name in keys or "language" in keys and page.name in dict(self.own)), None)
            if title and title != page.title:
                out.append(("", title, None))
        shown = [f'<a href="@/{to}">{escape(title)}</a>' if to else f"<span>{escape(title)}</span>" for _, title, to in out]
        if page.area == "languages":
            shown[0] = "".join(f'<a href="@/{self.start_of(key)}" data-for="{key}">{escape(title)}</a>' for key, title in TABS.items())
        return f'<nav class="crumbs" aria-label="Where you are">{"<i>/</i>".join(shown)}</nav>\n'

    def start_of(self, key):
        return self.places["languages", "page", LANGUAGE_STARTS.get(key, key)]

    def tabs(self, page):
        out = []
        for key, title in RAW_TABS.items():
            area = key if key in EDITIONS else "languages"
            if page.area == RAW:
                to = page.path
            elif page.kind == "page" and page.name in ("home", "index", "lost", *dict(self.own), *LANGUAGE_STARTS.values()):
                to = self.places[area, "page", "home" if area != "languages" else LANGUAGE_STARTS.get(key, key)]
            else:
                overview = {"method": "methods", "type": "types", "event": "updates"}.get(page.kind, "home")
                to = self.places.get((area, page.kind, page.name)) or self.places[area, "page", overview]
            ask = f"?lang={key}" if page.area == RAW or area == "languages" else ""
            out.append(f'<a href="@/{to}{ask}" data-lang="{key}">{escape(title)}</a>')
        return "".join(out)

    def near(self, page):
        order = self.order.get(page.area, [])
        at = order.index(page) if page in order else None
        if at is None:
            return ""
        own = {*dict(self.own)}
        step = lambda way: next((one for one in (order[at + way::way] if way > 0 or at else []) if one.name not in own), None)
        link = lambda one, name, word: f'<a class="{name}" href="@/{one.path}"><span>{word}</span><b>{escape(one.title)}</b></a>' if one else "<span></span>"
        return f'<nav class="near" aria-label="Next and previous page">{link(step(-1), "before", "Previous")}{link(step(1), "after", "Next")}</nav>\n'

    def render(self, page):
        body = page.make()
        heads = [(int(level), name, plain(title)) for level, name, title in HEAD.findall(body)]
        inside = "".join(f'<li class="l{level}"><a href="#{name}">{soft(title) if len(title) > LONG_NAME and " " not in title else escape(title)}</a></li>\n' for level, name, title in heads)
        toc = f'<nav aria-label="On this page"><h2>On this page</h2><ul>\n{inside}</ul></nav>' if len(heads) > 1 else ""
        code = page.kind != "page" and page.name != ""
        title = TITLE if page.area == FRONT else f"{page.title} · {AREAS[page.area] if page.area != 'languages' else 'Any language'} · {TITLE}"
        fixed = page.area if page.area in ("python", "javascript", FRONT) else page.name if page.area == "languages" and page.name in dict(self.own) else next((lang for lang, key in LANGUAGE_STARTS.items() if key == page.name and page.area == "languages"), None)
        start = fixed or ("python" if page.area == RAW else [*TABS][0])
        many = "" if fixed else f' data-langs="{" ".join(RAW_TABS if page.area == RAW else TABS)}"'
        filled = {
            "area": page.area, "lang": start, "langs": many, "title": escape(title), "about": escape(page.about, quote=True), "address": f"{SITE}/{page.path}", "tabs": self.tabs(page), "menu": self.side(page), "crumbs": self.crumbs(page),
            "head": f"<h1>{f'<code>{escape(page.title)}</code>' if code else escape(page.title)}</h1>\n", "body": body, "near": self.near(page), "toc": toc, "version": self.facts.version, "repository": REPOSITORY,
            "source": f"{REPOSITORY}/blob/main/{page.source}", "name": TITLE, "index": f"@/{'python' if page.area == FRONT else page.area}/search.json", "raw_index": "@/raw/search.json",
        }
        text = re.sub(r"%(\w+)%", lambda found: filled.get(found[1], found[0]), self.frame)
        return text, heads, body

    def start(self):
        given = {"python": "3.9 or newer", "javascript": "Node.js 20.19 or newer", **{key: one["card"] for key, one in self.own}, **LANGUAGE_CARDS}
        link = lambda key: self.places[key, "page", "home"] if key in EDITIONS else self.start_of(key)
        return '<ul class="cards">\n' + "".join(f'<li><a href="@/{link(key)}{"" if key in EDITIONS else f"?lang={key}"}"><b>{escape(title)}</b><span>{escape(given[key])}</span></a></li>\n' for key, title in RAW_TABS.items()) + "</ul>\n"

    def front(self):
        one = next(one for one in self.guides if one.key == "index")
        return self.render(Page(FRONT, "page", "index", "", one.title, one.about, one.file, lambda: marks.Marks(self.views[FRONT]).page(one.text)))[0]

    def lost(self):
        text = self.render(Page(FRONT, "page", "lost", "", "This page is not there", "The address leads nowhere.", "docs/index.md", lambda: LOST))[0]
        return re.sub(r'((?:href|src|data-index|data-raw-index)=")@/', lambda found: found[1] + SITE.split("github.io")[1] + "/", text)

    @property
    def frame(self):
        if not hasattr(self, "_frame"):
            self._frame = text_of(os.path.join(THEME, "page.html"))
        return self._frame

    def words(self, page, heads, body):
        crumb = {"method": "method", "type": "type", "event": "update" if page.area == "languages" else "handler", "raw": "method of Telegram", "raw-type": "type of Telegram", "raw-group": "group"}.get(page.kind, "guide")
        if page.area == RAW:
            return [[page.title, page.path, crumb, page.about if page.kind == "raw" else "", ""]]
        out = [[page.title, page.path, crumb, page.about, ""]]
        if page.kind == "page":
            pieces = re.split(r'(?=<h[23] id=")', re.sub(r"<pre.*?</pre>", " ", body, flags=re.S))
            out[0][4] = plain(pieces[0])[:SEARCH_WORDS]
            for piece in pieces[1:]:
                found = HEAD.match(piece)
                if found:
                    out.append([plain(found[3]), f"{page.path}#{found[2]}", page.title, plain(piece[found.end():])[:SEARCH_WORDS], ""])
        elif page.kind == "method":
            out[0][4] = " ".join([page.name, *(one.name for one in self.facts.methods[page.name].params)])
        return out


def relative(text, path):
    up = "../" * path.count("/")
    return re.sub(r'((?:href|src|data-index|data-raw-index)=")@/', lambda found: found[1] + (up or "./"), text)
