# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, os, re, sys

sys.dont_write_bytecode = True
import build

WORDS = {"str": "text", "int": "number", "float": "decimal number", "bool": "true or false", "Any": "any value", "Object": "object"}
MANY = {"str": "texts", "int": "numbers"}
GUIDES = ["bot-methods.md", "user-methods.md", "updates.md"]
SHOWN = {
    "Message": "from text", "Chat": "title username", "User": "last_name username", "Story": "date expire_date media_type caption", "Clicked": "button text", "Messages": "", "Chats": "next_offset",
    "ChatInfo": "last_message", "ChatMember": "user custom_title", "ChatInviteLink": "name member_limit member_count", "ForumTopic": "icon_color", "Peer": "access_hash", "Poll": "question", "Album": "from caption",
    "GivenReaction": "user", "StoryViewer": "user reaction", "InviteLinkInfo": "title type member_count creates_join_request", "JoinedChat": "chat", "UserStatus": "last_online_date", "UserUpdated": "",
    "ChatEvent": "old_value new_value", "InlineResult": "title description", "SendAsChat": "chat", "Blocked": "user", "UserBlocked": "user", "Call": "user", "VideoChat": "chat title member_count",
    "NewLogin": "date device location", "MessageReaction": "user", "MessageViews": "views", "MessagesRead": "", "ChatAction": "from", "ChatUpdated": "status", "DeletedMessages": "chat", "Update": "message",
    "WebhookInfo": "max_connections", "StartedVideoChat": "video_chat_id", "ReactionType": "emoji", "Button": "callback_data", "MessageEntity": "", "File": "file_size", "PhotoSize": "file_size", "ChatStories": "total_count",
    "Origin": "sender_user date", "PaidMedia": "photo", "TopicChange": "name", "StoryLink": "chat", "Translation": "", "StickerSet": "", "InviteLinkMember": "", "JoinRequest": "bio", "ChatBoostSource": "",
}
INNER = {"Message": "from text", "Chat": "title", "ChatMember": "user", "Story": "date media_type"} | {name: SHOWN[name] for name in ("ReactionType", "InlineResult", "PaidMedia", "Button", "Blocked", "StoryViewer", "GivenReaction", "JoinRequest", "ChatEvent")}
ALBUM = {"message_id": 0, "date": 1798416000, "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "media_group_id": "13874652839182736", "media_type": "photo"}
VALUES = {
    "User.id": 1234567, "User.is_bot": False, "User.first_name": "Anna", "User.last_name": "Smith", "User.username": "anna", "Chat.id": -1001234567890, "Chat.type": "supergroup", "Chat.title": "Team", "Chat.username": "team_room",
    "message_id": 42, "date": 1798416000, "text": "Hello", "ReactionType.type": "emoji", "emoji": "👍", "MessageEntity.type": "bold", "offset": 0, "length": 5, "next_offset": "1798416000_42_-1001234567890", "GivenReactions.next_offset": "AAQ",
    "total_count": 128, "position": 0, "file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "width": 1280, "height": 720, "file_size": 84213, "duration": 12, "mime_type": "video/mp4", "file_path": "photos/file_7.jpg",
    "Story.story_id": 7, "last_read_story_id": 7, "expire_date": 1798502400, "media_type": "photo", "caption": "Good morning", "Sticker.type": "regular", "StickerSet.name": "Animals", "StickerSetInfo.name": "Animals", "StickerSet.title": "Animals",
    "StickerSetInfo.title": "Animals", "sticker_type": "regular", "sticker_count": 40, "Button.text": "Yes", "callback_data": "yes", "Clicked.type": "callback", "Clicked.text": "Thank you", "query_id": "812736418273", "InlineResult.id": "0",
    "InlineResult.type": "article", "InlineResult.title": "Berlin", "description": "Sunny, 21 °C", "WebAppUrl.url": "https://example.com/app#tgWebAppData=…", "unread_count": 3, "unread_mention_count": 0, "last_read_message_id": 39,
    "last_read_outgoing_message_id": 41, "folder_id": 2, "ChatFolder.name": "Work", "JoinedChat.status": "joined", "InviteLinkInfo.title": "Team", "InviteLinkInfo.type": "supergroup", "member_count": 128, "access_hash": "7162534152436475869",
    "input_peer": {"_": "inputPeerChannel", "channel_id": 1234567890, "access_hash": 7162534152436475869}, "not_found": ["15551234567"], "try_later": [], "ChatMember.status": "administrator", "custom_title": "Founder",
    "missing_user_ids": [1234567], "invite_link": "https://t.me/+AbCdEfGhIjKlMnOp", "is_primary": False, "is_revoked": False, "creates_join_request": False, "ChatInviteLink.name": "Newsletter", "member_limit": 500, "bio": "Likes cats",
    "message_thread_id": 17, "ForumTopic.name": "Ideas", "icon_color": 7322096, "event_id": "918273645546372819", "ChatEvent.type": "change_title", "old_value": "Group", "new_value": "Team", "boost_id": "5e1f…", "add_date": 1798416000,
    "expiration_date": 1801008000, "ChatBoostSource.source": "premium", "video_chat_id": "6172839405162738495", "session_id": "8172635445362718293", "is_current": False, "is_official_app": True, "is_unconfirmed": False, "device": "Pixel 9",
    "platform": "Android", "system_version": "SDK 36", "app_name": "Telegram Android", "app_version": "12.2.0", "ip": "203.0.113.5", "country": "Germany", "last_active_date": 1798419600, "location": "Berlin, Germany", "setting": "last_seen",
    "privacy": "contacts", "forbidden_chats": [], "amount": 250, "MyName.name": "Anna Smith", "MyDescription.description": "Likes cats", "short_description": "Likes cats", "limits": {"requests_per_second": 0, "messages_per_minute": 0, "updates": 100000},
    "updates": 12, "updates_bytes": 4821, "requests_at_once": 1, "known_people": 860, "known_chats": 94, "disk_bytes": 1236992, "update_id": 512346, "user_chat_id": 1234567, "pending_count": 1, "action": "typing",
    "UserStatus.status": "offline", "last_online_date": 1798416000, "ChatUpdated.status": "member", "changed": "name", "call_id": "4152637485960718293", "state": "ringing", "is_active": True, "VideoChat.title": "Weekly call", "old_reaction": [],
    "media_group_id": "13874652839182736", "Album.message_ids": [42, 43], "Album.messages": [ALBUM | {"message_id": 42, "caption": "Good morning"}, ALBUM | {"message_id": 43}], "pinned_chats": [], "excluded_chats": [], "message_ids": [42], "is_pinned": True, "ChatInfo.is_pinned": False, "url": "https://example.com/updates", "allow_premium_users": False, "allow_bots": False,
    "WebhookInfo.pending_update_count": 0, "max_connections": 40, "Poll.id": "5143298716253748596", "Poll.question": "Pizza or pasta?", "PollOption.text": "Pizza", "persistent_id": "MA==", "voter_count": 5, "total_voter_count": 8,
    "is_anonymous": True, "Poll.type": "regular", "AvailableReaction.title": "Thumbs Up", "Transcription.text": "See you at eight", "is_final": True, "views": 1520, "forwards": 14, "reaction_count": 31, "is_connected": True, "is_video": False,
    "has_custom_certificate": False, "is_member": False, "is_shared": False, "needs_premium": False, "is_blocked": True, "is_premium": False, "is_marked_as_unread": False, "is_muted": False, "is_closed": False,
}
YES = {"is_connected", "outgoing"}


def anchor(title):
    return re.sub(r"[^\w\- ]", "", title.lower()).replace(" ", "-")


class Docs:
    def __init__(self, folder):
        self.folder, self.pages = folder, build.pages()
        _, self.objects, methods, _, self.updates = build.read()
        self.answers = {name: about[3] for name, about in methods.items()} | build.server()
        self.page = {one["name"]: page["file"] for page in self.pages for one in page["types"]}
        self.about = {one["name"]: one["about"] for page in self.pages for one in page["types"]}
        self.places = self.places_of_methods()

    def rows(self, guide):
        title = ""
        with open(os.path.join(self.folder, guide), encoding="utf-8") as file:
            for line in file:
                if line.startswith("## "):
                    title = line[3:].strip()
                elif line.startswith("|"):
                    yield title, line

    def places_of_methods(self):
        out = {}
        for guide in GUIDES[:2]:
            for title, line in self.rows(guide):
                for name in re.findall(r"`(\w+)`", line):
                    if name in self.answers and title != "Differences":
                        out.setdefault(name, f"{guide}#{anchor(title)}")
        return out

    def method(self, name, up):
        return f"[`{name}`]({up}{self.places[name]})" if name in self.places else f"`{name}`"

    def kind(self, kind, here, up=""):
        if kind.endswith("[][]"):
            return ("rows of " if kind == "Button[][]" else "list of lists of ") + self.kind(kind[:-4], here, up)
        if kind.endswith("[]"):
            return "list of " + (MANY.get(kind[:-2]) or self.kind(kind[:-2], here, up))
        if kind in WORDS:
            return WORDS[kind]
        return f"[{kind}]({'' if self.page[kind] == here else up + self.page[kind] + '.md'}#{anchor(kind)})"

    def example(self, kind, top=True):
        shown = (SHOWN if top else INNER).get(kind, "").split()
        out = {}
        for field, inner, free in self.objects[kind]:
            if not free or field in shown:
                out[field] = self.value(kind, field, inner)
        return out

    def value(self, owner, field, kind):
        for name in (f"{owner}.{field}", field):
            if name in VALUES and (kind in WORDS or isinstance(VALUES[name], list)):
                return VALUES[name]
        if kind.endswith("[]"):
            return [self.value(owner, "", kind[:-2])]
        if kind in self.objects:
            return self.example(kind, False)
        if kind == "bool":
            return field in YES
        raise SystemExit(f"packages/docs.py: no example for {owner}.{field}")

    def written(self, value):
        show = lambda one: json.dumps(one, ensure_ascii=False)
        lines = []
        for name, one in value.items():
            whole = show(one)
            if len(whole) > 140 and isinstance(one, dict):
                whole = "{\n" + ",\n".join(f"    {show(k)}: {show(v)}" for k, v in one.items()) + "\n  }"
            elif len(whole) > 140 and isinstance(one, list):
                whole = "[\n" + ",\n".join(f"    {show(v)}" for v in one) + "\n  ]"
            lines.append(f"  {show(name)}: {whole}")
        return "{\n" + ",\n".join(lines) + "\n}"

    def one(self, about, here):
        name = about["name"]
        givers = [self.method(method, "../") + (" (a list)" if kind.endswith("[]") else "") for method, kind in self.answers.items() if kind.replace("[]", "") == name]
        kinds = [f"`{kind}`" for names, shape in self.updates.values() for kind in names if shape == name]
        inside = [other for other, fields in self.objects.items() if other not in (name, "Update") and any(kind.replace("[]", "") == name for _, kind, _ in fields)]
        out = [f"## {name}", "", sentence(about["about"]), ""]
        for title, fields in about["parts"]:
            if fields:
                out += [f"**{title}**", ""] if title else []
                out += ["| Field | Type | Meaning |", "|---|---|---|"]
                out += [f"| `{field}`{'?' if free else ''} | {self.kind(kind, here)} | {words} |" for field, kind, free, words in fields] + ["{: .fields }", ""]
        more = f" and [{len(givers) - 9} more methods](../types.md#what-every-method-answers)" if len(givers) > 12 else ""
        out += ["**Answer of** " + ", ".join(givers[:9] if more else givers) + more, ""] if givers else []
        out += ["**Update** " + ", ".join(kinds), ""] if kinds else []
        out += ["**Part of** " + ", ".join(self.kind(other, here) for other in inside), ""] if inside else []
        if givers or kinds or name == "Update":
            out += ["```json", self.written(self.example(name)), "```", ""]
        return out

    def type_page(self, page, order):
        out = head(page["title"], f"{page['about'].rstrip('.')}: {', '.join(one['name'] for one in page['types'][:6])}, …", order, "parent: Types")
        out += [sentence(page["about"]) + " A `?` means: the field is only there if there is something to say.", ""]
        out += [f"* [{one['name']}](#{anchor(one['name'])})" for one in page["types"]] + ["{: .names }", ""]
        return out + [line for one in page["types"] for line in self.one(one, page["file"])]

    def overview(self):
        out = head("Types", "What the methods answer with: every type, every field, with examples", 6.5, "has_toc: false")
        out += [
            "What a method answers is one of these types, a list of them, or simply `true`, a number or a text: [the answers of all methods](#what-every-method-answers). The updates are made of these types too. Where it can be, names and fields are those of the Bot API.", "",
            "The same fields are there in every language:", "",
            "| | The name of the sender |", "|---|---|",
            "| HTTP and JSON | `answer[\"result\"][\"from\"][\"first_name\"]` |",
            "| [Python](python.md) | `message.from_user.first_name`. Only `from` has another name there, because Python needs that word itself. What is missing is `None` |",
            "| [JavaScript](javascript.md) | `message.from.first_name`. What is missing is `undefined` |", "",
            "A date is a Unix time: the seconds since 1970.", "",
        ]
        for page in self.pages:
            out += [f"## {page['title']}", "", "| Type | |", "|---|---|"]
            out += [f"| {self.kind(one['name'], '', 'types/')} | {plain(one['about'])} |" for one in page["types"]] + [""]
        out += ["## What every method answers", "", "| Method | Answer |", "|---|---|"]
        for name, kind in sorted(self.answers.items(), key=lambda a: a[0].lower()):
            out.append(f"| {self.method(name, '')} | {'`true`' if kind == 'bool' and name != 'checkUsername' else self.kind(kind, '', 'types/')} |")
        return out + ["", "[Raw methods](raw.md) answer with Telegram's own types. They are explained there."]

    def whole(self):
        lines = {"types.md": self.overview(), **{f"types/{page['file']}.md": self.type_page(page, order) for order, page in enumerate(self.pages, 1)}}
        return {os.path.join(self.folder, name): "\n".join(some) + "\n" for name, some in lines.items()}

    def write(self):
        os.makedirs(os.path.join(self.folder, "types"), exist_ok=True)
        for name, text in self.whole().items():
            with open(name, "w", encoding="utf-8") as file:
                file.write(text)
        print(f"{len(self.page)} types and the answers of {len(self.answers)} methods written to {self.folder}")

    def check(self):
        wrong = []
        for guide in GUIDES:
            for title, line in self.rows(guide):
                named = [(page, there) for _, page, there in re.findall(r"\[(\w+)\]\(types/(\w+)\.md#(\w+)\)", line)]
                known = {(page, anchor(name)) for name, page in self.page.items()}
                wrong += [f"{guide}: there is no type {page}.md#{there}" for page, there in named if (page, there) not in known]
                first = line.split("|")[1] if line.startswith("|") else line
                methods = [name for name in re.findall(r"`(\w+)`", first if guide == "user-methods.md" else line) if name in self.answers]
                wanted = {anchor(self.answers[name].replace("[]", "")) for name in methods} & {anchor(name) for name in self.page}
                if guide != "updates.md" and title != "Differences" and methods and {there for _, there in named} != wanted:
                    wrong.append(f"{guide}: {', '.join(methods[:4])} answer with {', '.join(sorted(wanted)) or 'no type'}, but the line names {', '.join(sorted({there for _, there in named})) or 'none'}")
        wrong += [f"{name} is in no guide" for name in self.answers if name not in self.places]
        for name, text in self.whole().items():
            if not os.path.exists(name) or open(name, encoding="utf-8").read() != text:
                wrong.append(f"{os.path.relpath(name, build.ROOT)} is not up to date: python3 packages/docs.py docs")
        if wrong:
            sys.exit("docs: " + "\n".join(wrong))
        print(f"docs: the guides name the right types for {len(self.answers)} methods")


def sentence(text):
    return text if text[-1] in ".:)" else text + "."


def plain(text):
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    return re.split(r"\. |: ", text)[0]


def head(title, about, order, *more):
    return ["---", f"title: {title}", "description: " + json.dumps(about, ensure_ascii=False), *more, f"nav_order: {order}", "generated: true", "---", "", f"# {title}", ""]


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: python3 docs.py <folder> | check")
    if sys.argv[1] == "check":
        Docs(os.path.join(build.ROOT, "docs")).check()
    else:
        Docs(sys.argv[1]).write()
