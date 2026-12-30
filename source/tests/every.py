# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, json, struct

from telegram import BASE, SCHEMA, Refusal

KINDS = {}
for name, _, fields, gives, is_function in SCHEMA.by_name.values():
    if not is_function:
        KINDS.setdefault(gives, []).append((name, fields))
EMPTY = ("Empty", "Forbidden", "Unsupported", "Failure")
NEVER = ("NotModified", "PublicJoinRequests", "inputEmojiStatus")
ONLY = {"payments.getUniqueStarGift": "starGiftUnique", "payments.getResaleStarGifts": "starGiftUnique", "payments.sendStarsForm": "payments.paymentResult", "help.getAppConfig": "jsonObject"}
TEXTS = {"url": "https://example.com/x", "link": "https://t.me/x", "mime_type": "video/mp4", "emoticon": "👍", "currency": "XTR", "phone": "15550001002", "phone_number": "15550001002", "username": "ben_b", "short_name": "Animals", "country_iso2": "DE"}
NUMBERS = {"user_id": 1002, "admin_id": 1002, "bot_id": 1002, "creator_id": 1002, "inviter_id": 1002, "via_bot_id": 7001, "channel_id": 501, "chat_id": 502, "date": 1700000000, "dc_id": 2, "offset": 0, "length": 1, "until_date": 1900000000, "expires": 1900000000}
OWN = {"auth.sendCode", "auth.signIn", "auth.importBotAuthorization", "auth.checkPassword", "auth.exportAuthorization", "auth.importAuthorization", "auth.bindTempAuthKey", "account.getPassword", "updates", "help.getConfig", "users.getUsers", "contacts.resolveUsername", "upload", "messages.getMessages", "channels.getMessages"}


class Everything:
    def __init__(self, world, room):
        self.world, self.room, self.old, self.round, self.sent = world, room, world.answer, 0, []
        self.says_no, self.denied = False, []
        world.answer = self.answer

    def answer(self, session, q):
        name, person = q["_"], session.key.person
        if person is None or name in OWN or name.split(".")[0] in OWN:
            return self.old(session, q)
        self.sent.append(name)
        if self.says_no and SCHEMA.by_name[name][3] == "Bool":
            self.denied.append(name)
            return False
        if name == "invokeWithBusinessConnection":
            return self.answer(session, q["query"])
        if name in ("stories.sendStory", "stories.editStory"):
            story = {"_": "storyItem", "id": q.get("id", 4), "date": 1700000000, "expire_date": 1900000000, "media": {"_": "messageMediaEmpty"}}
            new = [{"_": "updateStory", "peer": {"_": "peerUser", "user_id": person.id}, "story": story}]
            return self.world.wrap(person, new + ([{"_": "updateStoryID", "id": 4, "random_id": q["random_id"]}] if "random_id" in q else []), self.world.people.values(), [self.room])
        if name == "messages.sendMedia" and q["media"]["_"] not in ("inputMediaPhoto", "inputMediaDocument", "inputMediaUploadedPhoto", "inputMediaUploadedDocument", "inputMediaPoll"):
            q = {"_": "messages.sendMessage", **{field: q[field] for field in ("peer", "random_id") if field in q}, "message": "media"}
            return self.old(session, q)
        if name in ("messages.startBot", "messages.sendScreenshotNotification"):
            _, m, update = self.world.private(person, self.world.people[7001], "/start")[0]
            if name == "messages.sendScreenshotNotification":
                m.pop("message")
                m.update({"_": "messageService", "action": {"_": "messageActionScreenshotTaken"}})
            return self.world.wrap(person, [{"_": "updateMessageID", "id": m["id"], "random_id": q["random_id"]}, update], self.world.people.values(), [])
        if name == "stories.getStoriesByID":
            photo = {"_": "photo", "id": 1, "access_hash": 1, "file_reference": "eA==", "date": 1700000000, "dc_id": 2, "sizes": [{"_": "photoSize", "type": "x", "w": 9, "h": 9, "size": 9}]}
            story = {"_": "storyItem", "id": 1, "date": 1700000000, "expire_date": 1900000000, "media": {"_": "messageMediaPhoto", "photo": photo}, "caption": "x"}
            return {"_": "stories.stories", "count": 1, "stories": [story], "chats": [self.room.chat(person)], "users": [one.user(person) for one in self.world.people.values()]}
        if name == "account.getBotBusinessConnection":
            rights = {"_": "businessBotRights", **{field: True for field, kind, _ in SCHEMA.by_name["businessBotRights"][2] if kind != "#"}}
            connection = {"_": "botBusinessConnection", "connection_id": q["connection_id"], "user_id": 1002, "dc_id": 2, "date": 1700000000, "rights": rights}
            return self.world.wrap(person, [{"_": "updateBotBusinessConnect", "connection": connection, "qts": 0}], self.world.people.values(), [])
        if name == "messages.sendMessage" and "rich_message" in q:
            q = {**q, "message": "rich"}
            del q["rich_message"]
        if self.round % 2 == 0:
            try:
                return self.old(session, q)
            except Refusal as problem:
                self.world.unknown.clear()
                if problem.text != "METHOD_NOT_FAKED":
                    raise
            except (LookupError, ValueError, TypeError, AttributeError):
                pass
        self.person, self.name = person, name
        return self.made(SCHEMA.by_name[name][3], "", 0)

    def one_of(self, kind, depth):
        all_of_them = KINDS.get(kind)
        if not all_of_them:
            raise Refusal(400, "NO_SUCH_KIND")
        all_of_them = [one for one in all_of_them if not any(word in one[0] for word in NEVER)]
        known = [one for one in all_of_them if one[0] == ONLY.get(self.name)] or [one for one in all_of_them if kind == "StarGift" and "Saved" not in self.name and one[0] == "starGift"]
        if known:
            return known[0]
        needed = lambda one: sum(1 for _, kind, flag in one[1] if not flag and kind != "#")
        if depth > 5:
            return min(all_of_them, key=needed)
        full = [one for one in all_of_them if not any(word in one[0] for word in EMPTY)] or all_of_them
        return full[(self.round // 2) % len(full)] if depth else all_of_them[(self.round // 2) % len(all_of_them)]

    def made(self, kind, field, depth):
        world, person = self.world, self.person
        if kind in ("int", "long"):
            return NUMBERS.get(field, 1 if depth else 0)
        if kind == "double":
            return 1.5
        if kind == "string":
            return TEXTS.get(field, "x")
        if kind == "bytes":
            return base64.b64encode(b"x").decode()
        if kind in ("int128", "int256"):
            return base64.b64encode(bytes(16 if kind == "int128" else 32)).decode()
        if kind in ("Bool", "true"):
            return True
        if kind == "Updates":
            return world.wrap(person, [], world.people.values(), [self.room])
        if kind == "User":
            return person.user(person)
        if kind == "Chat":
            return self.room.chat(person)
        if kind == "Peer":
            return [{"_": "peerUser", "user_id": 1002}, {"_": "peerChannel", "channel_id": self.room.id}][self.round // 2 % 2]
        if kind == "Message" and depth > 2:
            return {"_": "message", "id": 1, "peer_id": {"_": "peerUser", "user_id": 1002}, "from_id": {"_": "peerUser", "user_id": 1002}, "date": 1700000000, "message": "x"}
        if kind == "DataJSON":
            return {"_": "dataJSON", "data": "{}"}
        if kind[:7].lower() == "vector<":
            inner = kind[7:-1]
            if inner == "User":
                return [one.user(person) for one in world.people.values()]
            if inner == "Chat":
                return [self.room.chat(person)]
            return [] if depth > 6 else [self.made(inner, field, depth + 1)]
        name, fields = self.one_of(kind, depth)
        fields = [one for one in fields if one[0] != "pending"]
        return {"_": name, **{field: self.made(kind, field, depth + 1) for field, kind, flag in fields if kind != "#" and (not flag or depth < 6 and kind != kind_above(name))}}


def kind_above(name):
    return SCHEMA.by_name[name][3]


DAY = 1900000000
MARKED = [{"type": "bold", "offset": 0, "length": 1}]
KEYS = {"inline_keyboard": [[{"text": "Yes", "callback_data": "yes", "style": "danger"}, {"text": "Site", "url": "https://example.com"}]]}
PRICES = [{"label": "Coffee", "amount": 50}]
STICKER = {"sticker": "{sticker}", "format": "static", "emoji_list": ["😀"], "keywords": ["k"]}
ARTICLE = {"type": "article", "id": "1", "title": "T", "input_message_content": {"message_text": "x"}}
VALUES = {
    "chat_id": -BASE - 501, "from_chat_id": -BASE - 501, "user_id": 1002, "sender_chat_id": -BASE - 502, "bot": 7001, "bot_user_id": 7001, "manager_bot_id": 7001, "linked_chat_id": -BASE - 501, "schedule_date": DAY, "until_date": DAY, "expire_date": DAY,
    "photo": "{photo}", "video": "{video}", "document": "{document}", "audio": "{audio}", "voice": "{voice}", "animation": "{video}", "video_note": "{video}", "sticker": "{sticker}", "old_sticker": "{sticker}", "thumbnail": None, "cover": None, "live_photo": None,
    "entities": MARKED, "caption_entities": MARKED, "explanation_entities": MARKED, "question_entities": MARKED, "description_entities": MARKED, "text_entities": MARKED, "parse_mode": "HTML", "text_parse_mode": "HTML", "question_parse_mode": "HTML", "explanation_parse_mode": "HTML", "description_parse_mode": "HTML",
    "options": ["yes", "no"], "media": [{"type": "photo", "media": "{photo}"}, {"type": "photo", "media": "{photo}"}], "reply_markup": KEYS, "reply_parameters": {"message_id": 1}, "link_preview_options": {"is_disabled": True}, "prices": PRICES, "currency": "XTR", "results": [ARTICLE], "result": ARTICLE,
    "tasks": [{"id": 3, "text": "three"}], "checklist": {"title": "List", "tasks": [{"id": 1, "text": "one"}]}, "rich_message": {"html": "<h1>x</h1><p>y</p>"}, "permissions": {"can_send_messages": True}, "reaction": "👍", "proxy": "socks5://127.0.0.1:1", "scope": {"type": "default"}, "commands": [{"command": "go", "description": "Go"}],
    "price": {"currency": "XTR", "amount": 200}, "amount": "1000000", "stickers": [STICKER], "emojis": ["👍"], "emoji_list": ["😀"], "keywords": ["k"], "language_codes": ["en"], "contacts": [{"phone_number": "+15550001002", "first_name": "Ben"}], "event_types": ["change_title"], "usernames": ["anna_a"], "custom_emoji_ids": ["5"], "sticker_set_ids": ["5"],
    "areas": [{"position": {"x_percentage": 1, "y_percentage": 1, "width_percentage": 5, "height_percentage": 5, "rotation_angle": 0}, "type": {"type": "link", "url": "https://example.com"}}], "content": {"type": "photo", "photo": "{photo}"}, "photos": ["{photo}"], "shipping_options": [{"id": "s", "title": "Ship", "prices": PRICES}], "suggested_tip_amounts": [5, 10],
    "errors": [{"source": "data", "type": "passport", "field_name": "number", "data_hash": "eA==", "message": "wrong"}], "owned_gift_ids": ["1"], "added_gift_ids": ["2"], "removed_gift_ids": ["1"], "attributes": [{"type": "model", "sticker_id": "5"}], "addresses": ["UQaddress"], "message_hashes": ["eA=="], "birthday": {"day": 1, "month": 2, "year": 1990}, "available_reactions": ["👍"],
    "suggested_post_parameters": {"price": {"currency": "XTR", "amount": 5}}, "mask_position": {"point": "eyes", "x_shift": 1.0, "y_shift": 1.0, "scale": 2.0}, "accepted_gift_types": {"unlimited_gifts": True}, "button": {"text": "Open", "start_parameter": "x"}, "menu_button": {"type": "commands"}, "rights": {"can_delete_messages": True}, "credentials": {"data": "{}"}, "option": "Third",
    "url": "https://example.com/x", "link": "https://t.me/x", "invite_link": "https://t.me/+hash1", "phone_number": "+15550001002", "emoji": "👍", "latitude": 52.5, "longitude": 13.4, "type": "regular", "inline_message_id": None, "reply_to_message_id": None, "message_thread_id": None, "query": "find", "username": "some_name1", "vcard": "VC", "web_app_url": "https://example.com/app",
    "day": 1, "month": 2, "year": 1990, "limit": 3, "subscription_period": 2592000, "live_period": 600, "heading": 90, "proximity_alert_radius": 50, "language_code": "en", "to_language_code": "de", "translate_to_language_code": "de", "position": 1, "tag": "tag", "style": "formal", "gift_name": "Gift-1", "session_id": "5", "call_id": "5", "open_period": 60, "close_date": None,
}
SPECIAL = {
    "exportSessionString": {"remove": None}, "editMessageMedia": {"media": {"type": "photo", "media": "{photo}"}}, "setWalletCard": {}, "sendPoll": {"type": "quiz", "correct_option_id": 0}, "setStickerPositionInSet": {"position": 1}, "addStickerToSet": {"sticker": STICKER}, "replaceStickerInSet": {"sticker": STICKER},
}


VALUES |= {
    "action": "typing", "main_profile_tab": "posts", "setting": "last_seen", "privacy": "contacts", "slow_mode_delay": 10, "sticker_format": "static", "format": "static", "option_id": "eA==", "sponsored_message_id": "eA==", "challenge_answer": "eA==", "body": "eA==", "data": "eA==", "data_gasless": "eA==",
    "provider": "wallet", "file_id": "{photo}", "business_connection_id": None, "done_task_ids": [1], "open_task_ids": [2], "message_id": 1, "message_ids": [1, 2], "parts": ["eA=="], "folder_id": 1, "topic_id": 1002, "password": "secret", "old_password": "secret", "new_password": "better", "callback_data": "yes", "receiver_user_id": 1002, "hashtag": None, "order": "price", "platform": "android", "transport": None, "event_types": ["info"],
}
LAST = ("deleteMessage", "deleteMessages", "deleteUserHistory", "deleteChatHistory", "terminateOtherSessions", "transferChatOwnership", "leaveChat", "deleteChat")
SPECIAL |= {
    "getMessageByLink": {"link": "https://t.me/team_room/1"}, "searchPosts": {"offset": None}, "startBot": {"chat_id": 7001}, "sendStory": {"photo": "{photo}", "video": None}, "answerChatJoinRequestQuery": {"result": "approve"}, "editEphemeralMessageMedia": {"media": {"type": "photo", "media": "{photo}"}},
    "readNewsfeed": {"position": {"date": 1700000000, "chat_id": -BASE - 502, "message_id": 3}}, "getNewsfeed": {"position": {"date": 1700000000, "chat_id": -BASE - 502, "message_id": 3}, "offset": None}, "clickButton": {"chat_id": 7001, "text": "Yes", "callback_data": None, "row": None, "column": None},
}
SPECIAL |= {name: {"price": {"currency": "XTR", "amount": 1}} for name in ("buyResaleGift",)}


ALWAYS = {"editMessageText": ["text"]}


def value_of(kinds, name):
    if name in VALUES:
        return VALUES[name]
    if kinds[name] == "str" and (name.endswith(("_id", "_hash", "_key")) or name == "proof"):
        return "5"
    return {"chat": 1002, "chats": [1002], "str": "x", "int": 1, "ints": [1], "float": 1.0, "bool": True}.get(kinds[name], "x")


def params(kinds, method, about, files, with_all):
    needed, loose, others, _ = about
    out = {}
    for name in needed + (loose + others if with_all else ALWAYS.get(method, [])):
        value = SPECIAL.get(method, {}).get(name, value_of(kinds, name))
        if value is None and name in needed:
            value = {"message_thread_id": 1, "inline_message_id": inline_id(), "business_connection_id": "biz1", "hashtag": "cats", "thumbnail": "{photo}"}[name]
        if value is not None:
            out[name] = value
    text = json.dumps(out)
    for name, file in files.items():
        text = text.replace("{" + name + "}", file)
    return json.loads(text)


def inline_id():
    return base64.urlsafe_b64encode(struct.pack("<iqiq", 2, -BASE - 501, 1, 5)).decode().rstrip("=")
