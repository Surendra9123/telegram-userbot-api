# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import html, re

from constants import WAYS

escape = html.escape


def anchor(title):
    return re.sub(r"[^\w\- ]", "", title.lower()).strip().replace(" ", "-")


def soft(name):
    return re.sub(r"(_|(?<=[a-z])(?=[A-Z]))", r"\1<wbr>", escape(name))


def plain(text):
    text = re.sub(r"<(script|style|button)\b.*?</\1>", " ", text, flags=re.S)
    text = re.sub(r"</?(?:code|a|b|i|em|strong|span|wbr)\b[^>]*>", "", text)
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", text))).strip()


def sentence(text):
    text = text[:1].upper() + text[1:]
    return text if re.search(r"[.:!?)…]$", text) else text + "."


def first(text):
    return sentence(re.split(r"\. |: ", re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text))[0])


def heading(title, name=None, level=2):
    name = name or anchor(title)
    return f'<h{level} id="{name}"><a class="anchor" href="#{name}" aria-label="Link to this part">#</a>{escape(title)}</h{level}>\n'


def lead(inside):
    return f'<p class="lead">{inside}</p>\n'


def box(kind, title, inside):
    return f'<div class="box {kind}"><p class="box-title">{escape(title)}</p><p>{inside}</p></div>\n'


def usable(mark):
    sign = lambda yes: '<b class="yes">✓</b>' if yes else '<b class="no">✗</b>'
    return f'<p class="usable">Usable by <span>{sign(mark != "bots")} Users</span> <span>{sign(mark != "users")} Bots</span></p>\n'


def badge(mark):
    return f' <span class="badge {mark}">{mark} only</span>' if mark else ""


def item(name, head, inside, extra=""):
    return f'<li id="{name}"><div><a class="name" href="#{name}">{head}</a>{extra}</div><p>{inside}</p></li>\n'


def items(all):
    return '<ul class="params">\n' + "".join(all) + "</ul>\n"


def need():
    return ' <span class="need">required</span>'


def free():
    return ' <span class="maybe">optional</span>'


def usual(value, about="default"):
    return f' <span class="usual">{about} <code>{escape(value)}</code></span>'


def kinds(inside):
    return f' <span class="kind">{inside}</span>'


def rows(all):
    inside = "".join(f'<tr{f" id={chr(34)}{name}{chr(34)}" if name else ""}><td>{link}</td><td>{about}</td></tr>\n' for name, link, about in all)
    return f'<div class="table list"><table>\n{inside}</table></div>\n'


def folded(title, inside, opened=False):
    return f'<details{" open" if opened else ""}><summary>{escape(title)}</summary>\n{inside}</details>\n'


def ways(all):
    out = []
    for title, links in all:
        if links:
            some = links[:WAYS] if len(links) > WAYS + 2 else links
            more = f'<details class="more"><summary>and {len(links) - WAYS} more</summary>{", ".join(links[WAYS:])}</details>' if some is not links else ""
            out.append(f"<div><b>{title}</b> {', '.join(some)}{more}</div>\n")
    return f'<div class="ways">{"".join(out)}</div>\n' if out else ""
