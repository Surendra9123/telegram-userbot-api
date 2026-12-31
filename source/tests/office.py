# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import re, time
from desk import Desk
from telegram import BASE, Group, Person, Refusal, Room, Shown, b64, un64

EVER = 2 ** 31 - 1
NO = {"_": "peerNotifySettings"}


def words(text):
    return {"_": "textWithEntities", "text": text, "entities": []}


class Office:
    def __init__(self, world):
        self.w = world
        self.pins, self.staff, self.links, self.asking, self.gone, self.reacted = {}, {}, {}, {}, set(), {}
        self.emptied = []
        self.topics, self.photos, self.sets, self.next_poll, self.friends, self.blocked, self.typed, self.about, self.seen_up_to = {}, {}, {}, 7000, set(), set(), [], {}, {}
        self.lag = 0
        self.polls, self.default, self.unpin_rounds, self.look = {}, {}, 0, {}
        self.desk = Desk(self)

    def box(self, person, peer):
        thing = self.w.find(peer, person)
        return thing, (thing if isinstance(thing, Room) else person)

    def peer(self, thing):
        kind, name = {Room: ("peerChannel", "channel_id"), Group: ("peerChat", "chat_id"), Person: ("peerUser", "user_id")}[type(thing)]
        return {"_": kind, name: thing.id}

    def message(self, thing, box, number):
        if (id(box), number) in self.gone:
            return None
        found = [u["message"] for u in box.log if "message" in u and u["message"]["id"] == number]
        return found[-1] if found and found[-1]["peer_id"] == self.peer(thing) else None

    def need(self, person, peer, number):
        thing, box = self.box(person, peer)
        m = self.message(thing, box, number)
        if not m:
            raise Refusal(400, "MESSAGE_ID_INVALID")
        return thing, box, m

    def tell(self, session, person, thing, box, update, users=()):
        if isinstance(thing, Room):
            self.w.tell_room(thing, update, person, session)
        else:
            self.w.push(person, self.w.wrap(person, [update], [person, *users], []), session)
        return self.w.wrap(person, [update], [person, *users, *([thing] if isinstance(thing, Person) else [])], [] if isinstance(thing, Person) else [thing])

    def boss(self, thing, person):
        rank = self.staff.get((thing.id, person.id), {}).get("_", "")
        if isinstance(thing, Room) and not ("Admin" in rank or "Creator" in rank):
            raise Refusal(400, "CHAT_ADMIN_REQUIRED")

    def seat(self, room, person):
        if (room.id, person.id) in self.staff:
            return self.staff[room.id, person.id]
        return {"_": "channelParticipant", "user_id": person.id, "date": 5} if room.id in person.rooms else None

    def others(self, person, seats):
        named = dict.fromkeys(s[n] for s in seats for n in ("promoted_by", "kicked_by", "inviter_id") if n in s)
        return [self.w.people[n].user(person) for n in named if n in self.w.people]

    def media(self, person, q):
        kind = q["_"]
        geo = lambda p: {"_": "geoPoint", "long": p["long"], "lat": p["lat"], "access_hash": 0, **({"accuracy_radius": p["accuracy_radius"]} if "accuracy_radius" in p else {})}
        if kind == "inputMediaGeoPoint":
            return {"_": "messageMediaGeo", "geo": geo(q["geo_point"])}
        if kind == "inputMediaGeoLive":
            if q.get("stopped"):
                return {"_": "messageMediaGeo", "geo": {"_": "geoPoint", "long": 0.0, "lat": 0.0, "access_hash": 0}}
            return {"_": "messageMediaGeoLive", "geo": geo(q["geo_point"]), "period": q.get("period", 60), **{n: q[n] for n in ("heading", "proximity_notification_radius") if n in q}}
        if kind == "inputMediaVenue":
            return {"_": "messageMediaVenue", "geo": geo(q["geo_point"]), **{n: q[n] for n in ("title", "address", "provider", "venue_id", "venue_type")}}
        if kind == "inputMediaContact":
            return {"_": "messageMediaContact", "user_id": 0, **{n: q[n] for n in ("phone_number", "first_name", "last_name", "vcard")}}
        if kind == "inputMediaDice":
            return {"_": "messageMediaDice", "value": 4, "emoticon": q["emoticon"]}
        if kind == "inputMediaTodo":
            return {"_": "messageMediaToDo", "todo": q["todo"]}
        if kind == "inputMediaWebPage":
            return {"_": "messageMediaWebPage", "manual": True, "webpage": {"_": "webPage", "id": 9, "url": q["url"], "display_url": q["url"], "hash": 0}, **{n: True for n in ("force_small_media", "force_large_media") if q.get(n)}}
        if kind == "inputMediaPaidMedia":
            return {"_": "messageMediaPaidMedia", "stars_amount": q["stars_amount"], "extended_media": [{"_": "messageExtendedMedia", "media": self.w.media(person, m)} for m in q["extended_media"]]}
        if kind == "inputMediaPoll":
            self.next_poll += 1
            answers = [{"_": "pollAnswer", "text": a["text"], "option": b64(str(i).encode())} for i, a in enumerate(q["poll"]["answers"])]
            poll = {**q["poll"], "id": self.next_poll, "answers": answers}
            self.polls[self.next_poll] = q
            return {"_": "messageMediaPoll", "poll": poll, "results": {"_": "pollResults"}}
        raise Refusal(400, "MEDIA_INVALID")

    def link(self, q, admin):
        out = {"_": "chatInviteExported", "link": f"https://t.me/+hash{len(self.links) + 1}", "admin_id": admin.id, "date": 9}
        for name in ("expire_date", "usage_limit", "title", "request_needed", "subscription_pricing"):
            if q.get(name):
                out[name] = q[name]
        if q.get("legacy_revoke_permanent"):
            out["permanent"] = True
        return out

    def answer(self, session, person, q):
        w, name = self.w, q["_"]
        now = int(w.time())
        if name == "messages.editMessage":
            thing, box, old = self.need(person, q["peer"], q["id"])
            if old.get("from_id", {"user_id": person.id}).get("user_id") != person.id:
                raise Refusal(403, "MESSAGE_AUTHOR_REQUIRED")
            new = {k: v for k, v in old.items() if k not in ("entities", "invert_media")}
            media = q.get("media")
            if media and media["_"] == "inputMediaPoll" and media["poll"].get("closed") and not media["poll"]["answers"]:
                poll = {**old["media"]["poll"], "closed": True}
                if old["media"]["poll"].get("closed"):
                    raise Refusal(400, "MESSAGE_NOT_MODIFIED")
                new["media"] = {**old["media"], "poll": poll}
                box.log.append({"_": "updateEditChannelMessage", "message": new, "pts": box.pts, "pts_count": 0})
                return w.wrap(person, [{"_": "updateMessagePoll", "poll_id": poll["id"], "poll": poll, "results": old["media"]["results"]}], [person], [])
            if media:
                new["media"] = w.media(person, media)
            if "message" in q:
                new["message"] = q["message"]
            for field in ("entities", "invert_media"):
                if q.get(field):
                    new[field] = w.marks(person, q[field]) if field == "entities" else q[field]
            if w.counter and old.get("reply_markup") != q.get("reply_markup"):
                new.pop("reply_markup", None)
                new.update({n: q[n] for n in ("reply_markup",) if n in q})
            if new == old and not media:
                raise Refusal(400, "MESSAGE_NOT_MODIFIED")
            new["edit_date"] = now
            kind = "updateEditChannelMessage" if isinstance(thing, Room) else "updateEditMessage"
            return self.tell(session, person, thing, box, w.record(box, {"_": kind, "message": new}))
        if name == "messages.deleteMessages":
            real = [n for n in q["id"] if (id(person), n) not in self.gone and n < person.next_id]
            self.gone |= {(id(person), n) for n in real}
            self.look["revoke"] = q.get("revoke", False)
            if real:
                w.push(person, w.wrap(person, [w.record(person, {"_": "updateDeleteMessages", "messages": real}, len(real))]), session)
            return {"_": "messages.affectedMessages", "pts": person.pts, "pts_count": len(real)}
        if name == "channels.deleteMessages":
            room = w.find(q["channel"], person)
            real = [n for n in q["id"] if (id(room), n) not in self.gone and n < room.next_id]
            self.gone |= {(id(room), n) for n in real}
            if real:
                update = w.record(room, {"_": "updateDeleteChannelMessages", "channel_id": room.id, "messages": real}, len(real))
                w.tell_room(room, update, None, session)
            return {"_": "messages.affectedMessages", "pts": room.pts, "pts_count": len(real)}
        if name == "messages.forwardMessages":
            source, box = self.box(person, q["from_peer"])
            to = w.find(q["to_peer"], person)
            old = [self.message(source, box, n) for n in q["id"]]
            if None in old or any(m["_"] == "messageService" for m in old):
                raise Refusal(400, "MESSAGE_ID_INVALID")
            if any(m.get("noforwards") for m in old):
                raise Refusal(400, "CHAT_FORWARDS_RESTRICTED")
            if q.get("reply_to", {}).get("reply_to_msg_id") == 404:
                raise Refusal(400, "REPLY_MESSAGE_ID_INVALID")
            updates = []
            for m, number in zip(old, q["random_id"]):
                more = {k: m[k] for k in ("media", "entities", "grouped_id") if k in m}
                if not q.get("drop_author"):
                    origin = {"from_id": m["peer_id"], "channel_post": m["id"]} if m.get("post") else {"from_id": m["from_id"]}
                    more["fwd_from"] = {"_": "messageFwdHeader", "date": m["date"], **origin}
                text = "" if q.get("drop_media_captions") and "media" in m else m["message"]
                if isinstance(to, Room):
                    number_there, update = w.post(to, person, text, but=session, **more)
                    update = dict(update, message=dict(update["message"], out=True))
                elif isinstance(to, Group):
                    update = w.in_group(to, person, text, session, **more)
                else:
                    pair = w.private(person, to, text, **more)
                    for owner, _, new in pair:
                        w.push(owner, w.wrap(owner, [new], [person, to]), session)
                    update = pair[0][2]
                updates += [{"_": "updateMessageID", "random_id": number, "id": update["message"]["id"]}, update]
            self.look["forward"] = q
            return w.wrap(person, updates, w.people.values(), [t for t in (to, source) if not isinstance(t, Person)])
        if name == "messages.updatePinnedMessage":
            thing, box, m = self.need(person, q["peer"], q["id"])
            self.look["pin"] = q
            pins = self.pins.setdefault(id(thing), [])
            if q.get("unpin", False) == (q["id"] not in pins):
                raise Refusal(400, "CHAT_NOT_MODIFIED")
            pins.remove(q["id"]) if q.get("unpin") else pins.append(q["id"])
            return w.wrap(person, [])
        if name == "messages.unpinAllMessages":
            thing, box = self.box(person, q["peer"])
            self.look["unpin all"] = q
            pins = self.pins.setdefault(id(thing), [])
            pins[:] = pins[1:]
            return {"_": "messages.affectedHistory", "pts": box.pts, "pts_count": 0, "offset": len(pins)}
        if name == "messages.sendReaction":
            thing, box, m = self.need(person, q["peer"], q["msg_id"])
            key = (id(box), q["msg_id"], person.id)
            if self.reacted.get(key, []) == q.get("reaction", []):
                raise Refusal(400, "MESSAGE_NOT_MODIFIED")
            self.reacted[key] = q.get("reaction", [])
            mine = [{"_": "reactionCount", "chosen_order": i, "reaction": r, "count": 1} for i, r in enumerate(q.get("reaction", []))]
            m["reactions"] = {"_": "messageReactions", "results": mine}
            return w.wrap(person, [{"_": "updateMessageReactions", "peer": m["peer_id"], "msg_id": m["id"], "reactions": m["reactions"]}])
        if name in ("messages.deleteParticipantReaction", "messages.deleteParticipantReactions"):
            self.look[name] = w.find(q["participant"], person).id
            return True if name.endswith("s") else w.wrap(person, [])
        if name == "messages.setTyping":
            w.find(q["peer"], person)
            self.typed.append(q)
            return True
        if name == "messages.sendVote":
            thing, box, m = self.need(person, q["peer"], q["msg_id"])
            rows = [{"_": "pollAnswerVoters", "option": a["option"], "voters": int(a["option"] in q["options"]), "recent_voters": [], **({"chosen": True} if a["option"] in q["options"] else {})} for a in m["media"]["poll"]["answers"]]
            m["media"]["results"] = {"_": "pollResults", "results": rows, "total_voters": 1}
            return w.wrap(person, [{"_": "updateMessagePoll", "poll_id": m["media"]["poll"]["id"], "poll": m["media"]["poll"], "results": m["media"]["results"]}])
        if name == "channels.getChannels":
            is_guess = lambda one: person.token and one["_"] == "inputChannel" and not one["access_hash"] and one["channel_id"] in person.rooms
            return {"_": "messages.chats", "chats": [(w.rooms[one["channel_id"]] if is_guess(one) else w.find(one, person)).chat(person) for one in q["id"]]}
        if name in ("channels.getFullChannel", "messages.getFullChat"):
            thing = w.find(q["channel"], person) if "channel" in q else w.groups[q["chat_id"]]
            pin = self.pins.get(id(thing), [])[-1:]
            more = {**({"pinned_msg_id": pin[0]} if pin else {}), **self.look.get(("full", thing.id), {})}
            about = self.about.get(thing.id, "")
            if isinstance(thing, Room):
                counters = {"read_inbox_max_id": 0, "read_outbox_max_id": 0, "unread_count": 0}
                full = {"_": "channelFull", "id": thing.id, "about": about, "participants_count": len(w.members(thing)), **counters, "chat_photo": {"_": "photoEmpty", "id": 0}, "notify_settings": NO, "bot_info": [], "pts": thing.pts, **more}
            else:
                kind = lambda i, p: {"_": "chatParticipantCreator", "user_id": p.id} if i == 0 else {"_": "chatParticipantAdmin" if (thing.id, p.id) in self.staff else "chatParticipant", "user_id": p.id, "inviter_id": thing.members[0].id, "date": 3}
                full = {"_": "chatFull", "id": thing.id, "about": about, "notify_settings": NO, "participants": {"_": "chatParticipants", "chat_id": thing.id, "version": 1, "participants": [kind(i, p) for i, p in enumerate(thing.members)]}, **more}
            return {"_": "messages.chatFull", "full_chat": full, "chats": [thing.chat(person)], "users": [p.user(person) for p in w.people.values()]}
        if name == "users.getFullUser":
            user = w.find(q["id"], person)
            full = {"_": "userFull", "id": user.id, "settings": {"_": "peerSettings"}, "notify_settings": NO, "common_chats_count": 2, "about": self.about.get(user.id, ""), **self.look.get(("full", user.id), {})}
            return {"_": "users.userFull", "full_user": full, "chats": [], "users": [user.user(person)]}
        if name == "channels.getParticipant":
            room, who = w.find(q["channel"], person), w.find(q["participant"], person)
            seat = self.seat(room, who)
            if not seat:
                raise Refusal(400, "USER_NOT_PARTICIPANT")
            return {"_": "channels.channelParticipant", "participant": seat, "chats": [], "users": [who.user(person), *self.others(person, [seat])]}
        if name == "channels.getParticipants":
            room, kind = w.find(q["channel"], person), q["filter"]["_"]
            seats = [(p, self.seat(room, p)) for p in w.people.values()]
            fits = {"channelParticipantsRecent": lambda p, s: "Banned" not in s["_"], "channelParticipantsAdmins": lambda p, s: "Admin" in s["_"] or "Creator" in s["_"],
                    "channelParticipantsSearch": lambda p, s: q["filter"].get("q", "").lower() in p.name.lower(), "channelParticipantsKicked": lambda p, s: s.get("banned_rights", {}).get("view_messages"),
                    "channelParticipantsBanned": lambda p, s: "Banned" in s["_"] and not s["banned_rights"].get("view_messages")}[kind]
            found = [(p, s) for p, s in seats if s and fits(p, s)]
            page = found[q["offset"]:q["offset"] + q["limit"]]
            return {"_": "channels.channelParticipants", "count": len(found), "participants": [s for _, s in page], "chats": [], "users": [p.user(person) for p, _ in page] + self.others(person, [s for _, s in page])}
        if name == "channels.editBanned":
            room, who, rights = w.find(q["channel"], person), w.find(q["participant"], person), q["banned_rights"]
            self.boss(room, person)
            if "Creator" in self.staff.get((room.id, who.id), {}).get("_", ""):
                raise Refusal(400, "USER_ADMIN_INVALID")
            inside = isinstance(who, Person) and room.id in who.rooms
            on = {k: v for k, v in rights.items() if v and k not in ("_", "until_date")}
            if on:
                if on.get("view_messages") and isinstance(who, Person):
                    who.rooms.discard(room.id)
                    inside = False
                self.staff[room.id, who.id] = {"_": "channelParticipantBanned", "peer": self.peer(who), "kicked_by": person.id, "date": now, "banned_rights": {**rights, "until_date": rights["until_date"] or EVER}, **({} if inside else {"left": True})}
            else:
                self.staff.pop((room.id, who.id), None)
            return w.wrap(person, [{"_": "updateChannel", "channel_id": room.id}], [], [room])
        if name == "channels.editAdmin":
            room, who = w.find(q["channel"], person), w.find(q["user_id"], person)
            self.boss(room, person)
            on = {k: v for k, v in q["admin_rights"].items() if v and k != "_"}
            old = self.staff.pop((room.id, who.id), {})
            if on:
                rank = q.get("rank", old.get("rank"))
                self.staff[room.id, who.id] = {"_": "channelParticipantAdmin", "can_edit": True, "user_id": who.id, "promoted_by": person.id, "date": now, "admin_rights": q["admin_rights"], **({"rank": rank} if rank else {})}
            return w.wrap(person, [{"_": "updateChannel", "channel_id": room.id}], [], [room])
        if name == "messages.editChatAdmin":
            key = (q["chat_id"], w.find(q["user_id"], person).id)
            self.staff.pop(key, None)
            if q["is_admin"]:
                self.staff[key] = {}
            return True
        if name == "messages.editChatParticipantRank":
            self.look["rank"] = (w.find(q["participant"], person).id, q["rank"])
            return w.wrap(person, [])
        if name == "channels.deleteParticipantHistory":
            self.unpin_rounds += 1
            return {"_": "messages.affectedHistory", "pts": w.find(q["channel"], person).pts, "pts_count": 0, "offset": 1 if self.unpin_rounds % 3 else 0}
        if name == "messages.editChatDefaultBannedRights":
            thing = w.find(q["peer"], person)
            if self.default.get(thing.id) == q["banned_rights"]:
                raise Refusal(400, "CHAT_NOT_MODIFIED")
            self.default[thing.id] = thing.more["default_banned_rights"] = q["banned_rights"]
            return w.wrap(person, [], [], [thing])
        if name == "messages.deleteChatUser":
            group, who = w.groups[q["chat_id"]], w.find(q["user_id"], person)
            if who not in group.members:
                raise Refusal(400, "USER_NOT_PARTICIPANT")
            group.members.remove(who)
            return w.wrap(person, [], [], [group])
        if name in ("messages.addChatUser", "channels.inviteToChannel"):
            thing = w.groups[q["chat_id"]] if "chat_id" in q else w.find(q["channel"], person)
            missing = []
            for user in q.get("users", [q.get("user_id")]):
                who = w.find(user, person)
                if getattr(who, "private", False):
                    missing.append({"_": "missingInvitee", "user_id": who.id})
                elif isinstance(thing, Group):
                    thing.members.append(who)
                else:
                    who.rooms.add(thing.id)
            return {"_": "messages.invitedUsers", "updates": w.wrap(person, [], [], [thing]), "missing_invitees": missing}
        if name in ("channels.editTitle", "messages.editChatTitle"):
            thing = w.find(q["channel"], person) if "channel" in q else w.groups[q["chat_id"]]
            if thing.title == q["title"]:
                raise Refusal(400, "CHAT_NOT_MODIFIED")
            thing.title = q["title"]
            if isinstance(thing, Room):
                _, update = w.post(thing, person, "", but=session, service={"_": "messageActionChatEditTitle", "title": q["title"]})
                return w.wrap(person, [dict(update, message=dict(update["message"], out=True))], [person], [thing])
            return w.wrap(person, [], [], [thing])
        if name == "messages.editChatAbout":
            thing = w.find(q["peer"], person)
            if self.about.get(thing.id, "") == q["about"]:
                raise Refusal(400, "CHAT_ABOUT_NOT_MODIFIED")
            self.about[thing.id] = q["about"]
            return True
        if name in ("channels.editPhoto", "messages.editChatPhoto"):
            thing = w.find(q["channel"], person) if "channel" in q else w.groups[q["chat_id"]]
            photo = q["photo"]
            thing.more.pop("photo", None)
            if photo["_"] != "inputChatPhotoEmpty":
                file = w.keep("photo", w.uploaded(person, photo["file"]), person.dc) if "file" in photo else w.known(person, photo["id"])
                thing.more["photo"] = {"_": "chatPhoto", "photo_id": file.id, "dc_id": file.dc}
            return w.wrap(person, [], [], [thing])
        if name == "channels.setStickers":
            self.look["stickers"] = q["stickerset"]
            return True
        if name in ("channels.leaveChannel", "channels.joinChannel"):
            room = w.find(q["channel"], person)
            inside = room.id in person.rooms
            if name.endswith("leaveChannel"):
                if not inside:
                    raise Refusal(400, "USER_NOT_PARTICIPANT")
                person.rooms.discard(room.id)
                return w.wrap(person, [], [], [room])
            if inside:
                raise Refusal(400, "USER_ALREADY_PARTICIPANT")
            person.rooms.add(room.id)
            return {"_": "messages.chatInviteJoinResultOk", "updates": w.wrap(person, [{"_": "updateChannel", "channel_id": room.id}], [], [room])}
        if name == "messages.exportChatInvite":
            thing = w.find(q["peer"], person)
            link = self.link(q, person)
            self.links[link["link"]] = (thing, link)
            return link
        if name == "messages.editExportedChatInvite":
            if q["link"] not in self.links:
                raise Refusal(400, "INVITE_HASH_EXPIRED")
            thing, link = self.links[q["link"]]
            for field in ("title", "expire_date", "usage_limit", "request_needed", "revoked"):
                if field in q:
                    link.pop(field, None)
                    if q[field]:
                        link[field] = q[field]
            return {"_": "messages.exportedChatInvite", "invite": link, "users": [person.user(person)]}
        if name == "messages.getExportedChatInvites":
            found = [l for t, l in self.links.values() if t is w.find(q["peer"], person) and l.get("revoked", False) == q.get("revoked", False)]
            return {"_": "messages.exportedChatInvites", "count": len(found), "invites": found[:q["limit"]], "users": [person.user(person)]}
        if name == "messages.getChatInviteImporters":
            who = self.asking.get(w.find(q["peer"], person).id, [])
            return {"_": "messages.chatInviteImporters", "count": len(who), "importers": [{"_": "chatInviteImporter", "requested": True, "user_id": p.id, "date": 8, "about": "please"} for p in who], "users": [p.user(person) for p in who]}
        if name == "messages.hideChatJoinRequest":
            room, who = w.find(q["peer"], person), w.find(q["user_id"], person)
            if who not in self.asking.get(room.id, []):
                raise Refusal(400, "HIDE_REQUESTER_MISSING")
            self.asking[room.id].remove(who)
            if q.get("approved"):
                who.rooms.add(room.id)
            return w.wrap(person, [], [], [room])
        if name in ("messages.checkChatInvite", "messages.importChatInvite"):
            thing, link = self.links.get("https://t.me/+" + q["hash"], (None, None))
            if not thing or link.get("revoked"):
                raise Refusal(400, "INVITE_HASH_EXPIRED")
            inside = thing.id in person.rooms
            if name == "messages.checkChatInvite":
                if inside:
                    return {"_": "chatInviteAlready", "chat": thing.chat(person)}
                return {"_": "chatInvite", "channel": True, "megagroup": True, "title": thing.title, "about": "abc", "photo": {"_": "photoEmpty", "id": 0}, "participants_count": len(w.members(thing)), "color": 1, **({"request_needed": True} if link.get("request_needed") else {})}
            if inside:
                raise Refusal(400, "USER_ALREADY_PARTICIPANT")
            if link.get("request_needed"):
                self.asking.setdefault(thing.id, []).append(person)
                raise Refusal(400, "INVITE_REQUEST_SENT")
            person.rooms.add(thing.id)
            return {"_": "messages.chatInviteJoinResultOk", "updates": w.wrap(person, [{"_": "updateChannel", "channel_id": thing.id}], [], [thing])}
        if name == "messages.createForumTopic":
            room = w.find(q["peer"], person)
            action = {"_": "messageActionTopicCreate", "title": q["title"], "icon_color": q.get("icon_color", 0x6FB9F0), **({"icon_emoji_id": q["icon_emoji_id"]} if "icon_emoji_id" in q else {})}
            number, update = w.post(room, person, "", but=session, service=action)
            self.topics.setdefault(room.id, {})[number] = {**action, "closed": False, "hidden": False}
            return w.wrap(person, [{"_": "updateMessageID", "random_id": q["random_id"], "id": number}, dict(update, message=dict(update["message"], out=True))], [person], [room])
        if name == "messages.editForumTopic":
            room = w.find(q["peer"], person)
            topic = self.topics.setdefault(room.id, {}).setdefault(q["topic_id"], {"title": "General", "icon_color": 1, "closed": False, "hidden": False}) if q["topic_id"] == 1 else self.topics.get(room.id, {}).get(q["topic_id"])
            if topic is None:
                raise Refusal(400, "TOPIC_ID_INVALID")
            news = {k: q[k] for k in ("title", "icon_emoji_id", "closed", "hidden") if k in q}
            if all(topic.get(k) == v for k, v in news.items()):
                raise Refusal(400, "TOPIC_NOT_MODIFIED")
            topic.update(news)
            return w.wrap(person, [], [], [room])
        if name == "messages.deleteTopicHistory":
            room = w.find(q["peer"], person)
            left = 3 - w.calls[name] if w.calls[name] < 3 else 0
            if not left:
                self.topics[room.id].pop(q["top_msg_id"], None)
            return {"_": "messages.affectedHistory", "pts": room.pts, "pts_count": 0, "offset": left}
        if name == "messages.getForumTopics":
            room = w.find(q["peer"], person)
            counters = {n: 0 for n in ("read_inbox_max_id", "read_outbox_max_id", "unread_count", "unread_mentions_count", "unread_reactions_count", "unread_poll_votes_count")}
            rows = [{"_": "forumTopic", "id": n, "date": 4, "peer": self.peer(room), "title": t["title"], "icon_color": t["icon_color"], "top_message": n, **counters, "from_id": self.peer(person), "notify_settings": NO, **({"icon_emoji_id": t["icon_emoji_id"]} if t.get("icon_emoji_id") else {}), **{k: True for k in ("closed", "hidden") if t[k]}} for n, t in self.topics.get(room.id, {}).items()]
            return {"_": "messages.forumTopics", "count": len(rows), "topics": rows, "messages": [], "chats": [room.chat(person)], "users": [], "pts": room.pts}
        if name == "photos.getUserPhotos":
            files = self.photos.get(w.find(q["user_id"], person).id, [])
            if q["offset"] == -1:
                files = [f for f in files if f.id == q["max_id"]]
                return {"_": "photos.photos", "photos": [f.show(person) for f in files], "users": []}
            page = files[q["offset"]:q["offset"] + q["limit"]]
            return {"_": "photos.photosSlice", "count": len(files), "photos": [f.show(person) for f in page], "users": []}
        if name in ("photos.uploadProfilePhoto", "photos.updateProfilePhoto") and "bot" in q:
            owner = w.find(q["bot"], person)
            if getattr(owner, "owner", None) is not person:
                raise Refusal(400, "BOT_INVALID")
            self.photos[owner.id] = []
            return {"_": "photos.photo", "photo": {"_": "photoEmpty", "id": 0}, "users": []}
        if name == "photos.updateProfilePhoto" and q["id"]["_"] == "inputPhotoEmpty":
            self.emptied.append((person.id, q.get("fallback", False)))
            if not q.get("fallback"):
                self.photos[person.id] = []
            return {"_": "photos.photo", "photo": {"_": "photoEmpty", "id": 0}, "users": []}
        if name in ("photos.uploadProfilePhoto", "photos.updateProfilePhoto"):
            file = w.keep("photo", w.uploaded(person, q["file"]), person.dc) if "file" in q else w.known(person, q["id"])
            self.photos.setdefault(person.id, []).insert(0, file)
            return {"_": "photos.photo", "photo": file.show(person), "users": []}
        if name == "photos.deletePhotos":
            if person.token:
                raise Refusal(400, "BOT_METHOD_INVALID")
            gone = [w.known(person, i) for i in q["id"]]
            self.photos[person.id] = [f for f in self.photos[person.id] if f not in gone]
            return [f.id for f in gone]
        if name == "messages.getStickerSet":
            wanted = q["stickerset"]
            found = [s for s in self.sets.values() if wanted.get("short_name") == s["name"] or wanted.get("id") == s["id"] and wanted.get("access_hash") == s["id"] + 3 or wanted["_"] == s.get("special")]
            if not found:
                raise Refusal(400, "STICKERSET_INVALID")
            s = found[0]
            old, until = s.get("before", ("", 0))
            about = {"_": "stickerSet", "id": s["id"], "access_hash": s["id"] + 3, "title": old if time.time() < until else s["title"], "short_name": s["name"], "count": len(s["files"]), "hash": 1, **({"emojis": True} if s.get("emojis") else {})}
            return {"_": "messages.stickerSet", "set": about, "packs": [], "keywords": [], "documents": [f.show(person) for f in s["files"]]}
        if name == "stickers.renameStickerSet" and q["stickerset"].get("short_name") in self.sets:
            s = self.sets[q["stickerset"]["short_name"]]
            s.update(before=(s["title"], time.time() + self.lag), title=q["title"])
            return {"_": "messages.stickerSetNotModified"}
        if name == "messages.getCustomEmojiDocuments":
            return [w.files[n].show(person) for n in q["document_id"] if n in w.files]
        if name == "premium.getUserBoosts":
            who = w.find(q["user_id"], person)
            return {"_": "premium.boostsList", "count": 1, "boosts": [{"_": "boost", "id": "b1", "user_id": who.id, "date": 1, "expires": 2}], "users": [who.user(person)]}
        if name in ("messages.getHistory", "messages.search", "messages.getReplies", "messages.searchGlobal"):
            if name == "messages.searchGlobal":
                boxes = [person] + [w.rooms[r] for r in person.rooms]
                peer = None
            else:
                thing, box = self.box(person, q["peer"])
                boxes, peer = [box], self.peer(thing)
            rows = {}
            for box in boxes:
                for u in box.log:
                    if "message" in u and (id(box), u["message"]["id"]) not in self.gone and (peer is None or u["message"]["peer_id"] == peer):
                        rows[id(box), u["message"]["id"]] = u["message"]
            rows = sorted(rows.values(), key=lambda m: (-m["date"], -m["id"]))
            if name != "messages.getHistory" and q.get("q"):
                rows = [m for m in rows if q["q"].lower() in m.get("message", "").lower()]
            if q.get("filter", {}).get("_") == "inputMessagesFilterPhotos":
                rows = [m for m in rows if isinstance(m.get("media"), Shown) and m["media"].file.kind == "photo"]
            if q.get("filter", {}).get("_") == "inputMessagesFilterChatPhotos":
                rows = [m for m in rows if m.get("action", {}).get("_") == "messageActionChatEditPhoto"]
            if "from_id" in q:
                rows = [m for m in rows if m.get("from_id", {}).get("user_id") == w.find(q["from_id"], person).id]
            if name == "messages.getReplies":
                rows = [m for m in rows if m.get("reply_to", {}).get("reply_to_msg_id") == q["msg_id"]]
            total = len(rows)
            if q["offset_id"]:
                rows = [m for m in rows if m["id"] < q["offset_id"]]
            if q.get("min_id"):
                rows = [m for m in rows if m["id"] > q["min_id"]]
            page = rows[max(0, q.get("add_offset", 0)):][:q["limit"]]
            rate = {"next_rate": 5} if name == "messages.searchGlobal" and len(page) < len(rows) else {}
            return {"_": "messages.messagesSlice", "count": total, **rate, "messages": page, "topics": [], "chats": [r.chat(person) for r in w.rooms.values()], "users": [p.user(person) for p in w.people.values()]}
        if name in ("messages.readHistory", "channels.readHistory", "messages.readDiscussion"):
            thing, box = self.box(person, q.get("peer") or q["channel"])
            self.seen_up_to[thing.id] = (name, q.get("max_id", q.get("read_max_id")))
            return {"_": "messages.affectedMessages", "pts": person.pts, "pts_count": 0} if name == "messages.readHistory" else True
        if name == "messages.createChat":
            members = [w.find(u, person) for u in q["users"]]
            group = w.add(Group(777, q["title"], [person] + [m for m in members if not getattr(m, "private", False)]))
            missing = [{"_": "missingInvitee", "user_id": m.id} for m in members if getattr(m, "private", False)]
            return {"_": "messages.invitedUsers", "updates": w.wrap(person, [], members, [group]), "missing_invitees": missing}
        if name == "channels.createChannel":
            room = w.add(Room(900 + len(w.rooms), q["title"], broadcast=q.get("broadcast", False)))
            person.rooms.add(room.id)
            self.about[room.id] = q["about"]
            self.staff[room.id, person.id] = {"_": "channelParticipantCreator", "user_id": person.id, "admin_rights": {"_": "chatAdminRights"}}
            if q.get("forum"):
                room.more["forum"] = True
            return w.wrap(person, [{"_": "updateChannel", "channel_id": room.id}], [], [room])
        if name == "contacts.getContacts":
            who = [w.people[n] for n in sorted(self.friends)]
            return {"_": "contacts.contacts", "contacts": [{"_": "contact", "user_id": p.id, "mutual": False} for p in who], "saved_count": 0, "users": [p.user(person) for p in who]}
        if name == "contacts.addContact":
            who = w.find(q["id"], person)
            self.friends.add(who.id)
            who.name = q["first_name"]
            return w.wrap(person, [], [who])
        if name == "contacts.importContacts":
            who = [p for p in w.people.values() if any(re.sub(r"\D", "", c["phone"]) == p.phone for c in q["contacts"])]
            self.friends |= {p.id for p in who}
            return {"_": "contacts.importedContacts", "imported": [], "popular_invites": [], "retry_contacts": [], "users": [p.user(person) for p in who]}
        if name == "contacts.deleteContacts":
            self.friends -= {w.find(u, person).id for u in q["id"]}
            return w.wrap(person, [])
        if name in ("contacts.block", "contacts.unblock"):
            who = w.find(q["id"], person).id
            (self.blocked.add if name == "contacts.block" else self.blocked.discard)(who)
            return True
        if name == "messages.getCommonChats":
            who = w.find(q["user_id"], person)
            return {"_": "messages.chats", "chats": [w.rooms[r].chat(person) for r in sorted(person.rooms & who.rooms)]}
        if name == "account.updateProfile":
            person.name = q.get("first_name", person.name)
            if "last_name" in q:
                person.more["last_name"] = q["last_name"]
            self.about[person.id] = q.get("about", self.about.get(person.id, ""))
            return person.user(person)
        if name == "account.updateUsername":
            if person.username == q["username"]:
                raise Refusal(400, "USERNAME_NOT_MODIFIED")
            person.username = q["username"]
            return person.user(person)
        out = self.desk.answer(session, person, q)
        if out is None:
            w.unknown[name] += 1
            raise Refusal(400, "METHOD_NOT_FAKED")
        return out
