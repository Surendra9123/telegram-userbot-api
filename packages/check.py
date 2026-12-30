# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os, platform, shutil, socket, subprocess, sys, tempfile, time, urllib.error, urllib.request

from telegram_userbot_api import ApiError, Client, filters
from telegram_userbot_api.engine import Engine, program_path

folder = tempfile.mkdtemp()
keys = {"API_ID": "1", "API_HASH": "0" * 32}
quiet = lambda *_: None
engine = Engine(folder, keys, 0, quiet, quiet, quiet)
assert engine.ask("admin/getAccounts", {}).result(20)["accounts"] == []

second = Engine(folder, keys, 0, quiet, quiet, quiet)
try:
    second.ask("admin/getAccounts", {}).result(20)
    sys.exit("the same folder was opened twice")
except ApiError as problem:
    print("Second program:", problem)
second.stop()

try:
    engine.ask("login", {"qr": True}).result(60)
    sys.exit("Telegram accepts wrong keys")
except ApiError as problem:
    print("Telegram:", problem)
    assert "API_ID" in str(problem)

began = time.time()
engine.stop()
assert engine.process.returncode == 0 and time.time() - began < 10, (engine.process.returncode, time.time() - began)

code = """
import sys, time
from telegram_userbot_api.engine import Engine
engine = Engine(sys.argv[1], {"API_ID": "1", "API_HASH": "0" * 32}, 0, print, print, print)
engine.ask("admin/getAccounts", {}).result(20)
engine.ask("login", {"qr": True})
print("asked", flush=True)
time.sleep(60)
"""
child = subprocess.Popen([sys.executable, "-c", code, folder], stdout=subprocess.PIPE)
assert child.stdout.readline().strip() == b"asked"
child.kill()
child.wait()
began = time.time()
while True:
    engine = Engine(folder, keys, 0, quiet, quiet, quiet)
    try:
        engine.ask("admin/getAccounts", {}).result(20)
        break
    except ApiError as problem:
        assert time.time() - began < 20, f"the program goes on after its reader was killed: {problem}"
        time.sleep(0.2)
    finally:
        engine.stop()
print(f"The program ended {time.time() - began:.1f} s after its reader was killed")
shutil.rmtree(folder)
settings = subprocess.run([sys.executable, "-m", "telegram_userbot_api", "settings"], capture_output=True, text=True, encoding="utf-8", check=True).stdout
assert "API_ID=" in settings and shutil.which("telegram-userbot-api")

with socket.socket() as place:
    place.bind(("127.0.0.1", 0))
    port = place.getsockname()[1]
os.makedirs(folder)
with open(os.path.join(folder, ".env"), "w") as file:
    file.write(f"API_ID=1\nAPI_HASH={'0' * 32}\nPORT={port}\n")
server = subprocess.Popen([program_path()], cwd=folder)
for _ in range(100):
    try:
        urllib.request.urlopen(f"http://127.0.0.1:{port}/user1/getMe", timeout=5)
    except urllib.error.HTTPError as answer:
        print("Server:", answer.code, answer.read().decode())
        break
    except OSError:
        time.sleep(0.1)
else:
    sys.exit("the server does not answer")
server.terminate()
server.wait(10)
shutil.rmtree(folder)

app = Client("nobody", workdir=folder)
app.on_message(filters.me & filters.command("ping"))(lambda message: message.reply("pong"))
app.on_album(filters.chat("me") & ~filters.regex("^no")).forward(["me", 5]).react("\N{THUMBS UP SIGN}")
asked = [handler.wish(app, 1, 0) for handler, _ in app._placed.values()]
assert [len(one["actions"]) for one in asked] == [0, 3] and asked[1]["filter"] == ["and", ["who", "chat", ["me"]], ["not", ["regex", "^no", ""]]], asked
assert not os.path.exists(folder)
print("Good:", platform.system(), platform.machine(), "Python", platform.python_version())
