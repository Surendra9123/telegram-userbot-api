# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, os, sys, threading, time
from telegram_userbot_api import ApiError, Client, StopPropagation, filters
from telegram_userbot_api.handlers import MessageHandler

here = os.path.dirname(os.path.abspath(__file__))
os.makedirs("add_ons/deep", exist_ok=True)
with open("add_ons/first.py", "w") as file:
    file.write("""
from telegram_userbot_api import Client, filters

@Client.on_message(filters.command("plugin"))
@Client.on_edited_message()
def plugged(client, message):
    message.answer(f"plugin of {client.me.first_name}: {message.text}")

quick = Client.on_message(filters.command("quick")).reply("<i>{from.first_name}</i> & co", parse_mode="HTML")
""")
with open("add_ons/deep/second.py", "w") as file:
    file.write("""
from telegram_userbot_api import Client, filters

@Client.on_message(filters.command("deep"), group=2)
async def deep(message):
    await message.answer("deep plugin")
""")
with open("add_ons/off.py", "w") as file:
    file.write("raise SystemExit('this one is excluded')")

app = Client("data", 12345, "0123456789abcdef" * 2, parse_mode="HTML", workers=2, plugins={"root": "add_ons", "exclude": ["off"]})


def note(*words):
    sys.stdout.write(" ".join(["NOTE", *map(str, words)]) + "\n")
    sys.stdout.flush()


@app.on_start()
async def started(client):
    note("start", (await client.get_me()).first_name)


@app.on_stop()
def stopping(client):
    client.send_message("me", "stopping")
    note("stop")


@app.on_connect()
def up():
    note("up")


@app.on_disconnect()
async def down(client):
    note("down", client is app)


@app.on_error(KeyError)
def lost_key(client, problem, update):
    note("KeyError", problem, update.text)


@app.on_error(ZeroDivisionError, filters.command("zero"))
async def zero(problem):
    note("zero", type(problem).__name__)


@app.on_error(ApiError)
def refused(problem):
    note("ApiError", problem)


@app.on_message(filters.user("cleo_c"), group=-1)
def not_cleo(message):
    if message.text == "/groups":
        message.stop_propagation()


@app.on_message(filters.command("groups"))
def first(message):
    note("first", message.command)
    message.continue_propagation()


@app.on_message(filters.command("groups"))
async def second(client, message):
    note("second", message.command)


@app.on_message(filters.command("groups"))
def third():
    note("wrong")


@app.on_message(filters.regex("^/(gr)oups"), group=1)
def later(message):
    note("later", message.matches[1])
    raise StopPropagation


@app.on_message(filters.command("groups"), group=2)
def never():
    note("wrong")


@app.on_message(filters.command("key"))
def key(message):
    {}["missing"]


@app.on_message(filters.command("zero"))
async def divide(message):
    1 / 0


async def slow(_, client, message):
    await asyncio.sleep(0.01)
    return client is app and message.text.startswith("slow")

app.on_message(filters.command("auto")).reply("<b>{text}</b> by {from.first_name}").forward([1003, "me"])
app.on_message(filters.text & filters.create(slow) & filters.private).reply("found it").call("sendMessage", chat_id="{chat.id}", text="{text}!")
app.on_message(filters.command("wrong")).reply("x").call("sendMessage", chat_id="@nobody_there", text="x")
app.on_album().copy("@cleo_c")
app.on_message(filters.command("like")).react("\U0001f44d")


@app.on_message(filters.command("like"), group=1)
def like(message):
    message.react(["\U0001f525"], is_big=True)
    message.react({"type": "emoji", "emoji": "\U0001f601"})
    message.react(reaction="\u2764")
    message.react()


@app.on_message(filters.command("name"))
def name(message):
    answer = message.ask("your name?", filters.text, timeout=20)
    again = message.chat.ask(f"and your age, {answer.text}?")
    message.answer(f"{answer.text} is {again.text}")


@app.on_message(filters.command("later"))
async def patient(client, message):
    try:
        await message.ask("quick!", timeout=0.3)
    except TimeoutError as problem:
        await message.answer(str(problem))
    answer = await client.ask(message.chat.id, "again?", ~filters.command("no"))
    await answer.reply("thanks")


@app.on_chat_action(lambda action: action.action == "typing")
def typing(action):
    note("typing", action.from_user.first_name, action.chat.title)


@app.on_update("user_status")
def status(what):
    note("status", what.user.first_name, what.status)


@app.on_deleted_messages(filters.chat("team_room"))
def deleted(what):
    note("deleted", what.message_ids)


friends = filters.user()


@app.on_message(filters.command("friend") & friends)
def friend(message):
    note("friend", message.from_user.first_name)


@app.on_message(filters.command("add"))
def add(message):
    friends.add("@Ben_B")
    note("added")


@app.on_message(filters.command("remove"))
def remove(message):
    friends.remove(1002, "ben_b")
    app.remove_handler(friend)
    note("removed")


@app.on_message(filters.command("once"))
def once(message):
    def extra(message):
        note("extra")
        app.remove_handler(handler, group)
    handler, group = app.add_handler(MessageHandler(extra, filters.command("extra")), 5)
    note("one more")


for wrong in (lambda: app.on_message(filters.text).reply_photo(b"bytes"), lambda: app.on_message(filters.text).reply_photo(iter([b"bytes"])), lambda: app.on_message(lambda: True)(note), lambda: app.on_message(5)(note)):
    try:
        wrong()
        note("no error")
    except (ApiError, TypeError) as problem:
        note(type(problem).__name__)

note("threads", threading.active_count() < 4)
if sys.argv[1] == "sync":
    app.run()
else:
    async def main():
        async with app:
            heard = await app.listen(filters.command("listen"))
            await heard.reply("heard")
            waiting = app.listen(filters.text, kind="edited_message")
            await asyncio.sleep(0.1)
            waiting.cancel()
            try:
                await app.ask("@nobody_there", "x")
            except ApiError as problem:
                note(problem)
            answers = await asyncio.gather(*[app.ask(who, "all?") for who in ("@ben_b", "@cleo_c")])
            note([one.text for one in answers])
            assert (await app.ask("me", "to me")).text == "from me"
            note("done")
            await app.listen(filters.command("end"))
    asyncio.run(main())
note("over", len(app._placed), app._engine)
time.sleep(0.1)
