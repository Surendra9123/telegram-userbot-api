# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, re

from markdown_it import MarkdownIt
from pygments.lexers import get_lexer_by_name
from pygments.token import Token

from constants import CODE_NAMES, EDITIONS, LEXERS, OF_EDITION
from parts import anchor, escape, plain

SHORT = [
    (Token.Comment, "c"), (Token.Literal.String, "s"), (Token.Literal.Number, "n"), (Token.Keyword, "k"), (Token.Operator.Word, "k"), (Token.Name.Decorator, "f"), (Token.Name.Function, "f"),
    (Token.Name.Class, "f"), (Token.Name.Tag, "k"), (Token.Name.Builtin, "b"), (Token.Name.Attribute, "b"), (Token.Name.Variable, "b"),
]
LEXED = {}
CODE = re.compile(r"(?<!`)(`+)(?!`).*?(?<!`)\1(?!`)")
MARK = re.compile(r"\{([\w:.# ]+)\}")


def lexer(language):
    if language not in LEXED:
        LEXED[language] = get_lexer_by_name(LEXERS.get(language, language), stripnl=False, **({"startinline": True} if language == "php" else {}))
    return LEXED[language]


def short_kind(kind):
    return next((short for one, short in SHORT if kind in one), "")


class Marks:
    def __init__(self, view, shared=False):
        self.view, self.shared, self.heads, self.used = view, shared, [], {}
        self.tool = MarkdownIt("commonmark", {"html": True}).enable("table")
        rules = self.tool.renderer.rules
        rules["code_inline"] = lambda tokens, at, *_: self.word(tokens[at])
        rules["fence"] = lambda tokens, at, *_: self.fence(tokens[at].info.strip(), tokens[at].content)
        rules["link_open"] = self.link
        rules["heading_open"] = self.head
        rules["heading_close"] = lambda tokens, at, *_: f"</{tokens[at].tag}>\n"
        rules["table_open"] = lambda *_: '<div class="table"><table>\n'
        rules["table_close"] = lambda *_: "</table></div>\n"

    def page(self, text):
        return self.tool.render(self.prepared(text))

    def line(self, text):
        return self.tool.renderInline(self.changed(text))

    def head(self, tokens, at, *_):
        title = plain(self.tool.renderer.render(tokens[at + 1].children, self.tool.options, {}))
        name = anchor(title)
        self.used[name] = self.used.get(name, -1) + 1
        name += f"-{self.used[name]}" if self.used[name] else ""
        level = int(tokens[at].tag[1])
        self.heads.append((level, title, name))
        return f'<{tokens[at].tag} id="{name}"><a class="anchor" href="#{name}" aria-label="Link to this part">#</a>'

    def link(self, tokens, at, *_):
        to = self.view.goal(tokens[at].attrs["href"])
        more = ' rel="noopener"' if to.startswith("http") else ""
        return f'<a href="{escape(to)}"{more}>'

    def word(self, token):
        return self.view.word(token.content, exact=len(token.markup) > 1)

    def changed(self, text):
        text = re.sub(r"\{\{(.*?)\}\}", lambda m: self.view.choice(m[1].split("||")), text)
        out, last = [], 0
        for code in CODE.finditer(text):
            out += [MARK.sub(self.mark, text[last:code.start()]), code[0]]
            last = code.end()
        return "".join([*out, MARK.sub(self.mark, text[last:])])

    def mark(self, found):
        out = self.view.mark(found[1])
        if out is None:
            raise SystemExit(f"docs: nobody knows {found[0]}")
        return out

    def prepared(self, text):
        out, skip, fence, boxes = [], 0, None, []
        for line in text.splitlines():
            box = None if fence else re.fullmatch(r":::(?: (\w+)(?: (.+))?)?", line)
            if box and not box[1]:
                closing = boxes.pop()
                if closing == "skip":
                    skip -= 1
                elif closing == "box" and not skip:
                    out += ["", "</div>", ""]
                continue
            if box:
                if box[1] in EDITIONS:
                    boxes.append("part" if box[1] == self.view.edition else "skip")
                    skip += box[1] != self.view.edition
                else:
                    boxes.append("box")
                    if not skip:
                        out += ["", f'<div class="box {box[1]}">', f'<p class="box-title">{escape(box[2] or {"note": "Note", "warning": "Careful", "tip": "Tip"}[box[1]])}</p>', ""]
                continue
            sign = re.match(r"(`{3,})(.*)", line)
            if sign and not fence:
                fence = sign[1]
                hidden = self.shared and OF_EDITION.get(sign[2].strip(), self.view.edition) != self.view.edition
                skip += hidden
                if not skip:
                    out.append(line)
                continue
            if sign and fence and line.strip() == fence:
                if not skip:
                    out.append(line)
                skip -= hidden
                fence, hidden = None, False
                continue
            if not skip:
                out.append(line if fence else self.changed(line))
        if boxes or fence:
            raise SystemExit(f"docs: a block is not closed: {boxes or fence}")
        return "\n".join(out) + "\n"

    def fence(self, info, text):
        kind, _, rest = info.partition(" ")
        if kind == "call":
            return self.view.calls(text)
        if kind == "include":
            return self.view.included(rest)
        if kind == "made":
            return self.view.made[rest]()
        return self.view.code(LEXERS.get(kind, kind) if kind in OF_EDITION else kind or "text", text, rest)


def colored(language, text, link=None):
    out, before = [], ""
    for kind, value in lexer(language).get_tokens(text.rstrip("\n")):
        short = short_kind(kind)
        shown = link(value, before, short) if link and value.strip() else None
        shown = shown or escape(value, quote=False)
        out.append(f'<span class="{short}">{shown}</span>' if short and value.strip() else shown)
        before = (before + value)[-40:]
    return "".join(out).rstrip("\n")


def block(language, inside, title=""):
    name = title or CODE_NAMES.get(language, language)
    return f'<div class="code"><div class="bar"><span>{escape(name)}</span><button class="copy" type="button">Copy</button></div><pre><code>{inside}</code></pre></div>\n'


def tabs(panes, names):
    bar = "".join(f'<span data-for="{key}">{names[key]}</span>' for key in panes)
    inside = "".join(f'<pre data-for="{key}"><code>{code}</code></pre>' for key, code in panes.items())
    return f'<div class="code"><div class="bar"><div>{bar}</div><button class="copy" type="button">Copy</button></div>{inside}</div>\n'


def json_or_none(text):
    try:
        return json.loads(text)
    except ValueError:
        return None


def without_licence(text):
    lines = text.splitlines()
    place = next((number for number, line in enumerate(lines) if "SPDX-License-Identifier" in line), None)
    if place is None:
        return text
    before = [line for line in lines[:place - 3] if line.strip()]
    return "\n".join([*before, *lines[place + 1:]]).strip("\n")
