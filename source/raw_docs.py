# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import collections, json, os, re, sys, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(HERE, "tests"))
import tl

LIST = os.path.join(HERE, "schema", "api.tl")
ABOUT_FILE = os.path.join(HERE, "schema", "methods.txt")
TELEGRAM = "https://core.telegram.org/method"
FILE = {"_": "inputFile", "id": 1234567890, "parts": 1, "name": "photo.jpg", "md5_checksum": ""}
WORDS = {
    "int": "number", "long": "number (64 bit)", "double": "decimal number", "string": "text", "bytes": "bytes in base64", "Bool": "true or false",
    "true": "true or false", "int128": "16 bytes in base64", "int256": "32 bytes in base64", "!X": "another method, with its name in `_`",
    "InputPeer": "chat: number, `@username` or `me`", "InputUser": "person: number, `@username` or `me`",
    "InputChannel": "channel or supergroup: number or `@username`", "InputMessage": "message number",
}
MANY = {
    "int": "numbers", "long": "numbers (64 bit)", "string": "texts", "bytes": "bytes in base64", "InputPeer": "chats: numbers, `@username` or `me`",
    "InputUser": "people: numbers, `@username` or `me`", "InputMessage": "message numbers",
}
PLAIN = {
    "bytes": "SGVsbG8=", "Bool": True, "true": True, "double": 1.5, "int128": "AAECAwQFBgcICQoLDA0ODw==", "int256": "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
    "!X": {"_": "help.getNearestDc"}, "InputMessage": 42,
}
TEXTS = {
    "message": "Hello", "text": "Hello", "q": "hello", "query": "hello", "title": "My title", "about": "About me", "description": "About me", "username": "new_username",
    "first_name": "Anna", "last_name": "", "lang_code": "en", "to_lang": "en", "lang_pack": "tdesktop", "phone_number": "+15551234567", "phone": "+15551234567",
    "url": "https://example.com", "link": "https://example.com", "offset": "", "emoticon": "👍", "mime_type": "image/jpeg", "file_name": "photo.jpg",
    "short_name": "Animals", "phone_code": "12345", "code": "12345", "email": "anna@example.com", "data": "{}", "currency": "USD", "thumb_size": "",
    "caption": "Hello", "comment": "Hello", "name": "My name", "address": "Main Street 1", "timezone_id": "Europe/Berlin",
}
NUMBERS = {
    "limit": 10, "period": 86400, "duration": 10, "seconds": 10, "version": 0, "lat": 48.8584, "long": 2.2945, "until_date": 1798761600, "schedule_date": 1798761600,
    "expires_at": 1798761600, "date": 1798761600, "folder_id": 1, "width": 512, "height": 512, "w": 512, "h": 512, "x": 0.5, "y": 0.5,
}
OBJECTS = {
    "InputMedia": {"_": "inputMediaDice", "emoticon": "🎲"},
    "MessagesFilter": {"_": "inputMessagesFilterPhotos"},
    "InputPrivacyRule": {"_": "inputPrivacyValueAllowContacts"},
    "Reaction": {"_": "reactionEmoji", "emoticon": "👍"},
    "InputStickerSet": {"_": "inputStickerSetShortName", "short_name": "Animals"},
    "InputFile": FILE,
    "InputChatPhoto": {"_": "inputChatUploadedPhoto", "file": FILE},
    "InputGeoPoint": {"_": "inputGeoPoint", "lat": 48.8584, "long": 2.2945},
    "ChatBannedRights": {"_": "chatBannedRights", "send_media": True, "until_date": 0},
    "ChatAdminRights": {"_": "chatAdminRights", "delete_messages": True, "invite_users": True},
    "InputPeerNotifySettings": {"_": "inputPeerNotifySettings", "mute_until": 2147483647},
    "MessageEntity": {"_": "messageEntityBold", "offset": 0, "length": 5},
    "PeerColor": {"_": "peerColor", "color": 5},
    "InputInvoice": {"_": "inputInvoiceMessage", "peer": "@username", "msg_id": 42},
    "InputStickeredMedia": {"_": "inputStickeredMediaPhoto", "id": {"_": "inputPhoto", "id": 1234567890, "access_hash": 1234567890, "file_reference": "SGVsbG8="}},
}
ALSO = {
    "account.updateProfile": ["first_name", "about"], "account.updateColor": ["color"], "account.updateBirthday": ["birthday"],
    "account.updateBusinessWorkHours": ["business_work_hours"], "account.updateBusinessLocation": ["address"], "account.updateBusinessIntro": ["intro"],
    "account.updateBusinessGreetingMessage": ["message"], "account.updateBusinessAwayMessage": ["message"], "aicompose.setChatStyle": ["style"],
    "auth.signIn": ["phone_code"],
    "bots.setCustomVerification": ["custom_description"], "channels.updateColor": ["color"], "feed.setForYouSettings": ["translate_to_lang"],
    "messages.editInlineBotMessage": ["message"], "messages.editInlineBotMessageWidgetData": ["public_data"], "messages.editMessage": ["message"],
    "messages.editMessageWidgetData": ["public_data"], "messages.requestUrlAuth": ["url"], "messages.sendReaction": ["reaction"],
    "messages.setChatWallPaper": ["wallpaper"], "messages.updateDialogFilter": ["filter"], "phone.toggleGroupCallRecord": ["title"],
    "phone.toggleGroupCallSettings": ["join_muted"], "stickers.setStickerSetThumb": ["thumb_document_id"], "stories.editStory": ["caption", "entities"],
}
GROUPS = {
    "auth": "This API logs accounts in by itself, see [Log in](../login.md). Most of these methods are only useful for programs with a login of their own.",
    "payments": "Many of these methods move money, Telegram Stars or gifts.",
    "wallet": "Many of these methods move money.",
    "updates": "This API collects updates by itself, see [Updates](../updates.md). These methods are not needed for that.",
    "upload": "This API sends and downloads files by itself, see [Files](../files.md).",
    "other": "Each of these methods carries another one inside.",
}



def texts():
    group, found = None, {}
    for line in open(ABOUT_FILE):
        if line.startswith("["):
            group = line.strip()[1:-1]
        elif group == "parameters":
            name, text = line.strip().split(": ", 1)
            found[f"= {name}"] = text
        else:
            name, mark, text = re.match(r"(\w+)([:!]) (.+)", line).groups()
            found[name if group == "other" else f"{group}.{name}"] = (text, mark == "!")
    return found


ABOUT = texts()
schema = tl.Schema(LIST)
layer = re.search(r"// LAYER (\d+)", open(LIST).read())[1]
methods = [d for d in schema.by_name.values() if d[4]]
of_type = collections.defaultdict(list)
for one in schema.by_name.values():
    if not one[4]:
        of_type[one[3]].append(one)


def inner(kind):
    found = re.match(r"^[Vv]ector<(.*)>$", kind)
    return found and found[1]


def core(kind):
    return core(inner(kind)) if inner(kind) else kind


def reached():
    seen, left = set(), {core(k) for d in methods for _, k, _ in d[2]}
    while left:
        name = left.pop()
        if name in of_type and name not in seen:
            seen.add(name)
            left |= {core(k) for d in of_type[name] for _, k, _ in d[2]}
    return seen


ASKED = reached()


def reads(method):
    return not method.startswith("auth.") and method.split(".")[-1].startswith(("get", "search", "resolve", "check"))


def usual(method, field, kind, top=True):
    if field == "random_id" and (kind == "long" or inner(kind) and any(f == "id" for f, _, _ in schema.by_name[method][2])):
        return "filled in"
    if field == "hash" and kind in ("long", "int") and (not top or reads(method)):
        return "0"
    if not top or not reads(method):
        return None
    edge = field.startswith(("offset", "max", "min", "add"))
    if kind == "int" and field == "limit":
        return "100"
    if kind in ("int", "long") and (edge or not field.endswith("id")):
        return "0"
    if kind == "string" and (field == "q" or edge):
        return "empty"
    if kind == "InputPeer" and field.startswith("offset"):
        return "empty"
    return "no filter" if kind == "MessagesFilter" else None


def cost(name, above=()):
    fields = [k for f, k, flag in schema.by_name[name][2] if k != "#" and not flag]
    return 1 + sum(least(core(k), above) for k in fields)


def least(kind, above=()):
    if kind in PLAIN or kind in OBJECTS or kind not in of_type or kind in ("InputPeer", "InputUser", "InputChannel"):
        return 1
    if kind in above:
        return 1000
    return min(cost(d[0], (*above, kind)) for d in of_type[kind])


def sample(method, field, kind):
    if inner(kind):
        return [sample(method, field, inner(kind))]
    if kind in ("InputPeer", "InputUser", "InputChannel"):
        if field in ("bot", "group"):
            return f"@your_{field}"
        own = kind != "InputChannel" and method.split(".")[-1].startswith("send") or kind == "InputUser" and reads(method)
        return "me" if own else "@telegram" if reads(method) else "@your_channel" if kind == "InputChannel" else "@username"
    if kind in PLAIN or kind in OBJECTS:
        return PLAIN.get(kind, OBJECTS.get(kind))
    if kind == "string":
        return TEXTS.get(field, f"<{field}>")
    if kind in ("int", "long"):
        if field in NUMBERS:
            return NUMBERS[field]
        if field.startswith(("offset", "add")):
            return 0
        return 42 if kind == "int" and field.endswith("id") or field.startswith(("max", "min")) else 1234567890 if kind == "long" else 1
    useful = [d for d in of_type[kind] if not re.search(r"(Empty|Unspecified|Default)$", d[0])] or of_type[kind]
    name, _, fields, _, _ = min(useful, key=lambda d: cost(d[0], (kind,)))
    return {"_": name, **{f: NUMBERS[f] if k == "double" and f in NUMBERS else sample(method, f, k) for f, k, flag in fields if k != "#" and not flag and not usual(name, f, k, False)}}


def example(definition):
    name, _, fields, _, _ = definition
    wanted = lambda f, k, flag: f in ALSO.get(name, ()) if flag else f == "limit" or not usual(name, f, k)
    return {f: sample(name, f, k) for f, k, flag in fields if k != "#" and wanted(f, k, flag)}


def python(value):
    if isinstance(value, dict):
        return "{" + ", ".join(f"{python(k)}: {python(v)}" for k, v in value.items()) + "}"
    if isinstance(value, list):
        return "[" + ", ".join(map(python, value)) + "]"
    return json.dumps(value, ensure_ascii=False) if isinstance(value, str) else repr(value)


def described():
    try:
        with urllib.request.urlopen(TELEGRAM + "s", timeout=15) as answer:
            return set(re.findall(r'href="/method/([\w.]+)"', answer.read().decode()))
    except (OSError, ValueError):
        return set()


def anchor(name):
    return re.sub(r"\W", "", name).lower()


def words(kind, short=False):
    if inner(kind):
        few = MANY.get(inner(kind)) if not (short and inner(kind) in of_type) else None
        return "list of " + (few or words(inner(kind), short))
    link = lambda: f"[{kind}]({'types' if kind in ASKED else 'answers'}.md#{anchor(kind)})"
    if kind in WORDS and not (short and kind in of_type):
        return WORDS[kind]
    return link() if kind in of_type else kind


def together(fields, field, flag):
    return [f for f, k, other in fields if flag and other == flag and f != field and k != "true"]


def about(method):
    simple = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", method.split(".")[-1])
    return ABOUT.get(method) or (simple[0].upper() + simple[1:].lower() + ".", False)


def meaning(method, field, kind):
    names = [f"{method} {field}", *([f"get {field}:{kind}", f"get {field}"] if reads(method) else []), field]
    return next((ABOUT[f"= {name}"] for name in names if f"= {name}" in ABOUT), "")


def row(method, fields, field, kind, flag):
    if flag:
        friends = together(fields, field, flag) if kind != "true" else []
        needed = "no" + (", only together with " + ", ".join(f"`{f}`" for f in friends) if friends else "")
    else:
        value = usual(method, field, kind)
        needed = "yes" if value is None else "no, " + (value if value in ("filled in", "empty", "no filter") else f"`{value}`") + (" if left out" if value != "filled in" else "")
    return f"| `{field}` | {words(kind)} | {needed} | {meaning(method, field, kind)} |"


def quoted(text):
    return "'" + text.replace("'", "'\\''") + "'"


def describe(definition, known):
    name, _, fields, gives, _ = definition
    fields = [f for f in fields if f[1] != "#"]
    given = example(definition)
    text, careful = about(name)
    out = [f"## {name}", "", *(["{: .warning }"] if careful else []), text, ""]
    if fields:
        out += ["| Parameter | Type | Needed | Meaning |", "|---|---|---|---|"]
        out += [row(name, fields, *f) for f in sorted(fields, key=lambda f: bool(f[2] or usual(name, f[0], f[1])))] + [""]
    more = f" [Description by Telegram]({TELEGRAM}/{name})" if name in known else ""
    out += [f"Answer: {'that of the other method' if gives == 'X' else words(gives, True)}.{more}", "", "```bash"]
    if given:
        out += [f"curl -s http://127.0.0.1:8090/user$TOKEN/raw/{name} \\", "  -H 'Content-Type: application/json' \\", "  -d " + quoted(json.dumps(given, ensure_ascii=False))]
    else:
        out += [f"curl -s http://127.0.0.1:8090/user$TOKEN/raw/{name}"]
    out += ["```", "", "```python", f"app.invoke({', '.join([json.dumps(name)] + [f'{f}={python(v)}' for f, v in given.items()])})", "```", ""]
    return out


def head(title, about, order, more=()):
    return ["---", f"title: {title}", f"description: {about}", "parent: Any other method of Telegram", "grand_parent: Methods", f"nav_order: {order}", "generated: true", *more, "---", "", f"# {title}", ""]


def group_page(name, members, order, known):
    out = head(name, f"The {len(members)} raw methods of the group {name} with an example for each", order)
    out += [f"{len(members)} {'method' if len(members) == 1 else 'methods'} of layer {layer}. How to use the examples: [Any other method of Telegram](../raw.md). Their values are made up, put in your own.", ""]
    if name in GROUPS:
        out += ["{: .note }", GROUPS[name], ""]
    out += [f"* [{d[0].split('.')[-1]}](#{anchor(d[0])})" for d in members] + ["{: .names }", ""]
    return out + [line for d in members for line in describe(d, known)]


def variant(definition):
    name, _, fields, _, _ = definition
    parts = [[f"`{f}` {words(k, True)}" for f, k, flag in fields if k != "#" and bool(flag) == free] for free in (False, True)]
    text = ", ".join(parts[0]) + ("; " if all(parts) else "") + ("optional " + ", ".join(parts[1]) if parts[1] else "")
    return f"* `{name}`" + (": " + text if text else "")


def type_page(title, about, intro, order, names, more=()):
    out = head(title, about, order, more) + [intro, ""]
    for name in sorted(names, key=lambda n: ("." in n, n.lower())):
        out += [f"## {name}", ""] + [variant(d) for d in of_type[name]] + [""]
    return out


def pages(known):
    groups = collections.defaultdict(list)
    for d in methods:
        groups[d[0].split(".")[0] if "." in d[0] else "other"].append(d)
    intro = "The name of the object goes into `_`, its fields next to it: `{\"_\":\"inputMediaDice\",\"emoticon\":\"🎲\"}`. "
    yield "types", type_page("Types for requests", "All objects that raw methods take", intro + "For InputPeer, InputUser and InputChannel a number, a `@username` or `me` is enough, and for InputMessage the number of the message.", 1, ASKED)
    yield "answers", type_page("Types in answers", "All objects that raw methods answer with", "The name of the object is in `_`. Optional fields are only there if they have a value.", 2, set(of_type) - ASKED, ["search_exclude: true"])
    for order, name in enumerate(sorted(groups, key=lambda n: (n == "other", n)), 3):
        yield name, group_page(name, sorted(groups[name], key=lambda d: d[0].lower()), order, known)


if sys.argv[1:] == ["examples"]:
    known = {name for name in ABOUT if not name.startswith("= ")}
    if known != {d[0] for d in methods}:
        sys.exit(f"{ABOUT_FILE}: " + ", ".join(sorted(known ^ {d[0] for d in methods})) + " should be added or removed")
    needed = lambda d: [f for f, k, flag in d[2] if k != "#" and not flag and not usual(d[0], f, k)]
    print(json.dumps([[d[0], example(d), needed(d)] for d in methods]))
elif len(sys.argv) == 2:
    os.makedirs(sys.argv[1], exist_ok=True)
    for name, lines in pages(described()):
        with open(os.path.join(sys.argv[1], name + ".md"), "w") as page:
            page.write("\n".join(lines) + "\n")
    print(f"{len(methods)} methods and {len(of_type)} types of layer {layer} written to {sys.argv[1]}")
else:
    sys.exit("usage: python3 raw_docs.py <folder> | examples")
