# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from telegram import Group, Person, Refusal, Room, b64, un64

NEW = {"inputMessageReplyTo", "inputMessagePinned"}
GONE = {"_": "messageMediaEmpty"}


class Counter:
    def __init__(self, world):
        self.w, world.counter = world, self
        self.next, self.answers, self.results, self.asked, self.commands, self.inline, self.invoices, self.paid, self.qts = 9000, {}, {}, {}, {}, {}, {}, {}, {}
        self.menu = None

    def number(self):
        self.next += 1
        return self.next

    def tell(self, person, *updates):
        self.w.push(person, self.w.wrap(person, updates, self.w.people.values(), [*self.w.rooms.values(), *self.w.groups.values()]))

    def count(self, person, **update):
        self.qts[person.id] = self.qts.get(person.id, 0) + 1
        self.tell(person, {**update, "date": int(self.w.time()), "qts": self.qts[person.id]})

    def extra(self, person, to, q):
        out = {}
        if "reply_markup" in q:
            out["reply_markup"] = q["reply_markup"]
        reply = q.get("reply_to", {})
        if reply.get("reply_to_msg_id"):
            out["reply_to"] = {"_": "messageReplyHeader", "reply_to_msg_id": reply["reply_to_msg_id"]}
            if reply.get("quote_text"):
                out["reply_to"].update(quote=True, quote_text=reply["quote_text"])
        return out

    def press(self, user, bot, number, data, to=None):
        query = self.number()
        about = {"query_id": query, "user_id": user.id, "chat_instance": 77, "data": b64(data)}
        if isinstance(number, dict):
            self.tell(bot, {"_": "updateInlineBotCallbackQuery", "msg_id": number, **about})
        else:
            self.tell(bot, {"_": "updateBotCallbackQuery", "peer": self.w.office.peer(to or user), "msg_id": number, **about})
        return query

    def ask(self, user, bot, text, offset=""):
        query = self.number()
        self.asked[query] = (user, bot, text)
        self.tell(bot, {"_": "updateBotInlineQuery", "query_id": query, "user_id": user.id, "query": text, "offset": offset, "peer_type": {"_": "inlineQueryPeerTypeMegagroup"}})
        return query

    def choose(self, query, name, room):
        user, bot, text = self.asked[query]
        result = next(r for r in self.results[query]["results"] if r["id"] == name)
        said = result["send_message"]
        more = {n: said[n] for n in ("entities", "reply_markup") if n in said}
        number, _ = self.w.post(room, user, said["message"], via_bot_id=bot.id, **more)
        where = {"_": "inputBotInlineMessageID64", "dc_id": 2, "owner_id": -10 ** 12 - room.id, "id": number, "access_hash": 5}
        self.tell(bot, {"_": "updateBotInlineSend", "user_id": user.id, "query": text, "id": name, "msg_id": where})
        return where

    def pay(self, user, bot, number):
        invoice = self.invoices[bot.id, number]
        query = self.number()
        self.paid[query] = (user, bot, invoice)
        self.tell(bot, {"_": "updateBotPrecheckoutQuery", "query_id": query, "user_id": user.id, "payload": invoice["payload"], "currency": invoice["invoice"]["currency"], "total_amount": sum(p["amount"] for p in invoice["invoice"]["prices"])})
        return query

    def service(self, user, bot, action):
        for owner, m, update in self.w.private(user, bot, ""):
            m.pop("message")
            m.update({"_": "messageService", "action": action})
            self.w.push(owner, self.w.wrap(owner, [update], [user, bot]))

    def seat(self, room, person, by, new, old=None):
        before = old if old is not None else self.w.office.seat(room, person)
        room_seat = {"_": new, "user_id": person.id, "date": 5}
        if new == "channelParticipantAdmin":
            room_seat.update(promoted_by=by.id, admin_rights={"_": "chatAdminRights", "delete_messages": True, "other": True}, can_edit=True)
        if new == "channelParticipantBanned":
            room_seat = {"_": new, "left": True, "peer": self.w.office.peer(person), "kicked_by": by.id, "date": 5, "banned_rights": {"_": "chatBannedRights", "view_messages": True, "until_date": 0}}
            person.rooms.discard(room.id)
        else:
            person.rooms.add(room.id)
        self.w.office.staff[room.id, person.id] = room_seat
        for one in self.w.members(room) + ([person] if new == "channelParticipantBanned" else []):
            if one.token:
                self.count(one, _="updateChannelParticipant", channel_id=room.id, actor_id=by.id, user_id=person.id, **({"prev_participant": before} if before else {}), new_participant=room_seat)

    def answer(self, session, person, q):
        w, name = self.w, q["_"]
        if name in ("messages.getMessages", "channels.getMessages") and any(i["_"] in NEW for i in q["id"]):
            place = w.find(q["channel"], person) if "channel" in q else person
            known = {u["message"]["id"]: u["message"] for u in place.log if "message" in u}
            ids = [known.get(i["id"], {}).get("reply_to", {}).get("reply_to_msg_id", 0) if i["_"] == "inputMessageReplyTo" else max((n for n, m in known.items() if m.get("pinned")), default=0) for i in q["id"]]
            return w.messages(person, {**q, "id": [{"_": "inputMessageID", "id": n} for n in ids]})
        if name == "messages.setBotCallbackAnswer":
            self.answers[q["query_id"]] = q
            return True
        if name == "messages.setInlineBotResults":
            if q["query_id"] not in self.asked:
                raise Refusal(400, "QUERY_ID_INVALID")
            self.results[q["query_id"]] = q
            return True
        if name == "messages.editInlineBotMessage":
            key = (q["id"].get("owner_id"), q["id"]["id"])
            if self.inline.get(key) == {**q, "_": ""}:
                raise Refusal(400, "MESSAGE_NOT_MODIFIED")
            self.inline[key] = {**q, "_": ""}
            return True
        if name == "messages.setBotPrecheckoutResults":
            if q["query_id"] not in self.paid:
                raise Refusal(400, "QUERY_ID_INVALID")
            user, bot, invoice = self.paid[q["query_id"]]
            self.answers[q["query_id"]] = q
            if q.get("success"):
                total = sum(p["amount"] for p in invoice["invoice"]["prices"])
                self.service(user, bot, {"_": "messageActionPaymentSentMe", "currency": invoice["invoice"]["currency"], "total_amount": total, "payload": invoice["payload"], "charge": {"_": "paymentCharge", "id": "charge-1", "provider_charge_id": "provider-1"}})
            return True
        if name in ("bots.setBotCommands", "bots.resetBotCommands"):
            self.commands[q["scope"]["_"], q["lang_code"]] = q.get("commands", [])
            return True
        if name == "bots.getBotCommands":
            return self.commands.get((q["scope"]["_"], q["lang_code"]), [])
        if name == "bots.setBotMenuButton":
            self.menu = q["button"]
            return True
        if name == "bots.getBotMenuButton":
            return self.menu or {"_": "botMenuButtonDefault"}
        return None

    def media(self, person, q):
        if q["_"] != "inputMediaInvoice":
            return None
        total = sum(p["amount"] for p in q["invoice"]["prices"])
        self.invoices[person.id, person.next_id] = q
        return {"_": "messageMediaInvoice", "title": q["title"], "description": q["description"], "currency": q["invoice"]["currency"], "total_amount": total, "start_param": q.get("start_param", "")}
