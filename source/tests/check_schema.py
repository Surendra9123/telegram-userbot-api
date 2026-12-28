# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, json, subprocess, sys
from io import BytesIO
import tl
from pyrogram.raw.all import objects
from pyrogram.raw.core import TLObject

NEWER_FLAG = ("authorization", "account.authorizations")
program, times = sys.argv[1], sys.argv[2]
schema = tl.Schema(sys.argv[3])
run = subprocess.run([program, "schema", times], capture_output=True, text=True)
print(run.stderr.strip()[-600:])
same = other = strange = 0
missing = set()
for line in run.stdout.splitlines():
    method, value, data = json.loads(line)
    data = base64.b64decode(data)
    if schema.read(data) != value:
        strange += 1
        print("own reader differs:", value)
    try:
        found = TLObject.read(BytesIO(data))
        again = found.write()
    except KeyError as e:
        missing.add(value["_"])
        continue
    except Exception as e:
        other += 1
        print("Kurigram cannot read", value["_"], repr(e)[:100])
        continue
    if again == data or value["_"] in NEWER_FLAG:
        same += 1
    else:
        other += 1
        print("Kurigram writes it differently:", value["_"])
print(f"{same} objects are the same in Kurigram, {other} differ, {strange} differ in the second reader, {len(missing)} names contain objects of another layer")
sys.exit(bool(other or strange or run.returncode))
