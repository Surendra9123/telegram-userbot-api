# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, subprocess, sys

program, cases = sys.argv[1], json.load(open(sys.argv[2]))
asked = [case[:2] + case[3:] for case in cases]
found = json.loads(subprocess.run([program, "text"], input=json.dumps(asked), capture_output=True, text=True, check=True).stdout)
for got in found:
    for span in got[1] if isinstance(got, list) else ():
        if span[0] == "date_time":
            unix, form = span[3].split(" ")
            span[3] = unix + " " + "".join(c for c in "rtTdDw" if c in form.replace("W", "w").replace("R", "r"))
wrong = [(case, got) for case, got in zip(cases, found) if got != case[2]]
for (mode, words, wanted, *_), got in wrong[:40]:
    print(f"{mode} {words!r}\n   wanted {wanted}\n   got    {got}")
print(f"{len(cases) - len(wrong)} of {len(cases)} text cases are right")
sys.exit(bool(wrong))
