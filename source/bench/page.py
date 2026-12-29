# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, os, shutil, sys

SITE = "https://github.com/Surendra9123/telegram-userbot-api/blob/main"
KINDS = ("server", "pipe", "kurigram", "telethon")
COLORS = {
    "light": {"back": "#ffffff", "ink": "#191919", "soft": "#666666", "line": "#e2e2e2", "own": "#257de0", "script": "#9cc4f2", "other": "#a3a3a3"},
    "dark": {"back": "#191919", "ink": "#efefef", "soft": "#9c9c9c", "line": "#3a3a3a", "own": "#338ced", "script": "#24517f", "other": "#777777"},
}
WIDTH, HEIGHT, ROW, MARGIN, GAP, NAMES, VALUES, THICK, STEP = 860, 126, 172, 20, 40, 92, 68, 18, 30


def head():
    return ["---", "title: Speed", "description: Processor time and memory compared with Python libraries, measured by GitHub", "nav_order: 12", "generated: true", "---", "", "# Speed", ""]


def ms(value):
    return f"{value:,.0f} ms" if value >= 10 else f"{value:.1f} ms"


def seconds(value):
    return f"{value:.2f} s" if value < 10 else f"{value:.1f} s"


def mb(value):
    return f"{value:,.0f} MB" if value >= 10 else f"{value:.1f} MB" if value >= 1 else f"{value:.2f} MB"


def panels(found):
    rows = lambda part, own="server": [("Userbot API", found[own][part], found[own][part + "_all"] - found[own][part]), ("Kurigram", found["kurigram"][part], 0), ("Telethon", found["telethon"][part], 0)]
    plain = lambda part: [(name, found[kind][part], 0) for name, kind in (("Userbot API", "server"), ("Kurigram", "kurigram"), ("Telethon", "telethon"))]
    return [
        ("Send 1,000 messages", "processor time", rows("send"), ms),
        ("Receive 1,000 messages", "processor time", rows("receive"), ms),
        *([
            ("Pick 10 commands out of 1,000 messages", "and answer them, processor time", rows("busy", "function"), ms),
            ("Answer 1,000 commands", "processor time", rows("answers", "function"), ms),
        ] if "function" in found else []),
        ("Memory with one account", "logged in and connected", rows("memory"), mb),
        ("Ready after the start", "until the first answer", plain("ready"), seconds),
    ]


def bar(x, y, width, color, rounded):
    width = max(width, 1.5)
    if not rounded or width < 5:
        return f'<rect x="{x:.1f}" y="{y}" width="{width:.1f}" height="{THICK}" fill="{color}"/>'
    side = width - 4
    return f'<path d="M{x:.1f} {y}h{side:.1f}a4 4 0 0 1 4 4v{THICK - 8}a4 4 0 0 1 -4 4h-{side:.1f}z" fill="{color}"/>'


def chart(found, mode):
    c = COLORS[mode]
    column = (WIDTH - 2 * MARGIN - GAP) / 2
    room = column - NAMES - VALUES
    height = HEIGHT + (len(panels(found)) + 1) // 2 * ROW
    text = lambda x, y, words, size=13, color="ink", weight=400, end="start": f'<text x="{x:.1f}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{c[color]}" text-anchor="{end}">{words}</text>'
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" height="{height}" role="img" font-family="-apple-system, Segoe UI, Roboto, Helvetica, Arial, sans-serif">']
    out += ["<title>" + "; ".join(f"{title}, {about}: " + ", ".join(f"{name} {show(a + b)}" for name, a, b in rows) for title, about, rows, show in panels(found)) + "</title>"]
    out += [f'<rect width="{WIDTH}" height="{height}" rx="8" fill="{c["back"]}"/>', text(MARGIN, 38, "Userbot API compared with Python libraries", 19, weight=600), text(MARGIN, 60, "The same work against the same test server. Shorter is better.", 13, "soft")]
    for number, (title, about, rows, show) in enumerate(panels(found)):
        left, top = MARGIN + number % 2 * (column + GAP), 92 + number // 2 * ROW
        out += [text(left, top + 12, title, 14, weight=600), text(left, top + 30, about, 12, "soft")]
        base, most = left + NAMES, max(a + b for _, a, b in rows)
        for line, (name, own, script) in enumerate(rows):
            y = top + 44 + line * STEP
            first = name == "Userbot API"
            wide, more = own / most * room, script / most * room
            out += [text(base - 8, y + 13, name, 13, "ink", 600 if first else 400, "end"), bar(base, y, wide, c["own" if first else "other"], not script)]
            if script:
                out.append(bar(base + wide + 2, y, more - 2, c["script"], True))
            out.append(text(base + wide + more + 8, y + 13, show(own + script), 13, "ink", 600 if first else 400))
        out.append(f'<path d="M{base:.1f} {top + 40}v{3 * STEP - 4}" stroke="{c["line"]}"/>')
    x = MARGIN
    for color, words, wide in (("own", "Userbot API", 104), ("script", "the Python script that gives it the work", 262), ("other", "Python library with the script in it", 0)):
        out += [f'<rect x="{x}" y="{height - 34}" width="12" height="12" rx="2" fill="{c[color]}"/>', text(x + 18, height - 24, words, 12, "soft")]
        x += wide + 20
    return "\n".join(out + ["</svg>"]) + "\n"


def answers(about):
    found = about["results"]
    if "action" not in found:
        return []
    names = {"action": "Python package, [action](handlers.md#actions)", "function": "Python package, function", "kurigram": f"Kurigram {about['versions']['Kurigram']}", "telethon": f"Telethon {about['versions']['Telethon']}"}
    rows = [
        (f"1,000 messages, {1000 // about['one_in']} of them commands", "busy_all", ms), ("1,000 messages, all of them commands", "answers_all", ms),
        ("One command until its answer is there", "wait", lambda value: f"{value:.2f} ms"),
    ]
    out = ["## Handlers", "", "The program of a user who answers `/price` with a [handler](handlers.md). The first two lines are processor time of everything together, Python included. An action runs completely inside the program, and what fits no filter never reaches Python.", ""]
    out += ["| | " + " | ".join(names.values()) + " |", "|---" + "|---:" * len(names) + "|"]
    return out + ["| " + " | ".join([title, *[show(found[k][part]) for k in names]]) + " |" for title, part, show in rows] + [""]


def page(about):
    found = about["results"]
    names = {"server": "Userbot API", "pipe": "Userbot API, [without a server](pipe.md)", "kurigram": f"Kurigram {about['versions']['Kurigram']}", "telethon": f"Telethon {about['versions']['Telethon']}"}
    out = head() + ["This page is made by GitHub: whenever the program changes, its computers do the same work with the Userbot API and with two well-known Python libraries, and write the results here.", ""]
    picture = lambda mode: "{{ '/speed-" + mode + ".svg' | relative_url }}"
    out += [f'<picture><source media="(prefers-color-scheme: dark)" srcset="{picture("dark")}"><img src="{picture("light")}" alt="Processor time, memory and start compared, the numbers are in the tables below"></picture>', ""]

    def table(title, rows, note=""):
        lines = [f"## {title}", ""] + ([note, ""] if note else [])
        lines += ["| | " + " | ".join(names[k] for k in KINDS) + " |", "|---" + "|---:" * len(KINDS) + "|"]
        return lines + ["| " + " | ".join([name, *[show(found[k][part]) for k in KINDS]]) + " |" for name, part, show in rows] + [""]
    core = lambda value: f"{1e6 / value:,.0f}"
    out += table("Messages", [
        ("Send 1,000 messages", "send", ms), ("… with the script", "send_all", ms), ("Receive 1,000 messages", "receive", ms), ("… with the script", "receive_all", ms),
        ("One core can send in a second, with the script", "send_all", core), ("One core can receive in a second, with the script", "receive_all", core),
    ], "Processor time, not waiting time. A Python library and the program that uses it are one process. The Userbot API works for a second program, which may be written in any language. Here that is a small Python script, and its share is in the second line.")
    out += answers(about)
    out += table(f"A file of {about['megabytes']} MB", [
        ("Send, processor time", "upload", seconds), ("… most memory meanwhile", "upload_memory", mb), ("Download, processor time", "download", seconds), ("… most memory meanwhile", "download_memory", mb),
    ])
    out += table("Memory, start and size", [
        ("Memory with one account", "memory", mb), ("… with the script", "memory_all", mb), ("Every further account", "account", mb), ("Start until the first answer", "ready", seconds), ("Size on the disk", "disk", mb),
    ], "Python itself is not part of the size of the libraries.")
    out += [
        "## How it is measured", "",
        f"* Measured on {about['date']} on a computer of GitHub ({about['machine']}) with Python {about['python']}",
        "* Everybody talks to the same small Telegram server on the same computer, which gives everybody the same answers. No real account is used",
        f"* {about['messages']:,} messages per round, {about['width']} at a time, the middle of {about['rounds']} rounds. Before that everybody may warm up",
        f"* The time until an answer is the middle of {about.get('single', 300)} commands, one after another. It contains the work of the test server too, but not the way to Telegram, which takes much longer",
        "* The libraries run as fast as they can: with uvloop and with their encryption modules in C or Rust (kuricrypt, cryptg)",
        "* The Userbot API also writes the updates to the disk, so that a crash loses none. The libraries keep them in memory", "",
        "Telegram lets a user account send only a few messages per second, so a real account never comes near these numbers. They show how much of the computer is left for other things, and how small a server can be.", "",
        f"The programs behind it are in [source/bench]({SITE}/source/bench). On a Linux computer they run with", "", "```bash", "sudo bash source/setup speed result.json", "```", "",
        "The numbers of this page as a file: [speed.json](speed.json)", "",
    ]
    return out


if __name__ == "__main__":
    result, folder = sys.argv[1:]
    if os.path.exists(result):
        about = json.load(open(result))
        for mode in COLORS:
            with open(os.path.join(folder, f"speed-{mode}.svg"), "w") as file:
                file.write(chart(about["results"], mode))
        shutil.copy(result, os.path.join(folder, "speed.json"))
        lines = page(about)
    else:
        lines = head() + ["There is no measurement yet.", ""]
    with open(os.path.join(folder, "speed.md"), "w") as file:
        file.write("\n".join(lines))
