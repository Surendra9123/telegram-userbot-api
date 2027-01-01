# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, inspect, io, json, os, sys, time
from importlib import import_module

LIB = os.environ.get("LIB", "telegram_userbot_api.compat")
load = lambda name: import_module(f"{LIB}.{name}" if name else LIB)
Client, filters, enums = (getattr(load(""), name) for name in ("Client", "filters", "enums"))
t, errors, raw = load("types"), load("errors"), load("raw")
functions, raw_types = load("raw.functions"), load("raw.types")
Button, Rows = t.InlineKeyboardButton, t.InlineKeyboardMarkup
Style, Mark = enums.ButtonStyle, enums.ParseMode
TEAM, ANNA = -1000000000501, 1001
queries = []


def plain(value):
    if isinstance(value, BaseException):
        kinds = [k.__name__ for k in type(value).__mro__ if k.__module__.startswith((LIB, "pyrogram"))]
        return {"error": type(value).__name__, "value": getattr(value, "value", None), "kinds": kinds or [k.__name__ for k in type(value).__mro__]}
    if isinstance(value, dict):
        return {str(k): plain(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(v) for v in value]
    if isinstance(value, io.BytesIO):
        return {"file": value.name.rpartition(".")[2], "size": len(value.getvalue())}
    if isinstance(value, (str, int, float, bool)) or value is None:
        return value
    return json.loads(str(value))


def note(name, value):
    print("NOTE " + json.dumps([name, plain(value)], ensure_ascii=False) + "\n", end="", flush=True)


app = Client("balance_bot", api_id=12345, api_hash="0123456789abcdef" * 2, bot_token=os.environ["BOT_TOKEN"], workers=8, workdir=".", fetch_topics=False, fetch_stories=False, max_topic_cache_size=10, max_message_cache_size=10, sleep_threshold=0)
app.set_parse_mode(Mark.MARKDOWN)


@app.on_message(group=-1)
async def every(client, message):
    note("all", message)


@app.on_edited_message(group=-1)
async def edited(client, message):
    note("edited", message)


@app.on_callback_query(group=-1)
async def every_press(client, query):
    note("press", query)


@app.on_inline_query(group=-1)
async def every_question(client, query):
    note("question", query)


@app.on_message(filters.command(["start", "help"], prefixes=["/", "!"]) & filters.private)
async def start(client, message):
    note("command", message.command)
    sent = await message.reply_text("**Welcome** __you__ `code` [me](tg://user?id=1001)", reply_markup=Rows([
        [Button("Add", callback_data="add_5", style=Style.SUCCESS), Button("Drop", callback_data="drop_5", style=Style.DANGER), Button("Look", callback_data=b"look", style=Style.PRIMARY)],
        [Button("Site", url="https://example.com/?a=1")], [Button("App", web_app=t.WebAppInfo(url="https://app.example.com"))], [Button("Here", switch_inline_query_current_chat="500")],
    ]))
    note("sent", sent)


@app.on_callback_query(filters.regex(r"^add_(\d+)$"))
async def add(client, query):
    note("matches", [m.group(1) for m in query.matches])
    note("answered", await query.answer("**Added** " + query.matches[0].group(1), show_alert=True))
    note("changed", await query.message.edit_text(f"Now {query.data} by {query.from_user.full_name}", reply_markup=Rows([[Button("Again", callback_data="again")]])))
    note("unmarked", await query.message.edit_reply_markup(None))
    try:
        await query.message.edit_text(f"Now {query.data} by {query.from_user.full_name}")
    except errors.MessageNotModified as problem:
        note("same", problem)


@app.on_callback_query(filters.regex("^inline"))
async def inline_press(client, query):
    note("where", bool(query.inline_message_id))
    note("inline text", await client.edit_inline_text(query.inline_message_id, "**new** text", reply_markup=Rows([[Button("More", callback_data="inline2")]])))
    note("inline markup", await client.edit_inline_reply_markup(query.inline_message_id, reply_markup=Rows([[Button("Last", callback_data="inline3")]])))
    note("query edit", await query.edit_message_text("through the query"))
    await query.answer()


@app.on_inline_query()
async def question(client, query):
    article = t.InlineQueryResultArticle(title="Pay " + query.query, description="to somebody", thumb_url="https://example.com/a.png", input_message_content=t.InputTextMessageContent(message_text="**Pay** " + query.query), reply_markup=Rows([[Button("Yes", callback_data="inline1", style=Style.SUCCESS)]]), id="one")
    note("results", await client.answer_inline_query(query.id, results=[article], cache_time=1, is_personal=True, switch_pm_text="Open the bot", switch_pm_parameter="from_inline"))


@app.on_pre_checkout_query()
async def checkout(client, query):
    note("checkout", query)
    note("agreed", await (query.answer(ok=False, error_message="not today") if query.invoice_payload == "bad" else query.answer(ok=True)))


@app.on_message(filters.successful_payment)
async def paid(client, message):
    note("paid", message.successful_payment)


@app.on_message(filters.group & filters.text, group=0)
async def first(client, message):
    note("group 0", message.text)


@app.on_message(filters.group & filters.regex("table"), group=22)
async def table(client, message):
    note("group 22", [message.matches[0].group(0), message.text.markdown, message.text.html, plain(message.reply_to_message), message.reply_to_message_id])
    people = [e.user.id for e in message.entities or [] if e.type == enums.MessageEntityType.TEXT_MENTION]
    note("people", people)
    note("repeat", (await message.reply(message.text.markdown)).text.markdown)


@app.on_chat_member_updated()
async def member(client, update):
    note("member", update)
    if update.new_chat_member and update.new_chat_member.user.is_self and update.new_chat_member.status == enums.ChatMemberStatus.ADMINISTRATOR:
        note("admins", [(m.user.id, str(m.status)) async for m in client.get_chat_members(update.chat.id, filter=enums.ChatMembersFilter.ADMINISTRATORS)])


@app.on_deleted_messages()
async def deleted(client, messages):
    note("deleted", messages)


@app.on_message(filters.command("calls") & filters.private)
async def calls(client, message):
    for name, call in CALLS.items():
        try:
            out = call(message)
            out = [one async for one in out] if inspect.isasyncgen(out) else await out
        except Exception as problem:
            out = problem
        note(name, out)
    note("calls done", None)


async def poll_of(m):
    sent = await app.send_poll(m.chat.id, "**What**?", ["__one__", t.InputPollOption(text="two")], is_anonymous=False, type=enums.PollType.QUIZ, correct_option_ids=[1], explanation="`why`")
    stopped = await app.stop_poll(m.chat.id, sent.id)
    return [sent, stopped]


async def files(m):
    sent = await m.reply_document(io.BytesIO(b"0123456789" * 50), file_name="list.txt", caption="**a** list")
    path = await sent.download("got/")
    kept = await sent.download(in_memory=True)
    seen = []
    named = await app.download_media(sent.document.file_id, file_name="got/named.bin", progress=lambda now, size: seen.append((now, size)))
    out = [sent, os.path.relpath(path), open(path, "rb").read().decode(), kept, os.path.basename(named), seen[-1:], [len(part) async for part in app.stream_media(sent)]]
    again = await app.send_document(m.chat.id, sent.document.file_id, caption="again")
    return [*out, again, await app.send_cached_media(m.chat.id, sent.document.file_id, "cached")]


def named(data, name):
    file = io.BytesIO(data)
    file.name = name
    return file


async def group_of(m):
    media = [t.InputMediaDocument(named(b"first", "1.txt"), caption="**one**"), t.InputMediaDocument(named(b"second", "2.txt"), caption="two")]
    sent = await app.send_media_group(m.chat.id, media)
    return [sent, len(await app.get_media_group(m.chat.id, sent[0].id))]


async def copies(m):
    sent = await m.reply("**source**", reply_markup=Rows([[Button("B", callback_data="b")]]))
    return [await sent.copy(TEAM), await app.copy_message(TEAM, m.chat.id, sent.id, reply_markup=None), await sent.forward(TEAM), await app.forward_messages(TEAM, m.chat.id, [sent.id]), await app.forward_messages(TEAM, m.chat.id, sent.id, hide_sender_name=True)]


async def deletes(m):
    sent = [await m.reply(str(n)) for n in range(3)]
    return [await sent[0].delete(), await app.delete_messages(m.chat.id, [s.id for s in sent[1:]]), await app.delete_messages(m.chat.id, sent[0].id)]


async def edits(m):
    sent = await app.send_message(m.chat.id, "plain", parse_mode=Mark.DISABLED)
    a = await app.edit_message_text(m.chat.id, sent.id, "<b>html</b> &amp; <a href='https://e.com'>link</a>", parse_mode=Mark.HTML, link_preview_options=t.LinkPreviewOptions(is_disabled=True))
    b = await app.edit_message_reply_markup(m.chat.id, sent.id, Rows([[Button("x", callback_data="x")]]))
    return [sent, a, b, await app.edit_message_reply_markup(m.chat.id, sent.id)]


async def keyboards(m):
    rows = t.ReplyKeyboardMarkup([[t.KeyboardButton("Phone", request_contact=True), "Text"], [t.KeyboardButton("App", web_app=t.WebAppInfo(url="https://app.example.com"))]], resize_keyboard=True, one_time_keyboard=True, placeholder="choose")
    return [await m.reply("keys", reply_markup=rows), await m.reply("gone", reply_markup=t.ReplyKeyboardRemove()), await m.reply("force", reply_markup=t.ForceReply(selective=True))]


async def invoice(m):
    return await app.send_invoice(m.chat.id, "Coins", "100 coins", "pack-100", "XTR", [t.LabeledPrice("Coins", 50)], reply_markup=Rows([[Button("Pay 50", pay=True)]]))


CALLS = {
    "get_me": lambda m: app.get_me(),
    "commands": lambda m: app.set_bot_commands(commands=[t.BotCommand("start", "Start it"), t.BotCommand("help", "Help")]),
    "commands back": lambda m: app.get_bot_commands(),
    "commands gone": lambda m: app.delete_bot_commands(),
    "get_users": lambda m: app.get_users([ANNA, 1002]),
    "get_user": lambda m: app.get_users("anna_a"),
    "get_user me": lambda m: app.get_users("me"),
    "get_user unknown": lambda m: app.get_users(999),
    "get_chat short": lambda m: app.get_chat(TEAM, force_full=False),
    "get_chat": lambda m: app.get_chat("team_room"),
    "get_chat user": lambda m: app.get_chat(ANNA),
    "get_chat unknown": lambda m: app.get_chat("nobody_here"),
    "resolve_peer": lambda m: app.resolve_peer(TEAM),
    "resolve_peer me": lambda m: app.resolve_peer("me"),
    "raw users": lambda m: app.invoke(functions.users.GetUsers(id=[raw_types.InputUserSelf()])),
    "raw refused": lambda m: app.invoke(functions.messages.DeleteMessages(id=[], revoke=True)) if False else app.invoke(functions.contacts.ResolveUsername(username="nobody_here")),
    "send formats": lambda m: app.send_message(m.chat.id, "**b** __i__ --u-- ~~s~~ ||sp|| `c`\n```python\nx = 1\n```\n[l](https://e.com) 1.5! - no", link_preview_options=t.LinkPreviewOptions(is_disabled=True)),
    "send html": lambda m: app.send_message(m.chat.id, "<b>b</b> <blockquote>q</blockquote> <tg-spoiler>s</tg-spoiler>", parse_mode=Mark.HTML),
    "send quoted": lambda m: m.reply("quoted", quote=True),
    "send reply": lambda m: app.send_message(m.chat.id, "reply", reply_parameters=t.ReplyParameters(message_id=m.id)),
    "send empty": lambda m: app.send_message(m.chat.id, " "),
    "send long": lambda m: app.send_message(m.chat.id, "x" * 5000),
    "send unknown": lambda m: app.send_message(999, "x"),
    "send unknown name": lambda m: app.send_message("nobody_here", "x"),
    "flood": lambda m: app.send_chat_action(m.chat.id, enums.ChatAction.TYPING),
    "get_messages": lambda m: app.get_messages(m.chat.id, m.id),
    "get_messages many": lambda m: app.get_messages(m.chat.id, [m.id, 99999]),
    "member": lambda m: app.get_chat_member(TEAM, ANNA),
    "member none": lambda m: app.get_chat_member(TEAM, 1003),
    "members": lambda m: app.get_chat_members(TEAM, filter=enums.ChatMembersFilter.RECENT),
    "members two": lambda m: app.get_chat_members(TEAM, limit=2),
    "count": lambda m: app.get_chat_members_count(TEAM),
    "edits": edits, "deletes": deletes, "copies": copies, "keyboards": keyboards, "poll": poll_of, "files": files, "album": group_of, "invoice": invoice,
    "photo": lambda m: m.reply_photo("photo.jpg", caption="**look**", reply_markup=Rows([[Button("p", callback_data="p")]])),
    "video": lambda m: m.reply_video("video.mp4", caption="clip", thumb="photo.jpg", duration=3, width=320, height=240),
    "voice": lambda m: m.reply_voice(named(b"OggS" * 30, "voice.ogg"), duration=2),
    "location": lambda m: m.reply_location(55.7, 37.6),
    "contact": lambda m: app.send_contact(m.chat.id, "+15550001", "Nina", "N"),
    "dice": lambda m: app.send_dice(m.chat.id, "🎯"),
    "ban": lambda m: app.ban_chat_member(TEAM, 1003),
    "unban": lambda m: app.unban_chat_member(TEAM, 1003),
    "restrict": lambda m: app.restrict_chat_member(TEAM, 1002, t.ChatPermissions(can_send_messages=True)),
    "promote": lambda m: app.promote_chat_member(TEAM, 1002, t.ChatAdministratorRights(can_delete_messages=True)),
    "permissions": lambda m: app.set_chat_permissions(TEAM, t.ChatPermissions(can_send_messages=True, can_send_photos=True)),
    "title": lambda m: app.set_chat_title(TEAM, "Team two"),
    "link": lambda m: app.create_chat_invite_link(TEAM, name="friends", member_limit=5),
    "pin": lambda m: app.pin_chat_message(TEAM, 1),
    "unpin": lambda m: app.unpin_chat_message(TEAM, 1),
    "reaction": lambda m: app.send_reaction(m.chat.id, m.id, "👍"),
    "leave": lambda m: app.leave_chat(-1000000000502),
}


async def main():
    began = time.time()
    async with app:
        note("up", [app.me.id, app.me.username, app.is_connected])
        print("READY", round(time.time() - began, 2), flush=True)
        if len(sys.argv) > 1:
            await asyncio.sleep(float(sys.argv[1]))
        else:
            await asyncio.get_running_loop().run_in_executor(None, sys.stdin.readline)
    note("down", app.is_connected)


asyncio.run(main())
