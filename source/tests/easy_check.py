# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, io, os, time
from telegram_userbot_api import ApiError, Client, FloodWait, filters

app = Client("my_account", api_id=12345, api_hash="0123456789abcdef" * 2, parse_mode="HTML", sleep_threshold=3)


@app.on_message(filters.command("ping") & filters.incoming & filters.private)
def ping(message):
    sent = message.reply(f"<b>pong</b> {' '.join(message.command[1:])}")
    assert (sent.text, sent.chat.id, sent.reply_to_message.id, sent.entities[0].type) == ("pong a b", 1002, message.id, "bold"), sent
    assert message.from_user.first_name == "Ben" and message.chat.full_name == "Ben" and not message.is_mine
    sent.edit("<i>edited</i>")


@app.on_message(filters.command(["slow", "late"], prefixes="!") & ~filters.group)
async def slow(client, message):
    assert client is app
    sent = await message.answer("one")
    assert (await client.get_chat("@ben_b")).id == 1002
    await sent.delete()
    await message.reply("two")


@app.on_message(filters.regex(r"^number (\d+)$") & filters.user("@Ben_B") & filters.chat([1, 1002]) & ~filters.user("me"))
def number(message):
    message.answer(str(int(message.matches[1]) + 1))


@app.on_message(filters.command("break"))
def broken(message):
    raise ValueError("broken on purpose")


@app.on_message(filters.command("nothing") & filters.photo)
def never(message):
    message.reply("wrong")


@app.on_edited_message(lambda message: message.text == "changed")
def edited(message):
    message.reply("seen the change")


@app.on_deleted_messages()
def deleted(what):
    print("DELETED", what.message_ids, what.chat.title, flush=True)


@app.on_message(filters.command("end"))
def end(message):
    message.reply("bye")
    app.stop()


hello = app.send_message("me", "<b>Hello</b>")
assert (app.me.id, app.me.full_name, hello.text, hello.entities[0].length, hello.from_user.id) == (1001, "Anna", "Hello", 5, 1001), hello
assert hello.photo is None and "photo" not in hello and hello["text"] == hello.get("text") == "Hello" and hello.get("photo", 7) == 7
try:
    hello.txt
    raise SystemExit("no error for a wrong name")
except AttributeError as problem:
    assert "text" in str(problem)

with open(__file__, "rb") as file:
    own = file.read()
document = app.send_document("me", __file__, caption="<i>this file</i>")
assert (document.document.file_name, document.document.file_size, document.caption) == (os.path.basename(__file__), len(own), "this file"), document
first, second = document.download(), app.download(document)
assert (os.path.basename(first), os.path.basename(second)) == ("easy_check.py", "easy_check (1).py"), (first, second)
with open(first, "rb") as file:
    assert file.read() == own
named = io.BytesIO(b"some text")
named.name = "notes.txt"
assert app.send_document("me", named).document.file_name == "notes.txt"
with open(app.download(app.send_document("me", b"only bytes"), "new/place/x.bin"), "rb") as file:
    assert file.read() == b"only bytes"
both = app.send_media_group("me", [{"type": "document", "media": __file__, "caption": "<b>1</b>"}, {"type": "document", "media": b"2"}])
assert [m.document.file_size for m in both] == [len(own), 1], both

for work, wanted in [(lambda: app.send_message("@nobody_there", "x"), "chat not found"), (lambda: app.send_photo("me", "no_such_file.jpg"), "wrong file identifier"), (lambda: app.download(hello), "no file")]:
    try:
        work()
        raise SystemExit(f"no error: {wanted}")
    except ApiError as problem:
        assert wanted in str(problem), problem
print("WAIT 2", flush=True)
input()
began = time.time()
app.send_message("me", "after a flood wait")
assert time.time() - began > 1.5
print("WAIT 9", flush=True)
input()
try:
    app.send_message("me", "x")
    raise SystemExit("no FloodWait")
except FloodWait as problem:
    assert problem.retry_after == 9

assert app.invoke("users.getUsers", id=["me"])[0]["first_name"] == "Anna"


async def asynchronous():
    several = await asyncio.gather(*[app.send_message("me", str(n)) for n in range(30)])
    assert sorted(int(m.text) for m in several) == list(range(30))
    assert (await app.get_users("@ben_b"))[0].first_name == "Ben"
    return [one.chat.id async for one in app.chats()], [m.text async for m in app.history("@team_room", limit=130)]
chats, texts = asyncio.run(asynchronous())
assert chats == [one.chat.id for one in app.chats()] and chats, chats
assert texts == [m.text for m in app.history("@team_room", limit=130)] == [f"line {n}" for n in range(149, 19, -1)], texts
assert len(list(app.history("@team_room"))) == 150
assert [m.text for m in app.search("@team_room", "line 14", limit=5)] == [f"line {n}" for n in range(149, 144, -1)]
assert sorted(one.user.full_name for one in app.members("@team_room")) == ["Anna", "Ben"]

print("READY", flush=True)
app.run()
with Client("my_account", api_id=12345, api_hash="0123456789abcdef" * 2) as again:
    assert again.me.id == 1001


async def one_more():
    async with Client("my_account", api_id=12345, api_hash="0123456789abcdef" * 2, skip_updates=True) as again:
        assert (await again.get_me()).id == 1001
asyncio.run(one_more())
print("END", flush=True)
