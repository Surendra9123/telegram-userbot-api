# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
PACKAGES = os.path.join(ROOT, "packages")
GUIDES = os.path.join(ROOT, "docs")
THEME = os.path.join(HERE, "theme")

REPOSITORY = "https://github.com/Surendra9123/telegram-userbot-api"
SITE = "https://surendra9123.github.io/telegram-userbot-api"
TITLE = "Telegram Userbot API"
ABOUT = "Programs for Telegram user accounts and bots, with Python, JavaScript or any other language."
TELEGRAM = "https://core.telegram.org/method"

EDITIONS = {"python": "Python", "javascript": "JavaScript", "languages": "Other languages"}
RAW = "raw"
FRONT = "front"
AREAS = {**EDITIONS, RAW: "Telegram's own methods"}
OF_EDITION = {"python": "python", "py": "python", "javascript": "javascript", "js": "javascript", "mjs": "javascript"}

TABS = {
    "php": "PHP", "ruby": "Ruby", "go": "Go", "java": "Java", "csharp": "C#", "rust": "Rust", "bash": "Bash", "shell": "Shell", "http": "HTTP", "json": "JSON",
}
RAW_TABS = {"python": "Python", "javascript": "JavaScript", **TABS}
LEXERS = {"shell": "bash", "http": "bash", "js": "javascript", "mjs": "javascript", "py": "python", "rb": "ruby", "cs": "csharp", "rs": "rust", "sh": "bash", "nginx": "nginx", "text": "text", "ini": "ini"}
CODE_NAMES = {"python": "Python", "javascript": "JavaScript", "bash": "Shell", "json": "JSON", "ini": "File", "nginx": "nginx", "text": "Text", "html": "HTML", **{name: title for name, title in TABS.items() if name != "bash"}}

PYTHON_WORDS = {"chat": "int | str", "chats": "int | str | list", "file": "str | bytes | file | stream", "str": "str", "int": "int", "float": "float", "bool": "bool", "ints": "int | list", "list": "list", "any": "any", "object": "dict"}
SCRIPT_WORDS = {"chat": "number | string", "chats": "number | string | array", "file": "string | Buffer | stream", "str": "string", "int": "number", "float": "number", "bool": "boolean", "ints": "number | array", "list": "array", "any": "any", "object": "object"}
OTHER_WORDS = {"chat": "number or text", "chats": "list of numbers or texts", "file": "file", "str": "text", "int": "number", "float": "decimal number", "bool": "true or false", "ints": "list of numbers", "list": "list", "any": "any", "object": "object"}
KIND_WORDS = {"python": PYTHON_WORDS, "javascript": SCRIPT_WORDS, "languages": OTHER_WORDS}

FIELD_WORDS = {
    "python": {"str": "str", "int": "int", "float": "float", "bool": "bool", "Any": "any", "Object": "Object"},
    "javascript": {"str": "string", "int": "number", "float": "number", "bool": "boolean", "Any": "any", "Object": "object"},
    "languages": {"str": "text", "int": "number", "float": "decimal number", "bool": "true or false", "Any": "any", "Object": "object"},
}

FLOW_GROUPS = {
    "send": "In every method that sends", "also": "In every method that sends", "caption": "For the caption", "list": "To go through the list", "audience": "Who may see it", "folder": "What is in the folder", "bill": "More about the invoice",
}
TRANSFER_WORDS = {
    "python": {"progress": ("function", "Is told [how far the upload is](guide:files#progress), in bytes: `progress(done, total)`.")},
    "javascript": {"progress": ("function", "Is told [how far the upload is](guide:files#progress), in bytes: `progress(done, total)`."), "signal": ("AbortSignal", "[Stops the upload](guide:files#stop-a-transfer).")},
    "languages": {},
}
LAST_GROUPS = ("send", "also", "list", "bill")
MIN_GROUP = 4

FILE_ENDINGS = ("jpg", "png", "mp4", "pdf", "mp3", "ogg", "webp")
FILE_PLACE = "file:///home/me/"

PLAIN_KINDS = ("str", "int", "float", "bool", "Any", "Object")
SOON_POSITIONAL = 2
VALUE_WIDTH = 110
WIDTH = 92
SEARCH_WORDS = 400
LONG_NAME = 24
WAYS = 8
REDIRECT = '<!doctype html><meta charset="utf-8"><title>{title}</title><link rel="canonical" href="{to}"><meta name="robots" content="noindex"><script>const map={map};location.replace(map[location.hash.slice(1).toLowerCase()]||{to_text})</script><noscript><meta http-equiv="refresh" content="0;url={to}"></noscript><a href="{to}">{title}</a>\n'

SERVER_KINDS = {"timeout": "int", "allowed_updates": "list", "url": "str", "secret_token": "str", "max_connections": "int", "drop_pending_updates": "bool", "ip_address": "str", "certificate": "file"}
SERVER_NEEDED = {"getFile": ["file_id"], "setWebhook": ["url"]}

SHAPE_WORDS = {"Message": "message", "CallbackQuery": "query", "InlineQuery": "query", "PreCheckoutQuery": "query", "ShippingQuery": "query", "WidgetQuery": "query", "Album": "album", "Story": "story", "Call": "call", "Poll": "poll", "PollAnswer": "answer", "NewLogin": "login", "Connection": "connection"}
PROOF_NAMES = {"message": "Message", "query": "CallbackQuery", "chat": "Chat", "user": "User", "story": "Story", "album": "Album", "login": "NewLogin"}
OBJECT_GIVES = {
    "*": ("stop_propagation", "continue_propagation", "get", "to_dict", "command", "matches"), "Message": ("id", "is_mine", "ask", "download", "stream"), "Chat": ("full_name", "ask"), "User": ("full_name", "ask"),
}
OTHER_PACKAGES = ("pyrogram", "pytgcalls", "aiogram", "grammy", "requests")
UPDATE_NUMBER = 512346
LONG_ANSWER = 5000
WHO_FILTERS = ("me", "outgoing", "incoming", "bot", "private", "group", "channel", "forum", "all")
CONTENT_FILTERS = (
    "text", "caption", "media", "photo", "video", "audio", "voice", "document", "animation", "sticker", "video_note", "location", "venue", "contact", "poll", "dice", "media_group", "media_spoiler",
)
SERVICE_FILTERS = ("service", "new_chat_members", "left_chat_member", "new_chat_title", "new_chat_photo", "pinned_message")
ABOUT_TYPES = {
    "python": "The names are those of the Bot API. Only `from` is called `from_user`, because Python needs that word itself. A field that is not there is `None`, and a date is the number of seconds since 1970.",
    "javascript": "The names are those of the Bot API. A field that is not there is `undefined`, and a date is the number of seconds since 1970.",
    "languages": "They come as JSON, and the names are those of the Bot API. A field without a value is left out, and a date is the number of seconds since 1970.",
}

LANGUAGE_PAGE = ("title", "card", "needs", "save", "start", "file", "server_start", "server_file", "server_needs")
LANGUAGE_CARDS = {"shell": "From the shell, without a program", "http": "A server like the Bot API", "json": "Any other language"}
LANGUAGE_STARTS = {"shell": "shell", "http": "server", "json": "protocol"}
PEOPLE_EDITIONS = {"packages": ["python", "javascript"]}
SHOWN_BY = 'html[data-lang="{0}"] [data-for]:not([data-for~="{0}"]){{display:none}}\nhtml[data-lang="{0}"] .langs [data-lang="{0}"]{{color:var(--accent);border-color:var(--accent);font-weight:600}}\n'

OLD_PAGES = {
    "handlers/": ("python/handlers/", {
        "filters": "python/filters/", "actions": "python/actions/", "wait-for-an-answer": "python/asking/", "several-files": "python/plugins/", "in-other-languages": "languages/handlers/", "errors": "python/errors/",
        "one-after-the-other": "python/handlers/#one-after-the-other", "kinds-of-updates": "python/updates/", "groups": "python/handlers/#groups", "start-stop-connection": "python/handlers/#start-stop-connection", "add-and-remove": "python/handlers/#add-and-remove",
    }),
    "pipe/": ("languages/", {"requests": "languages/protocol/", "updates": "languages/protocol/#updates", "handlers": "languages/handlers/", "start-and-end": "languages/protocol/#start-and-end", "several-programs-at-once": "languages/several-programs/"}),
    "pyrogram/": ("python/pyrogram/", {"voice-chats-with-py-tgcalls": "python/voice-chats/", "one-program-for-all-bots": "python/pyrogram/#one-program-for-all-bots", "what-is-different": "python/pyrogram/#what-is-different"}),
    "start/": ("languages/server/", {}),
    "login/": ("languages/login/", {"take-a-login-with-you": "languages/login/#take-a-login-with-you", "from-your-own-program": "languages/login/#from-your-own-program"}),
    "requests/": ("languages/http/", {"libraries-made-for-bots": "languages/libraries/", "errors": "languages/errors/", "parameters": "languages/http/#parameters"}),
    "files/": ("languages/files/", {"send": "languages/files/#send", "download": "languages/files/#download"}),
    "bot-methods/": ("languages/methods/", {}),
    "user-methods/": ("languages/methods/", {"later": "languages/later/", "using-bots": "languages/methods/#usebots", "your-account": "languages/methods/#account", "stories": "languages/methods/#stories"}),
    "bots/": ("languages/bots/", {}),
    "money/": ("languages/money/", {"the-ton-wallet": "languages/money/#the-ton-wallet"}),
    "rich/": ("languages/rich/", {}),
    "access-hashes/": ("languages/access-hashes/", {}),
    "settings/": ("languages/settings/", {}),
    "logs/": ("languages/logs/", {}),
    "proxies/": ("languages/proxies/", {"transports": "languages/proxies/#transports"}),
    "public/": ("languages/public/", {"admin-methods": "languages/admin/"}),
    "behaviour/": ("languages/behaviour/", {"limits": "languages/limits/"}),
    "examples/": ("languages/examples/", {}),
    "inside/": ("languages/inside/", {}),
    "updates/": ("languages/updates/", {"webhook": "languages/webhooks/", "differences-from-the-bot-api": "languages/updates/#differences-from-the-bot-api"}),
    "methods/": ("languages/methods/", {}),
    "types/": ("languages/types/", {"what-every-method-answers": "languages/methods/"}),
    "raw/answers/": ("raw/types/", None),
    "speed/": ("languages/speed/", None),
}
LOST = '<p class="lead">The address leads nowhere. Choose your language above, or search with the key <kbd>/</kbd>.</p>\n'
LEFT_OVER = r"\]\([^)]*\)|\{\{|\}\}|\*\*\w[^<]*\*\*|%\w+%|:::|`"
TEXT_CHECKS = {"No full stop at the end": r"^(?![|#:%<\-*]|\d+\. .*:$)[^\n]*[\w`)\]]$"}
