# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from telegram import BASE, Group, Person, Refusal, Room, b64, un64

NO = {"_": "peerNotifySettings"}


class Desk:
    def __init__(self, office):
        self.o, self.w = office, office.w
        self.archived, self.pinned, self.unread, self.notify, self.drafts, self.later = set(), [], set(), {}, {}, {}
        self.next_later, self.online, self.pressed, self.started, self.sender, self.taken = 1, None, [], [], {}, {"taken_name"}
        self.rounds, self.said, self.deleted = {}, [], []

    def schedule(self, person, q):
        w, name = self.w, q["_"]
        thing = w.find(q.get("to_peer") or q["peer"], person)
        if name == "messages.forwardMessages":
            source, box = self.o.box(person, q["from_peer"])
            parts = [({k: v for k, v in self.o.message(source, box, n).items() if k in ("message", "media", "entities")}, r) for n, r in zip(q["id"], q["random_id"])]
        elif name == "messages.sendMultiMedia":
            parts = [({"message": p["message"], "media": w.media(person, p["media"]), "grouped_id": 5}, p["random_id"]) for p in q["multi_media"]]
        else:
            more = {"media": w.media(person, q["media"])} if "media" in q else {}
            parts = [({"message": q.get("message", "from a bot"), **more, **{k: q[k] for k in ("entities",) if k in q}}, q["random_id"])]
        updates = []
        for part, number in parts:
            m = {"_": "message", "id": self.next_later, "out": True, "from_scheduled": True, "peer_id": self.o.peer(thing), "from_id": self.o.peer(person), "date": q["schedule_date"], **part}
            self.next_later += 1
            self.later.setdefault((person.id, thing.id), []).append(m)
            updates += [{"_": "updateMessageID", "random_id": number, "id": m["id"]}, {"_": "updateNewScheduledMessage", "message": m}]
        return w.wrap(person, updates, w.people.values(), [thing] if not isinstance(thing, Person) else [])

    def wanted(self, person, q):
        all, found = self.later.get((person.id, self.w.find(q["peer"], person).id), []), []
        for n in q["id"]:
            m = next((m for m in all if m["id"] == n), None)
            if not m:
                raise Refusal(400, "MESSAGE_ID_INVALID")
            found.append(m)
        return all, found

    def some(self, person, messages, **more):
        w = self.w
        return {"_": "messages.messages", "messages": messages, "topics": [], "chats": [r.chat(person) for r in w.rooms.values()], "users": [p.user(person) for p in w.people.values()], **more}

    def affected(self, person, q, rounds=2):
        done = self.rounds[q["_"]] = self.rounds.get(q["_"], 0) + 1
        return {"_": "messages.affectedHistory", "pts": person.pts, "pts_count": 0, "offset": max(0, rounds - done)}

    def switch(self, place, thing, on):
        (place.add if on else place.discard)(thing.id)
        return True

    def answer(self, session, person, q):
        w, name = self.w, q["_"]
        look = lambda field="peer": w.find(q[field], person)
        inner = lambda: w.find(q["peer"]["peer"], person)
        if name == "contacts.resolvePhone":
            who = next((p for p in w.people.values() if p.phone == q["phone"]), None)
            if not who:
                raise Refusal(400, "PHONE_NOT_OCCUPIED")
            return {"_": "contacts.resolvedPeer", "peer": self.o.peer(who), "chats": [], "users": [who.user(person)]}
        if name == "messages.getChats":
            if any(n not in w.groups for n in q["id"]):
                raise Refusal(400, "CHAT_ID_INVALID")
            return {"_": "messages.chats", "chats": [w.groups[n].chat(person) for n in q["id"]]}
        if name == "channels.exportMessageLink":
            room = look("channel")
            return {"_": "exportedMessageLink", "link": f"https://t.me/{room.username or 'c/' + str(room.id)}/{q['id']}" + ("?thread=1" if q.get("thread") else ""), "html": ""}
        if name == "messages.getDiscussionMessage":
            room = look()
            if room.id not in self.said_in():
                raise Refusal(400, "MSG_ID_INVALID")
            other, number = self.said_in()[room.id]
            return {"_": "messages.discussionMessage", "messages": [self.o.message(other, other, number)], "unread_count": 0, "chats": [other.chat(person)], "users": [p.user(person) for p in w.people.values()]}
        if name == "messages.getMessageReactionsList":
            thing, box, m = self.o.need(person, q["peer"], q["id"])
            rows = [{"_": "messagePeerReaction", "peer_id": self.o.peer(p), "date": 5 + i, "reaction": {"_": "reactionEmoji", "emoticon": "🔥"}, **({"big": True} if i else {})} for i, p in enumerate(w.members(thing))]
            at = int(q.get("offset", "0"))
            page = rows[at:at + q["limit"]]
            return {"_": "messages.messageReactionsList", "count": len(rows), "reactions": page, "chats": [], "users": [p.user(person) for p in w.people.values()], **({"next_offset": str(at + len(page))} if at + len(page) < len(rows) else {})}
        if name == "messages.getMessageReadParticipants":
            thing, box, m = self.o.need(person, q["peer"], q["msg_id"])
            return [{"_": "readParticipantDate", "user_id": p.id, "date": 9} for p in w.members(thing) if p is not person]
        if name == "messages.translateText":
            texts = q.get("text") or [{"text": self.o.need(person, q["peer"], n)[2]["message"], "entities": []} for n in q["id"]]
            return {"_": "messages.translateResult", "result": [{"_": "textWithEntities", "text": f"{q['to_lang']}: {t['text']}", "entities": t["entities"]} for t in texts]}
        if name == "channels.getSendAs":
            if getattr(look(), "broadcast", False):
                raise Refusal(400, "PEER_ID_INVALID")
            news = [r for r in w.rooms.values() if r.broadcast]
            return {"_": "channels.sendAsPeers", "peers": [{"_": "sendAsPeer", "peer": self.o.peer(person)}, *({"_": "sendAsPeer", "peer": self.o.peer(r), "premium_required": True} for r in news)], "chats": [r.chat(person) for r in news], "users": [person.user(person)]}
        if name == "messages.saveDefaultSendAs":
            self.sender[look().id] = look("send_as").id
            return True
        if name in ("account.checkUsername", "channels.checkUsername"):
            if q["username"] == "telegram":
                raise Refusal(400, "USERNAME_INVALID")
            if q["username"] == "for_sale":
                raise Refusal(400, "USERNAME_PURCHASE_AVAILABLE")
            return q["username"] not in self.taken
        if name == "channels.updateUsername":
            room = look("channel")
            if q["username"] in ("telegram", "ben_b"):
                raise Refusal(400, "USERNAME_INVALID" if q["username"] == "telegram" else "USERNAME_OCCUPIED")
            if room.username == q["username"]:
                raise Refusal(400, "USERNAME_NOT_MODIFIED")
            room.username = q["username"]
            return True
        if name == "messages.getScheduledHistory":
            return self.some(person, self.later.get((person.id, look().id), []))
        if name == "messages.getScheduledMessages":
            return self.some(person, [m for m in self.later.get((person.id, look().id), []) if m["id"] in q["id"]])
        if name == "messages.deleteScheduledMessages":
            all, found = self.wanted(person, q)
            [all.remove(m) for m in found]
            return w.wrap(person, [{"_": "updateDeleteScheduledMessages", "peer": self.o.peer(look()), "messages": q["id"]}])
        if name == "messages.sendScheduledMessages":
            all, found = self.wanted(person, q)
            updates = [{"_": "updateDeleteScheduledMessages", "peer": self.o.peer(look()), "messages": q["id"]}]
            for m in found:
                all.remove(m)
                updates.append(self.say(session, person, look(), m["message"], **{k: m[k] for k in ("media", "entities") if k in m}))
            return w.wrap(person, updates, w.people.values(), w.rooms.values())
        if name == "folders.editPeerFolders":
            for row in q["folder_peers"]:
                self.switch(self.archived, w.find(row["peer"], person), row["folder_id"] == 1)
            return w.wrap(person, [])
        if name == "messages.toggleDialogPin":
            thing = inner()
            if q.get("pinned") and len(self.pinned) >= 1 and thing.id not in self.pinned:
                raise Refusal(400, "PINNED_DIALOGS_TOO_MUCH")
            self.pinned = [i for i in self.pinned if i != thing.id] + ([thing.id] if q.get("pinned") else [])
            return True
        if name == "messages.markDialogUnread":
            return self.switch(self.unread, inner(), q.get("unread", False))
        if name == "account.getNotifySettings":
            return self.notify.get(inner().id, NO)
        if name == "account.updateNotifySettings":
            given = q["settings"]
            if any(k in given for k in ("sound", "stories_sound")):
                given = {**{k: v for k, v in given.items() if k != "sound"}, "other_sound": given["sound"]}
            self.notify[inner().id] = {**given, "_": "peerNotifySettings"}
            return True
        if name in ("messages.readMentions", "messages.readReactions"):
            look()
            return self.affected(person, q)
        if name == "messages.saveDraft":
            self.drafts[look().id] = q
            return True
        if name == "messages.deleteHistory":
            self.deleted.append((look().id, q.get("revoke", False), q.get("just_clear", False), q["max_id"]))
            return self.affected(person, q, 3)
        if name == "channels.deleteHistory":
            self.deleted.append((look("channel").id, q.get("for_everyone", False), None, q["max_id"]))
            return w.wrap(person, [])
        if name == "channels.deleteChannel":
            room = look("channel")
            self.o.boss(room, person)
            [p.rooms.discard(room.id) for p in w.people.values()]
            w.rooms.pop(room.id)
            return w.wrap(person, [{"_": "updateChannel", "channel_id": room.id}])
        if name == "messages.deleteChat":
            w.groups.pop(q["chat_id"])
            return True
        if name == "channels.toggleSlowMode":
            if q["seconds"] not in (0, 5, 10, 30, 60, 300, 900, 3600):
                raise Refusal(400, "SECONDS_INVALID")
            room = look("channel")
            full = self.o.look.setdefault(("full", room.id), {})
            if full.get("slowmode_seconds", 0) == q["seconds"]:
                raise Refusal(400, "CHAT_NOT_MODIFIED")
            full["slowmode_seconds"] = q["seconds"]
            return w.wrap(person, [], [], [room])
        if name == "messages.toggleNoForwards":
            thing = look()
            thing.more["noforwards"] = q["enabled"]
            return w.wrap(person, [], [], [thing])
        if name == "messages.setHistoryTTL":
            self.o.look.setdefault(("full", look().id), {})["ttl_period"] = q["period"]
            return w.wrap(person, [])
        if name == "messages.startBot":
            bot = look("bot")
            if not bot.more.get("bot"):
                raise Refusal(400, "BOT_INVALID")
            if not q["start_param"]:
                raise Refusal(400, "START_PARAM_EMPTY")
            self.started.append(q["start_param"])
            return self.sent(session, person, bot, q, "/start")
        if name == "messages.getBotCallbackAnswer":
            self.pressed.append(un64(q["data"]) if "data" in q else "game")
            if self.pressed[-1] == b"sleep":
                raise Refusal(400, "BOT_RESPONSE_TIMEOUT")
            more = {"url": "https://game.example"} if "data" not in q else {"message": "Thanks", "alert": True}
            return {"_": "messages.botCallbackAnswer", "cache_time": 0, **more}
        if name == "messages.getInlineBotResults":
            bot = look("bot")
            if not bot.more.get("bot"):
                raise Refusal(400, "BOT_INLINE_DISABLED")
            rows = [{"_": "botInlineResult", "id": f"r{i}", "type": "article", "title": f"{q['query']} {i}", "url": "https://x.example", "send_message": {"_": "botInlineMessageText", "message": f"text {i}"}} for i in range(2)]
            return {"_": "messages.botResults", "query_id": 2 ** 60 + 1, "results": rows, "cache_time": 0, "users": [bot.user(person)], **({"next_offset": "2"} if not q["offset"] else {})}
        if name == "messages.sendInlineBotResult":
            if q["query_id"] != 2 ** 60 + 1:
                raise Refusal(400, "QUERY_ID_INVALID")
            self.said.append(q)
            return self.sent(session, person, look(), q, f"text of {q['id']}", via_bot_id=1500)
        return None

    def said_in(self):
        return getattr(self.w, "discussed", {})

    def say(self, session, person, to, text, **more):
        w = self.w
        if isinstance(to, Room):
            _, update = w.post(to, person, text, but=session, **more)
            return dict(update, message=dict(update["message"], out=True))
        if isinstance(to, Group):
            return w.in_group(to, person, text, session, **more)
        pair = w.private(person, to, text, **more)
        for owner, _, new in pair:
            w.push(owner, w.wrap(owner, [new], [person, to]), session)
        return pair[0][2]

    def sent(self, session, person, to, q, text, **more):
        update = self.say(session, person, to, text, **more)
        return self.w.wrap(person, [{"_": "updateMessageID", "random_id": q["random_id"], "id": update["message"]["id"]}, update], self.w.people.values(), [t for t in [to] if isinstance(t, Room)])
