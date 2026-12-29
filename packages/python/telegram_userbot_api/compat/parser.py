# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import re
from html import escape, unescape
from html.parser import HTMLParser
from typing import Any, Callable, Dict, Iterable, List, Optional, Set, Tuple
from urllib.parse import parse_qs, urlparse

Entity = Dict[str, Any]
Piece = Tuple[int, str]

TAGS = {"**": "b", "__": "i", "--": "u", "~~": "s", "`": "code", "```": "pre", "||": "spoiler"}
MARK = re.compile(r"(```|`|~~|--|__|\*\*|\|\|)|(!?)\[(.+?)]\((.+?)\)")
OPEN_QUOTE, END_QUOTE = "**>", "||"
FIRST_TAG = re.compile(r"^\s*(<[\w<>=\s\"]*>)\s*")
LAST_TAG = re.compile(r"\s*(</[\w</>]*>)\s*$")
PERSON = re.compile(r"tg://user\?id=(\d+)")
DATE_FORMAT = re.compile(r"r|w?[dD]?[tT]?")
PLAIN = {
    "b": "bold", "strong": "bold", "i": "italic", "em": "italic", "u": "underline", "ins": "underline", "s": "strikethrough", "del": "strikethrough", "strike": "strikethrough",
    "code": "code", "spoiler": "spoiler", "tg-spoiler": "spoiler",
}
MARKDOWN = {"BOLD": "**", "ITALIC": "__", "UNDERLINE": "--", "STRIKETHROUGH": "~~", "CODE": "`", "SPOILER": "||"}
HTML = {"BOLD": "b", "ITALIC": "i", "UNDERLINE": "u", "STRIKETHROUGH": "s", "CODE": "code", "SPOILER": "spoiler"}


def swap(text: str, old: str, new: str, at: int) -> str:
    return text[:at] + text[at:].replace(old, new, 1)


def uncovered(line: str, mark: str) -> str:
    return line[len(mark) + line.startswith(mark + " "):]


def with_quotes(text: str, strict: bool) -> str:
    lines: List[Optional[str]] = list(text.splitlines())
    waiting: List[Tuple[int, str]] = []
    done: Set[int] = set()
    safe: Callable[[str], str] = escape if strict else str

    def add(at: int, line: str) -> None:
        waiting.append((at, safe(line)))
        done.add(at)

    def close(kind: str = "") -> None:
        if waiting:
            whole = "\n".join(line for _, line in waiting)
            first = waiting[0][0]
            for at, _ in waiting:
                lines[at] = None
            lines[first] = f"<blockquote{kind}>{whole}</blockquote>"
            waiting.clear()

    inside = False
    for at, line in enumerate(lines):
        if line is None:
            continue
        if inside and line.endswith(END_QUOTE):
            add(at, (uncovered(line, ">") if line.startswith(">") else line)[:-len(END_QUOTE)])
            close(" expandable")
            inside = False
        elif inside:
            add(at, uncovered(line, ">"))
        elif line.startswith(OPEN_QUOTE):
            add(at, uncovered(line, OPEN_QUOTE))
            inside = True
    for at, line in enumerate(lines):
        if line is not None and line.startswith(">"):
            add(at, uncovered(line, ">"))
        elif line is not None:
            close()
    close()
    return "\n".join(line if at in done else safe(line) for at, line in enumerate(lines) if line is not None)


def special(shown: str, link: str) -> Optional[str]:
    about = urlparse(link)
    given = lambda name: parse_qs(about.query).get(name, [""])[0]
    if about.netloc == "emoji":
        return f'<tg-emoji emoji-id="{given("id")}">{shown}</tg-emoji>'
    if about.netloc == "time":
        form = given("format")
        return f'<tg-time unix="{given("unix")}"{f" format={chr(34)}{form}{chr(34)}" if form else ""}>{shown}</tg-time>'
    return None


def markup(text: str, strict: bool = False) -> str:
    text = with_quotes(text, strict)
    is_open: Set[str] = set()
    is_code = False
    for found in MARK.finditer(text):
        mark, is_special, shown, link = found.groups()
        at = found.start()
        if mark in ("`", "```"):
            is_code = not is_code
        elif is_code:
            continue
        if mark is None:
            new = special(shown, link) if is_special else f'<a href="{link}">{shown}</a>'
            text = text if new is None else swap(text, found[0], new, at)
        elif mark in is_open:
            is_open.remove(mark)
            text = swap(text, mark, f"</{TAGS[mark]}>", at)
        else:
            is_open.add(mark)
            if mark == "```":
                mark = text[text.find(mark):].split("\n", 1)[0]
                text = swap(text, mark, f'<pre language="{mark[3:]}">', at)
            else:
                text = swap(text, mark, f"<{TAGS[mark]}>", at)
    return text


def size(text: str) -> int:
    return len(text) + sum(c > "\uffff" for c in text)


class Reader(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.parts: List[str] = []
        self.length = 0
        self.is_open: Dict[str, List[Entity]] = {}
        self.entities: List[Entity] = []

    def about(self, tag: str, given: Dict[str, Any]) -> Optional[Entity]:
        if tag in PLAIN:
            return {"type": PLAIN[tag]}
        if tag == "blockquote":
            return {"type": "expandable_blockquote" if "expandable" in given else "blockquote"}
        if tag == "pre":
            return {"type": "pre", "language": given.get("language", "")}
        if tag == "a":
            url = given.get("href", "")
            person = PERSON.match(url)
            if person:
                return {"type": "text_mention", "user": {"id": int(person[1])}}
            return {"type": "email"} if url.startswith("mailto:") else {"type": "text_link", "url": url, "is_exact": True}
        if tag in ("emoji", "tg-emoji"):
            return {"type": "custom_emoji", "custom_emoji_id": str(int(given.get("emoji-id" if tag == "tg-emoji" else "id")))}
        if tag == "tg-time":
            form = given.get("format", "")
            if form and not DATE_FORMAT.fullmatch(form):
                raise ValueError(f"Invalid date-time format string: '{form}'")
            return {"type": "date_time", "unix_time": int(given.get("unix")), "date_time_format": form or ""}
        return None

    def handle_starttag(self, tag: str, attrs: Any) -> None:
        about = self.about(tag, dict(attrs))
        if about:
            self.is_open.setdefault(tag, []).append({**about, "offset": self.length})

    def handle_data(self, data: str) -> None:
        data = unescape(data)
        self.parts.append(data)
        self.length += size(data)

    def handle_endtag(self, tag: str) -> None:
        if self.is_open.get(tag):
            entity = self.is_open[tag].pop()
            entity["length"] = self.length - entity["offset"]
            if entity["length"]:
                self.entities.append(entity)


def from_html(text: str) -> Tuple[str, List[Entity]]:
    reader = Reader()
    reader.feed(LAST_TAG.sub(r"\1", FIRST_TAG.sub(r"\1", text)))
    reader.close()
    return "".join(reader.parts), sorted(reader.entities, key=lambda e: e["offset"])


def parse(text: Any, mode: str = "default") -> Tuple[str, List[Entity]]:
    text = str(text or "").strip()
    if mode == "disabled":
        return text, []
    return from_html(text if mode == "html" else markup(text, mode == "markdown"))


def cuts(text: str, pieces: Iterable[Piece], shown: Callable[[str], str] = str) -> str:
    units = text.encode("utf-16-le", "surrogatepass")
    out, last = [], 0
    for at, tag in pieces:
        part = units[last * 2:at * 2].decode("utf-16-le", "surrogatepass")
        out += [shown(part) if out else part, tag]
        last = at
    return "".join([*out, units[last * 2:].decode("utf-16-le", "surrogatepass")])


def link_of(entity: Any, kind: str) -> Optional[str]:
    if kind == "TEXT_LINK":
        return entity.url
    if kind == "TEXT_MENTION":
        return f"tg://user?id={entity.user.id}"
    if kind == "CUSTOM_EMOJI":
        return f"tg://emoji?id={entity.custom_emoji_id}"
    if kind == "DATE_TIME":
        return f"tg://time?unix={entity.unix_time}" + (f"&format={entity.date_time_format}" if entity.date_time_format else "")
    return None


def to_markdown(text: str, entities: Optional[List[Any]]) -> str:
    pieces: List[Piece] = []
    for entity in entities or ():
        kind, start = entity.type.name, entity.offset
        end = start + entity.length
        link = link_of(entity, kind)
        if kind in MARKDOWN:
            pieces += [(start, MARKDOWN[kind]), (end, MARKDOWN[kind])]
        elif kind == "PRE":
            pieces += [(start, f"```{entity.language or ''}\n"), (end, "\n```")]
        elif link is not None:
            pieces += [(start, "[" if kind.startswith("TEXT") else "!["), (end, f"]({link})")]
        elif kind == "BLOCKQUOTE":
            inside = text.encode("utf-16-le", "surrogatepass")[start * 2:end * 2].decode("utf-16-le", "surrogatepass")
            at = 0
            for line in inside.split("\n"):
                if line or at != end:
                    pieces.append((start + at, "> "))
                    at += size(line) + 1
    return cuts(text, sorted(pieces, key=lambda p: p[0]))


def html_tags(entity: Any) -> Optional[Tuple[str, str]]:
    kind = entity.type.name
    if kind in HTML:
        return f"<{HTML[kind]}>", f"</{HTML[kind]}>"
    if kind == "PRE":
        return f'<pre language="{entity.language}">' if entity.language else "<pre>", "</pre>"
    if kind == "BLOCKQUOTE":
        return f"<blockquote{' expandable' if entity.expandable else ''}>", "</blockquote>"
    if kind in ("TEXT_LINK", "TEXT_MENTION"):
        return f'<a href="{link_of(entity, kind)}">', "</a>"
    if kind == "CUSTOM_EMOJI":
        return f'<tg-emoji emoji-id="{entity.custom_emoji_id}">', "</tg-emoji>"
    if kind == "DATE_TIME":
        form = f' format="{entity.date_time_format}"' if entity.date_time_format else ""
        return f'<tg-time unix="{entity.unix_time}"{form}>', "</tg-time>"
    return None


def to_html(text: str, entities: Optional[List[Any]]) -> str:
    pieces: List[Piece] = []
    waiting: List[Piece] = []

    def close(until: int) -> None:
        while waiting and waiting[-1][0] <= until:
            pieces.append(waiting.pop())

    for entity in sorted(entities or (), key=lambda e: (e.offset, -e.length)):
        tags, start = html_tags(entity), entity.offset
        if tags and entity.length > 0:
            close(start)
            end = start + entity.length
            pieces.append((start, tags[0]))
            waiting.append((min(end, waiting[-1][0]) if waiting else end, tags[1]))
    close(size(text) + 1)
    return cuts(text, pieces, escape) if pieces else text
