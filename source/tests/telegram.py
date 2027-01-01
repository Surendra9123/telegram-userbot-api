# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, base64, collections, json, os, random, struct, subprocess, time, zlib
from hashlib import sha1, sha256
from pyrogram.crypto import aes
import check_password, tl
from proxies import Wire

MTPROTO = """
resPQ#05162463 nonce:int128 server_nonce:int128 pq:bytes server_public_key_fingerprints:Vector<long> = ResPQ;
p_q_inner_data_dc#a9f55f95 pq:bytes p:bytes q:bytes nonce:int128 server_nonce:int128 new_nonce:int256 dc:int = P_Q_inner_data;
server_DH_params_ok#d0e8075c nonce:int128 server_nonce:int128 encrypted_answer:bytes = Server_DH_Params;
server_DH_inner_data#b5890dba nonce:int128 server_nonce:int128 g:int dh_prime:bytes g_a:bytes server_time:int = Server_DH_inner_data;
client_DH_inner_data#6643b654 nonce:int128 server_nonce:int128 retry_id:long g_b:bytes = Client_DH_Inner_Data;
dh_gen_ok#3bcbf734 nonce:int128 server_nonce:int128 new_nonce_hash1:int128 = Set_client_DH_params_answer;
req_pq_multi#be7e8ef1 nonce:int128 = ResPQ;
req_DH_params#d712e4be nonce:int128 server_nonce:int128 p:bytes q:bytes public_key_fingerprint:long encrypted_data:bytes = Server_DH_Params;
set_client_DH_params#f5045f1f nonce:int128 server_nonce:int128 encrypted_data:bytes = Set_client_DH_params_answer;
rpc_error#2144ca19 code:int message:string = RpcError;
pong#347773c5 msg_id:long ping_id:long = Pong;
bad_server_salt#edab447b bad_msg_id:long bad_msg_seqno:int error_code:int new_server_salt:long = BadMsgNotification;
bad_msg_notification#a7eff811 bad_msg_id:long bad_msg_seqno:int error_code:int = BadMsgNotification;
new_session_created#9ec20908 first_msg_id:long unique_id:long server_salt:long = NewSession;
msgs_ack#62d6b459 msg_ids:Vector<long> = MsgsAck;
msgs_state_req#da69fb52 msg_ids:Vector<long> = MsgsStateReq;
msgs_state_info#04deb57d req_msg_id:long info:bytes = MsgsStateInfo;
msg_resend_req#7d861a08 msg_ids:Vector<long> = MsgResendReq;
ping#7abe77ec ping_id:long = Pong;
ping_delay_disconnect#f3427b8c ping_id:long disconnect_delay:int = Pong;
get_future_salts#b921bd04 num:int = FutureSalts;
"""
HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = tl.Schema(os.path.join(HERE, os.environ.get("SCHEMA", "api.tl")))
_file = os.path.join(HERE, f".mtproto.{os.urandom(6).hex()}.tl")
open(_file, "w").write(MTPROTO)
_more = tl.Schema(_file)
os.remove(_file)
SCHEMA.by_id.update(_more.by_id)
SCHEMA.by_name.update(_more.by_name)

KEY = json.load(open(os.path.join(HERE, "key.json")))
TRUST = base64.b64encode(KEY["n"].to_bytes(256, "big")).decode()
FINGERPRINT = struct.unpack("<q", sha1(tl.text(KEY["n"].to_bytes(256, "big")) + tl.text(b"\1\0\1")).digest()[-8:])[0]
P, Q, PRIME = 1229739323, 1402015859, check_password.P
HOMES = {1: "149.154.175.53", 2: "149.154.167.51", 3: "149.154.175.100", 4: "149.154.167.91", 5: "91.108.56.130"}
SIX = {1: "2001:b28:f23d:f001::a", 2: "2001:67c:4e8:f002::a", 3: "2001:b28:f23d:f003::a", 4: "2001:67c:4e8:f004::a", 5: "2001:b28:f23f:f005::a"}
PORTS = (443, 80, 5222)
CONTAINER, RESULT, GZIP, FUTURE_SALTS = 0x73f1f8dc, 0xf35c6d01, 0x3072cfa1, 0xae500895
BASE = 10 ** 12
b64 = lambda b: base64.b64encode(b).decode()
un64 = lambda t: base64.b64decode(t)


class Refusal(Exception):
    def __init__(self, code, text):
        self.code, self.text = code, text


class Key:
    def __init__(self, whole, dc):
        self.whole, self.id, self.dc = whole, sha1(whole).digest()[-8:], dc
        self.person = self.half = None
        self.inited = self.dead = False


class Session:
    def __init__(self, sid, key):
        self.sid, self.key, self.conn = sid, key, None
        self.content = self.last_id = 0
        self.got, self.answers = {}, {}
        self.listening = self.quiet = False


class Person:
    def __init__(self, number, phone="", dc=2, password=None, name=None, username=None, token=None):
        self.id, self.phone, self.dc, self.token = number, phone, dc, token
        self.lock = check_password.Lock(password) if password else None
        self.name, self.username = name or f"User{number}", username
        self.pts, self.log, self.next_id = 100, [], 1
        self.rooms, self.more, self.shy = set(), {"bot": True, "bot_info_version": 1} if token else {}, False

    def user(self, viewer=None, minimal=False):
        out = {"_": "user", "id": self.id, "access_hash": self.id * 7 + (viewer.id if viewer else 0), "first_name": self.name}
        if self.phone:
            out["phone"] = self.phone
        if self.username:
            out["username"] = self.username
        if viewer is self:
            out["self"] = True
        if minimal or self.shy and viewer is not self:
            out.update(min=True, access_hash=1)
            out.pop("phone", None)
        return {**out, **self.more}


class Room:
    def __init__(self, number, title, broadcast=False, username=None):
        self.id, self.title, self.broadcast, self.username = number, title, broadcast, username
        self.pts, self.log, self.next_id = 500, [], 1
        self.private, self.changed, self.more, self.shy = False, 0, {}, False

    def chat(self, viewer=None):
        out = {"_": "channel", "id": self.id, "title": self.title, "access_hash": self.id * 3 + (viewer.id if viewer else 0), "photo": {"_": "chatPhotoEmpty"}, "date": 1700000000}
        out["broadcast" if self.broadcast else "megagroup"] = True
        if self.shy:
            out.update(min=True, access_hash=1)
        if self.username:
            out["username"] = self.username
        return {**out, **self.more}


class File:
    def __init__(self, number, kind, data, dc, mime="", attributes=(), thumb=None):
        self.id, self.kind, self.data, self.dc, self.mime, self.attributes, self.thumb = number, kind, data, dc, mime, list(attributes), thumb
        self.version, self.letters = 1, ""

    def reference(self):
        return struct.pack("<qi", self.id, self.version) + bytes(20)

    def parts(self):
        if self.letters:
            return {letter: self.data[:len(self.data) * n // len(self.letters)] for n, letter in enumerate(self.letters, 1)}
        if self.kind == "photo":
            return {"s": self.data[:900], "m": self.data[:9000], "x": self.data}
        return {"": self.data, **({"m": self.thumb} if self.thumb else {})}

    def show(self, viewer):
        out = {"_": self.kind, "id": self.id, "access_hash": self.id * 11 + viewer.id, "file_reference": b64(self.reference()), "date": 1700000000, "dc_id": self.dc}
        if self.letters:
            sides = {"s": 90, "m": 320, "x": 800, "y": 1280, "w": 2560}
            sizes = [{"_": "photoSize", "type": letter, "w": sides[letter], "h": sides[letter] * 3 // 4, "size": len(data)} for letter, data in self.parts().items()]
            if self.letters[-1] not in "sm":
                sizes[-1].update({"_": "photoSizeProgressive", "sizes": [10, 20, sizes[-1].pop("size")]})
            return {**out, "sizes": [{"_": "photoStrippedSize", "type": "i", "bytes": b64(b"tiny")}, *sizes]}
        if self.kind == "photo":
            parts = self.parts()
            return {**out, "sizes": [{"_": "photoStrippedSize", "type": "i", "bytes": b64(b"tiny")}, {"_": "photoSize", "type": "m", "w": 320, "h": 200, "size": len(parts["m"])},
                                     {"_": "photoCachedSize", "type": "s", "w": 90, "h": 60, "bytes": b64(parts["s"])}, {"_": "photoSizeProgressive", "type": "x", "w": 800, "h": 500, "sizes": [10, 20, len(parts["x"])]}]}
        thumbs = {"thumbs": [{"_": "photoSize", "type": "m", "w": 320, "h": 180, "size": len(self.thumb)}]} if self.thumb else {}
        return {**out, "mime_type": self.mime, "size": len(self.data), "attributes": self.attributes, **thumbs}


class Shown:
    def __init__(self, file, spoiler=False, cover=None, start=None):
        self.file, self.spoiler, self.cover, self.start = file, spoiler, cover, start

    def show(self, viewer):
        out = {"_": "messageMediaPhoto" if self.file.kind == "photo" else "messageMediaDocument", self.file.kind: self.file.show(viewer)}
        if self.spoiler:
            out["spoiler"] = True
        if self.cover:
            out["video_cover"] = self.cover.show(viewer)
        if self.start:
            out["video_timestamp"] = self.start
        return out


class Group:
    def __init__(self, number, title, members):
        self.id, self.title, self.members, self.more = number, title, members, {}

    def chat(self, viewer=None):
        return {"_": "chat", "id": self.id, "title": self.title, "photo": {"_": "chatPhotoEmpty"}, "participants_count": len(self.members), "date": 1700000000, "version": 1, **self.more}


class World:
    def __init__(self, seed=1):
        self.rng = random.Random(seed)
        self.keys, self.sessions, self.conns = {}, {}, set()
        self.people, self.rooms, self.groups = {}, {}, {}
        self.calls = collections.Counter()
        self.sent, self.seen, self.codes, self.asked = [], {}, {}, []
        self.tokens, self.log, self.unknown = {}, [], collections.Counter()
        self.refuse, self.flood, self.ways, self.anywhere, self.pages = {}, None, set(), {}, {}
        self.ready, self.heard = {}, []
        self.rtt, self.push_delay = 0.002, 0.0
        self.lost_pushes = self.late_pushes = self.lost_answers = self.zipped = 0.0
        self.slow_dialogs, self.lost_most, self.late_answers = 0, float("inf"), {}
        self.undated = set()
        self.salt, self.ahead, self.order = 77, 0, []
        self.slice, self.too_long, self.muted = 100, False, False
        self.limits, self.is_strict = set(), False
        self.gives_current, self.hidden, self.newest, self.look_again = False, lambda person, update: False, 0, 30
        self.servers, self.told_proxies, self.homes = [], set(), HOMES
        self.parts, self.files, self.tickets, self.photo_dc, self.trouble = {}, {}, {}, None, {}
        self.totals = {}
        self.next_file, self.next_album = 5000, 900
        self.places, self.config_for, self.twice, self.media_knows, self.strays = [], 3600, 0.0, True, None
        from office import Office
        self.office, self.counter = Office(self), None

    def time(self):
        return time.time() + self.ahead

    async def start(self):
        loop = asyncio.get_running_loop()
        for dc, ip in [*HOMES.items(), *SIX.items()]:
            for port in PORTS:
                self.servers.append(await loop.create_server(lambda dc=dc: Conn(self, dc), ip, port, backlog=512, reuse_address=True))
        for place in self.places:
            await self.open_place(place)

    async def open_place(self, place):
        bits, more = (128, ["nodad"]) if ":" in place["ip"] else (32, [])
        subprocess.run(["ip", "addr", "replace", f"{place['ip']}/{bits}", "dev", "lo", *more], check=True)
        make = lambda: Conn(self, place["dc"], place)
        self.servers.append(await asyncio.get_running_loop().create_server(make, place["ip"], place.get("port", 443), backlog=512, reuse_address=True))

    def shut(self, *ips):
        for server in [s for s in self.servers if s.sockets and s.sockets[0].getsockname()[0] in ips]:
            self.servers.remove(server)
            server.close()
        for conn in [c for c in self.conns if c.here() in ips]:
            conn.transport.abort()

    def options(self):
        flags = {"media": "media_only", "hidden": "tcpo_only", "fixed": "static", "cdn": "cdn"}
        out = []
        for place in self.places:
            option = {"_": "dcOption", "id": place["dc"], "ip_address": place["ip"], "port": place.get("port", 443)}
            option.update({there: True for here, there in flags.items() if place.get(here)})
            if ":" in place["ip"]:
                option["ipv6"] = True
            if place.get("secret"):
                option["secret"] = b64(place["secret"])
            out.append(option)
        return out

    def config(self, dc):
        now = int(self.time())
        numbers = {field: 0 for field, kind, flag in SCHEMA.by_name["config"][2] if kind == "int" and not flag}
        out = {"_": "config", **numbers, "date": now, "expires": now + self.config_for, "test_mode": False, "this_dc": dc, "dc_options": self.options(), "dc_txt_domain_name": "x", "me_url_prefix": "https://t.me/"}
        return out

    async def stop(self):
        for server in self.servers:
            server.close()
        self.servers = []
        self.drop_all()
        await asyncio.sleep(0)

    def drop_all(self):
        for conn in list(self.conns):
            conn.transport.abort()

    def add(self, thing):
        (self.people if isinstance(thing, Person) else self.rooms if isinstance(thing, Room) else self.groups)[thing.id] = thing
        return thing

    def find(self, peer, viewer):
        kind = peer["_"]
        if kind in ("inputPeerSelf", "inputUserSelf"):
            return viewer
        fits = lambda known: peer["access_hash"] == known["access_hash"] or viewer.token and not peer["access_hash"] and known["_"] == "user"
        if kind in ("inputPeerUser", "inputUser") and (p := self.people.get(peer["user_id"])) and fits(p.user(viewer)):
            return p
        if kind in ("inputPeerChannel", "inputChannel") and (r := self.rooms.get(peer["channel_id"])) and fits(r.chat(viewer)):
            if r.private:
                raise Refusal(400, "CHANNEL_PRIVATE")
            return r
        if kind == "inputPeerChat" and peer["chat_id"] in self.groups:
            return self.groups[peer["chat_id"]]
        if kind.endswith("FromMessage"):
            chat, field = self.find(peer["peer"], viewer), "channel_id" if "Channel" in kind else "user_id"
            log = chat.log if isinstance(chat, Room) else viewer.log
            seen = [u["message"] for u in log if u.get("message", {}).get("id") == peer["msg_id"]]
            named = [p.get(field) for m in seen for p in (m.get("from_id", {}), m.get("fwd_from", {}).get("from_id", {}), {"user_id": m.get("via_bot_id")})]
            if peer[field] in named:
                self.calls["from message"] += 1
                found = (self.rooms if field == "channel_id" else self.people)[peer[field]]
                if field == "channel_id":
                    found.shy = False
                return found
        raise Refusal(400, "CHANNEL_INVALID" if "hannel" in kind else "PEER_ID_INVALID")

    def record(self, box, update, count=1):
        box.pts += count
        update = dict(update, pts=box.pts, pts_count=count)
        box.log.append(update)
        box.changed = self.time()
        return update

    def fill(self, body, viewer):
        if isinstance(body, Shown):
            return body.show(viewer)
        if isinstance(body, dict):
            return {k: self.fill(v, viewer) if isinstance(v, (dict, list, Shown)) else v for k, v in body.items()}
        if isinstance(body, list):
            return [self.fill(v, viewer) if isinstance(v, (dict, list, Shown)) else v for v in body]
        return body

    def keep(self, kind, data, dc, mime="", attributes=(), thumb=None):
        self.next_file += 1
        file = self.files[self.next_file] = File(self.next_file, kind, data, dc, mime, attributes, thumb)
        return file

    def uploaded(self, person, file):
        parts = self.parts.get((person.id, file["id"]), {})
        for n in range(file["parts"]):
            if n not in parts:
                raise Refusal(400, f"FILE_PART_{n}_MISSING")
        sizes = {len(parts[n]) for n in range(file["parts"] - 1)}
        if len(sizes) > 1 or any(s % 1024 or 524288 % s for s in sizes):
            raise Refusal(400, "FILE_PART_SIZE_INVALID")
        whole = b"".join(parts[n] for n in range(file["parts"]))
        if (len(whole) > 10 << 20) != (file["_"] == "inputFileBig"):
            raise Refusal(400, "FILE_PARTS_INVALID")
        *others, last = [self.totals[person.id, file["id"]][n] for n in range(file["parts"])]
        if file["_"] == "inputFileBig" and (last != file["parts"] or set(others) not in ({-1}, {last})):
            raise Refusal(400, "FILE_PARTS_INVALID")
        return whole

    def known(self, person, q):
        file = self.files.get(q["id"])
        if not file or q["access_hash"] != file.id * 11 + person.id:
            raise Refusal(400, "MEDIA_EMPTY")
        if un64(q["file_reference"]) != file.reference():
            self.calls["old reference"] += 1
            raise Refusal(400, "FILE_REFERENCE_EXPIRED")
        return file

    def media(self, person, q):
        kind = q["_"]
        cover = self.known(person, q["video_cover"]) if "video_cover" in q else None
        more = (q.get("spoiler", False), cover, q.get("video_timestamp"))
        if kind in ("inputMediaPhoto", "inputMediaDocument"):
            return Shown(self.known(person, q["id"]), *more)
        if kind == "inputMediaPhotoExternal":
            self.calls["link"] += 1
            if not self.pages.get(q["url"]):
                raise Refusal(400, "WEBPAGE_MEDIA_EMPTY" if q["url"] in self.pages else "WEBPAGE_CURL_FAILED")
            return Shown(self.keep("photo", self.pages[q["url"]], person.dc), *more)
        if "file" not in q:
            return self.office.media(person, q)
        data, dc = self.uploaded(person, q["file"]), self.photo_dc or person.dc
        if kind == "inputMediaUploadedPhoto":
            return Shown(self.keep("photo", data, dc), *more)
        attributes = list(q["attributes"])
        if q["mime_type"] in ("video/mp4", "image/gif") and not q.get("nosound_video") and not q.get("force_file"):
            attributes.append({"_": "documentAttributeAnimated"})
        thumb = self.uploaded(person, q["thumb"]) if "thumb" in q else None
        return Shown(self.keep("document", data, dc, q["mime_type"], attributes, thumb), *more)

    def send_media(self, session, person, q):
        to = self.find(q["peer"], person)
        many = q["_"] == "messages.sendMultiMedia"
        items = q["multi_media"] if many else [q]
        self.next_album += 1
        updates, users, chats = [], [person], []
        for item in items:
            again = self.seen.get((person.id, item["random_id"]))
            if again:
                self.calls["twice"] += 1
                updates += again
                continue
            if many and item["media"]["_"].startswith("inputMediaUploaded"):
                raise Refusal(400, "MEDIA_INVALID")
            more = {"media": self.counter and self.counter.media(person, item["media"]) or self.media(person, item["media"])}
            if self.counter:
                more.update(self.counter.extra(person, to, q))
            if "entities" in item:
                more["entities"] = self.marks(person, item["entities"])
            if q.get("invert_media"):
                more["invert_media"] = True
            if many:
                more["grouped_id"] = self.next_album
            self.sent.append((to, dict(q, **item)))
            if isinstance(to, Room):
                number, update = self.post(to, person, item["message"], but=session, **more)
                chats = [to]
                update = dict(update, message=dict(update["message"], out=True))
            elif isinstance(to, Group):
                update = self.in_group(to, person, item["message"], session, **more)
                chats, users = [to], to.members
            else:
                pair = self.private(person, to, item["message"], **more)
                for owner, m, new in pair:
                    self.push(owner, self.wrap(owner, [new], [person, to]), session)
                update, users = pair[0][2], [person, to]
            mine = [{"_": "updateMessageID", "random_id": item["random_id"], "id": update["message"]["id"]}, update]
            self.seen[(person.id, item["random_id"])] = mine
            updates += mine
        return self.wrap(person, updates, users, chats)

    def file_part(self, key, q):
        place, limit, offset = q["location"], q["limit"], q["offset"]
        if place["_"] == "inputPeerPhotoFileLocation":
            file = self.files.get(place["photo_id"])
            if not file or self.find(place["peer"], key.person).more.get("photo", {}).get("photo_id") != file.id:
                raise Refusal(400, "LOCATION_INVALID")
            data = file.data if place.get("big") else file.data[:900]
            return {"_": "upload.file", "type": {"_": "storage.fileJpeg"}, "mtime": 0, "bytes": b64(data[offset:offset + limit])}
        file = self.files.get(place["id"])
        if not file or place["_"] != ("inputPhotoFileLocation" if file.kind == "photo" else "inputDocumentFileLocation"):
            raise Refusal(400, "LOCATION_INVALID")
        if file.dc != key.dc:
            raise Refusal(303, f"FILE_MIGRATE_{file.dc}")
        self.known(key.person, place)
        if limit % 4096 or (1 << 20) % limit or offset % limit:
            raise Refusal(400, "LIMIT_INVALID")
        data = file.parts().get(place["thumb_size"])
        if data is None:
            raise Refusal(400, "LOCATION_INVALID")
        return {"_": "upload.file", "type": {"_": "storage.filePartial"}, "mtime": 0, "bytes": b64(data[offset:offset + limit])}

    def messages(self, person, q):
        place = self.find(q["channel"], person) if "channel" in q else person
        wanted = {i["id"] for i in q["id"]}
        latest = {u["message"]["id"]: u["message"] for u in place.log if "message" in u and u["message"]["id"] in wanted and (id(place), u["message"]["id"]) not in self.office.gone}
        return {"_": "messages.messages", "messages": [latest.get(i["id"], {"_": "messageEmpty", "id": i["id"]}) for i in q["id"]], "topics": [], "chats": [r.chat(person) for r in self.rooms.values()], "users": [p.user(person) for p in self.people.values()]}

    def marks(self, person, entities):
        mine = lambda e: {"_": "messageEntityMentionName", "offset": e["offset"], "length": e["length"], "user_id": self.find(e["user_id"], person).id}
        return [mine(e) if e["_"] == "inputMessageEntityMentionName" else e for e in entities]

    def named(self, updates):
        marks = [e for u in updates for e in (u.get("message") or {}).get("entities", ()) if isinstance(u.get("message"), dict)]
        return [self.people[e["user_id"]] for e in marks if e.get("user_id") in self.people]

    def wrap(self, person, updates, users=(), chats=()):
        updates = list(updates)
        users = list(dict.fromkeys([*users, *self.named(updates)]))
        return {"_": "updates", "updates": list(updates), "users": [u.user(person) for u in users], "chats": [c.chat(person) for c in chats], "date": int(self.time()), "seq": 0}

    def all_of(self, person):
        return {"chats": [r.chat(person) for r in [*self.rooms.values(), *self.groups.values()]], "users": [p.user(person) for p in self.people.values()]}

    def tell(self, person, *updates):
        self.push(person, {"_": "updates", "updates": list(updates), **self.all_of(person), "date": int(self.time()), "seq": 0})

    def push(self, person, body, but=None):
        for session in list(self.sessions.values()):
            if session.key.person is person and session.listening and session is not but and session.conn:
                if self.rng.random() < self.lost_pushes:
                    self.calls["lost push"] += 1
                    continue
                wait = self.push_delay + (self.rng.random() * 0.4 if self.rng.random() < self.late_pushes else 0)
                session.conn.later(body, wait)

    def private(self, sender, receiver, text, short=False, **more):
        out = []
        for owner in dict.fromkeys((sender, receiver)):
            other = receiver if owner is sender else sender
            m = {"_": "message", "id": owner.next_id, "peer_id": {"_": "peerUser", "user_id": other.id}, "from_id": {"_": "peerUser", "user_id": sender.id}, "date": int(self.time()), "message": text, **more}
            if owner is sender:
                m["out"] = True
            owner.next_id += 1
            out.append((owner, m, self.record(owner, {"_": "updateNewMessage", "message": m})))
        return out

    def say(self, sender, receiver, text, short=False, **more):
        for owner, m, update in self.private(sender, receiver, text, **more):
            if short and owner is receiver:
                body = {"_": "updateShortMessage", "id": m["id"], "user_id": sender.id, "message": text, "pts": update["pts"], "pts_count": 1, "date": m["date"], **more}
            else:
                body = self.wrap(owner, [update], [sender, receiver])
            self.push(owner, body)
        return m["id"]

    def members(self, room):
        return [p for p in self.people.values() if room.id in p.rooms]

    def post(self, room, sender, text, quiet=False, but=None, service=None, **more):
        m = {"_": "message", "id": room.next_id, "peer_id": {"_": "peerChannel", "channel_id": room.id}, "date": int(self.time()), "message": text, **more}
        if service:
            m = {"_": "messageService", "id": room.next_id, "peer_id": m["peer_id"], "date": m["date"], "action": service, **more}
        if sender and not room.broadcast:
            m["from_id"] = {"_": "peerUser", "user_id": sender.id}
        if room.broadcast:
            m["post"] = True
        room.next_id += 1
        update = self.record(room, {"_": "updateNewChannelMessage", "message": m})
        if not quiet:
            self.tell_room(room, update, sender, but)
        return m["id"], update

    def tell_room(self, room, update, sender=None, but=None):
        for person in self.members(room):
            seen = update
            if self.hidden(person, update):
                continue
            if person is sender and "message" in update:
                seen = dict(update, message=dict(update["message"], out=True))
            self.push(person, self.wrap(person, [seen], [sender] if sender else [], [room]), but)

    def in_group(self, group, sender, text, but=None, **more):
        ids = {}
        for owner in group.members:
            m = {"_": "message", "id": owner.next_id, "peer_id": {"_": "peerChat", "chat_id": group.id}, "from_id": {"_": "peerUser", "user_id": sender.id}, "date": int(self.time()), "message": text, **more}
            if owner is sender:
                m["out"] = True
            owner.next_id += 1
            update = self.record(owner, {"_": "updateNewMessage", "message": m})
            ids[owner.id] = update
            self.push(owner, self.wrap(owner, [update], group.members, [group]), but)
        return ids[sender.id]

    def edit(self, room, number, text, hidden=False):
        m = {"_": "message", "id": number, "peer_id": {"_": "peerChannel", "channel_id": room.id}, "date": int(self.time()), "edit_date": int(self.time()), "message": text}
        if room.broadcast:
            m["post"] = True
        if hidden:
            m["edit_hide"] = True
        self.tell_room(room, self.record(room, {"_": "updateEditChannelMessage", "message": m}))

    def delete(self, room, numbers):
        self.tell_room(room, self.record(room, {"_": "updateDeleteChannelMessages", "channel_id": room.id, "messages": list(numbers)}, len(numbers)))

    def logged_in(self, key, person):
        key.person, key.half = person, None
        return {"_": "auth.authorization", "user": person.user(person)}

    def scan(self, token, person):
        self.tokens[token] = person
        for session in self.sessions.values():
            if session.conn and session.key.person is None and getattr(session.key, "token", None) == token:
                session.conn.later({"_": "updateShort", "update": {"_": "updateLoginToken"}, "date": int(self.time())}, 0)

    def answer(self, session, q):
        name, key, now = q["_"], session.key, int(self.time())
        self.calls[name] += 1
        self.order.append((round(time.time() % 1000, 3), name))
        if name in self.refuse:
            rule = self.refuse[name]
            code, text, times = rule
            if times > 0:
                rule[2] -= 1
                raise Refusal(code, text)
        if name == "help.getConfig":
            return self.config(key.dc)
        if name == "help.getNearestDc":
            return {"_": "nearestDc", "country": "XX", "this_dc": key.dc, "nearest_dc": key.dc}
        if name == "auth.sendCode":
            person = next((p for p in self.people.values() if p.phone == q["phone_number"]), None)
            if len(q["phone_number"]) < 7:
                raise Refusal(400, "PHONE_NUMBER_INVALID")
            if person and person.dc != key.dc:
                raise Refusal(303, f"PHONE_MIGRATE_{person.dc}")
            self.codes[q["phone_number"]] = ("12345", "hash" + str(len(self.codes)), person)
            return {"_": "auth.sentCode", "type": {"_": "auth.sentCodeTypeApp", "length": 5}, "phone_code_hash": self.codes[q["phone_number"]][1], "next_type": {"_": "auth.codeTypeSms"}, "timeout": 60}
        if name == "auth.resendCode":
            _, code_hash, person = self.codes[q["phone_number"]]
            self.codes[q["phone_number"]] = ("54321", "again", person)
            return {"_": "auth.sentCode", "type": {"_": "auth.sentCodeTypeSms", "length": 5}, "phone_code_hash": "again"}
        if name == "auth.signIn":
            code, code_hash, person = self.codes.get(q["phone_number"], (None, None, None))
            if q["phone_code_hash"] != code_hash:
                raise Refusal(400, "PHONE_CODE_EXPIRED")
            if q["phone_code"] != code:
                raise Refusal(400, "PHONE_CODE_INVALID")
            if person is None:
                return {"_": "auth.authorizationSignUpRequired"}
            if person.lock:
                key.half = person
                raise Refusal(401, "SESSION_PASSWORD_NEEDED")
            return self.logged_in(key, person)
        if name == "auth.importBotAuthorization":
            person = next((p for p in self.people.values() if p.token and p.token == q["bot_auth_token"]), None)
            if person is None:
                raise Refusal(400, "ACCESS_TOKEN_INVALID")
            if person.dc != key.dc:
                raise Refusal(303, f"USER_MIGRATE_{person.dc}")
            return self.logged_in(key, person)
        if name == "auth.exportLoginToken":
            token = getattr(key, "token", None)
            if token in self.tokens:
                person = self.tokens[token]
                if person.dc != key.dc:
                    return {"_": "auth.loginTokenMigrateTo", "dc_id": person.dc, "token": b64(token)}
                if person.lock:
                    key.half = person
                    raise Refusal(401, "SESSION_PASSWORD_NEEDED")
                return {"_": "auth.loginTokenSuccess", "authorization": self.logged_in(key, person)}
            key.token = os.urandom(16)
            return {"_": "auth.loginToken", "expires": now + getattr(self, "qr_life", 30), "token": b64(key.token)}
        if name == "auth.importLoginToken":
            person = self.tokens[un64(q["token"])]
            if person.lock:
                key.half = person
                raise Refusal(401, "SESSION_PASSWORD_NEEDED")
            return {"_": "auth.loginTokenSuccess", "authorization": self.logged_in(key, person)}
        if name == "auth.importAuthorization":
            person = self.tickets.pop(q["bytes"], None)
            if not person or person.id != q["id"]:
                raise Refusal(400, "AUTH_BYTES_INVALID")
            return self.logged_in(key, person)
        person = key.person or (key.half if name in ("account.getPassword", "auth.checkPassword") else None)
        if person is None:
            raise Refusal(401, "AUTH_KEY_UNREGISTERED")
        if name == "account.getPassword":
            algo, theirs, number = person.lock.question()
            return {"_": "account.password", "has_password": True, "current_algo": algo, "srp_B": theirs, "srp_id": number, "hint": "the usual", "new_algo": algo,
                    "new_secure_algo": {"_": "securePasswordKdfAlgoUnknown"}, "secure_random": b64(b"12345678")}
        if name == "auth.checkPassword":
            if q["password"]["srp_id"] != person.lock.srp_id:
                raise Refusal(400, "SRP_ID_INVALID")
            if not person.lock.right(un64(q["password"]["A"]), un64(q["password"]["M1"])):
                raise Refusal(400, "PASSWORD_HASH_INVALID")
            return self.logged_in(key, person)
        if name in ("upload.saveFilePart", "upload.saveBigFilePart"):
            data = un64(q["bytes"])
            if not data or len(data) > 524288:
                raise Refusal(400, "FILE_PART_SIZE_INVALID")
            if key.dc != person.dc:
                raise Refusal(400, "WRONG_DC")
            parts = self.parts.setdefault((person.id, q["file_id"]), {})
            parts[q["file_part"]] = data
            self.totals.setdefault((person.id, q["file_id"]), {})[q["file_part"]] = q.get("file_total_parts")
            return True
        if name in self.anywhere:
            return self.anywhere[name](key, person, q)
        if name == "upload.getFile":
            return self.file_part(key, q)
        if key.dc != person.dc:
            raise Refusal(401, "AUTH_KEY_UNREGISTERED")
        if name in self.ready:
            self.heard.append(q)
            given = self.ready[name]
            return given(person, q) if callable(given) else given
        if q.get("schedule_date"):
            return self.office.desk.schedule(person, q)
        if name == "auth.exportAuthorization":
            ticket = b64(os.urandom(32))
            self.tickets[ticket] = person
            return {"_": "auth.exportedAuthorization", "id": person.id, "bytes": ticket}
        if name in ("messages.sendMedia", "messages.sendMultiMedia"):
            return self.send_media(session, person, q)
        if name == "messages.uploadMedia":
            return self.media(person, q["media"])
        if name in ("messages.getMessages", "channels.getMessages") and (not self.counter or all(i["_"] == "inputMessageID" for i in q["id"])):
            return self.messages(person, q)
        if not session.quiet and (not self.counter or name.startswith("updates.")):
            session.listening = True
        if name == "auth.logOut":
            key.person = None
            return {"_": "auth.loggedOut"}
        if self.counter:
            done = self.counter.answer(session, person, q)
            if done is not None:
                return done
        if name == "users.getUsers":
            return [self.find(u, person).user(person) for u in q["id"]]
        if name == "contacts.resolveUsername":
            wanted = q["username"].lower()
            for thing in [*self.people.values(), *self.rooms.values()]:
                if thing.username and thing.username.lower() == wanted:
                    is_room = isinstance(thing, Room)
                    peer = {"_": "peerChannel", "channel_id": thing.id} if is_room else {"_": "peerUser", "user_id": thing.id}
                    return {"_": "contacts.resolvedPeer", "peer": peer, "users": [] if is_room else [thing.user(person)], "chats": [thing.chat(person)] if is_room else []}
            raise Refusal(400, "USERNAME_NOT_OCCUPIED")
        if name == "updates.getState":
            return {"_": "updates.state", "pts": person.pts, "qts": self.counter.qts.get(person.id, 0) if self.counter else 0, "date": now, "seq": 0, "unread_count": 0}
        if name == "updates.getDifference":
            if not q["date"]:
                self.calls["empty date"] += 1
                raise Refusal(400, "DATE_EMPTY")
            return self.difference(person, q, now)
        if name == "updates.getChannelDifference":
            self.asked.append((round(time.time() % 1000, 3), q["pts"], self.find(q["channel"], person).pts))
            if self.flood:
                most, pause, since, count = self.flood
                if time.time() - since > pause:
                    since, count = time.time(), 0
                self.flood = (most, pause, since, count + 1)
                if count >= most:
                    self.calls["flood"] += 1
                    raise Refusal(420, f"FLOOD_WAIT_{int(since + pause - time.time()) + 1}")
            return self.room_difference(person, self.find(q["channel"], person), q)
        if name == "messages.getDialogs":
            session.conn.due = asyncio.get_running_loop().time() + self.slow_dialogs
            return self.dialogs(person, q)
        if name == "messages.sendMessage":
            return self.send_message(session, person, q)
        if name == "account.updateStatus":
            self.office.desk.online = not q["offline"]
            return False
        return self.office.answer(session, person, q)

    def dialogs(self, person, q):
        rows = []
        for room in self.rooms.values():
            if room.id in person.rooms and room.log:
                m = next((u["message"] for u in reversed(room.log) if u["_"].startswith("updateNew")), None)
                if m:
                    rows.append((m, room))
        seen = {}
        for u in reversed(person.log):
            if u["_"] == "updateNewMessage" and u["message"]["peer_id"]["_"] == "peerUser":
                seen.setdefault(u["message"]["peer_id"]["user_id"], u["message"])
        rows += [(m, self.people[i]) for i, m in seen.items()]
        rows.sort(key=lambda r: (-r[0]["date"], -r[0]["id"]))
        if q["offset_date"]:
            at = next((i for i, r in enumerate(rows) if r[0]["id"] == q["offset_id"] and r[1] is self.find(q["offset_peer"], person)), len(rows))
            rows = rows[at + 1:]
        page = [({"_": "messageEmpty", "id": m["id"], "peer_id": m["peer_id"]} if r.id in self.undated else m, r) for m, r in rows[:min(getattr(self, "dialog_page", 100), q["limit"])]]
        no = {"_": "peerNotifySettings"}
        dialogs = [{"_": "dialog", "peer": m["peer_id"], "top_message": m["id"], "read_inbox_max_id": 0, "read_outbox_max_id": 0, "unread_count": 0, "unread_mentions_count": 0,
                    "unread_reactions_count": 0, "unread_poll_votes_count": 0, "notify_settings": no, **({"pts": r.pts} if isinstance(r, Room) else {})} for m, r in page]
        out = {"dialogs": dialogs, "messages": [m for m, _ in page], "chats": [r.chat(person) for _, r in page if isinstance(r, Room)], "users": [r.user(person) for _, r in page if isinstance(r, Person)]}
        return {"_": "messages.dialogsSlice", "count": len(rows), **out} if len(page) < len(rows) else {"_": "messages.dialogs", **out}

    def split(self, updates):
        new = [u["message"] for u in updates if u["_"].startswith("updateNew")]
        ids = {m["id"] for m in new}
        current = {u["message"]["id"]: u["message"] for u in updates if u["_"].startswith("updateEdit") and u["message"]["id"] in ids and self.gives_current}
        return [{**m, **current.get(m["id"], {})} for m in new], [u for u in updates if not u["_"].startswith("updateNew") and u.get("message", {}).get("id") not in current]

    def difference(self, person, q, now):
        missed = [u for u in person.log if u["pts"] > q["pts"]]
        if self.too_long and missed:
            self.too_long = False
            return {"_": "updates.differenceTooLong", "pts": missed[len(missed) // 2]["pts"]}
        behind = [{"_": "updateChannelTooLong", "channel_id": r, "pts": self.rooms[r].pts} for r in person.rooms if self.rooms[r].changed >= q["date"] - 1]
        if not missed and not behind:
            return {"_": "updates.differenceEmpty", "date": now, "seq": 0}
        part = missed[:self.slice]
        new, others = self.split(part)
        text = str(new)
        people = [p.user(person) for p in self.people.values() if not getattr(self, "only_named", False) or f"'user_id': {p.id}" in text]
        state = {"_": "updates.state", "pts": part[-1]["pts"] if part else max(person.pts, q["pts"]), "qts": q["qts"], "date": now, "seq": 0, "unread_count": 0}
        last = len(part) == len(missed)
        body = {"new_messages": new, "new_encrypted_messages": [], "other_updates": others + (behind if last else []), "chats": [g.chat() for g in self.groups.values()] + [r.chat(person) for r in self.rooms.values()], "users": people}
        return {"_": "updates.difference", "state": state, **body} if last else {"_": "updates.differenceSlice", "intermediate_state": state, **body}

    def room_difference(self, person, room, q):
        missed = [u for u in room.log if u["pts"] > q["pts"]]
        self.limits.add((bool(person.token), q["limit"]))
        if getattr(self, "room_too_long", False) and missed or self.is_strict and room.pts - q["pts"] > q["limit"]:
            self.room_too_long = False
            no = {"_": "peerNotifySettings"}
            dialog = {"_": "dialog", "peer": {"_": "peerChannel", "channel_id": room.id}, "top_message": 1, "read_inbox_max_id": 0, "read_outbox_max_id": 0, "unread_count": 0, "unread_mentions_count": 0,
                      "unread_reactions_count": 0, "unread_poll_votes_count": 0, "notify_settings": no, "pts": room.pts}
            newest = self.split(room.log)[0][-self.newest:] if self.newest else []
            return {"_": "updates.channelDifferenceTooLong", "final": True, "dialog": dialog, "messages": newest[::-1], "chats": [room.chat(person)], "users": [p.user(person) for p in self.people.values()] if newest else []}
        if not missed:
            return {"_": "updates.channelDifferenceEmpty", "final": True, "pts": room.pts, "timeout": self.look_again}
        part = missed[:min(self.slice, q["limit"])]
        new, others = self.split([u for u in part if not self.hidden(person, u)])
        mine = [dict(m, out=True) if m.get("from_id", {}).get("user_id") == person.id else m for m in new]
        out = {"_": "updates.channelDifference", "pts": part[-1]["pts"], "timeout": self.look_again, "new_messages": mine, "other_updates": others, "chats": [room.chat(person)], "users": [p.user(person) for p in self.people.values() if not getattr(self, "only_named", False) or f"'user_id': {p.id}" in str(mine)]}
        if len(part) == len(missed):
            out["final"] = True
        return out

    def send_message(self, session, person, q):
        if not q["message"].strip():
            raise Refusal(400, "MESSAGE_EMPTY")
        if len(q["message"]) > 4096:
            raise Refusal(400, "MESSAGE_TOO_LONG")
        to = self.find(q["peer"], person)
        if q.get("reply_to", {}).get("reply_to_msg_id") == 404:
            raise Refusal(400, "REPLY_MESSAGE_ID_INVALID")
        again = self.seen.get((person.id, q["random_id"]))
        if again:
            self.calls["twice"] += 1
            return again
        self.sent.append((to, q))
        more = {"entities": self.marks(person, q["entities"])} if "entities" in q else {}
        if self.counter:
            more.update(self.counter.extra(person, to, q))
        named = {"_": "updateMessageID", "random_id": q["random_id"]}
        if isinstance(to, Room):
            number, update = self.post(to, person, q["message"], but=session, **more)
            seen = dict(update, message=dict(update["message"], out=True))
            out = self.wrap(person, [dict(named, id=number), {"_": "updateReadChannelInbox", "channel_id": to.id, "max_id": number, "still_unread_count": 0, "pts": update["pts"]}, seen], [person], [to])
        elif isinstance(to, Group):
            update = self.in_group(to, person, q["message"], session)
            out = self.wrap(person, [dict(named, id=update["message"]["id"]), update], to.members, [to])
        else:
            pair = self.private(person, to, q["message"], **more)
            for owner, m, update in pair:
                self.push(owner, self.wrap(owner, [update], [person, to]), session)
            _, m, update = pair[0]
            if set(more) <= {"entities", "reply_markup"}:
                out = {"_": "updateShortSentMessage", "out": True, "id": m["id"], "pts": update["pts"], "pts_count": 1, "date": m["date"], **{n: v for n, v in more.items() if n == "entities"}}
            else:
                out = self.wrap(person, [dict(named, id=m["id"]), update], [person, to])
        self.seen[(person.id, q["random_id"])] = out
        return out


def ige_keys(key, msg_key, outgoing):
    x = 0 if outgoing else 8
    a, b = sha256(msg_key + key[x:x + 36]).digest(), sha256(key[40 + x:76 + x] + msg_key).digest()
    return a[:8] + b[8:24] + a[24:], b[:8] + a[8:24] + b[24:]


def new_keys(server, new):
    a, b, c = sha1(new + server).digest(), sha1(server + new).digest(), sha1(new + new).digest()
    return a + b[:12], b[12:] + c + new[:4]


class Conn(asyncio.Protocol):
    def __init__(self, world, dc, place=None):
        self.world, self.dc, self.place, self.session = world, dc, place or {}, None
        self.wire = Wire(self.place.get("secret"))
        self.late, self.deaf = b"", False
        self.nonces, self.due = {}, 0.0

    def connection_made(self, transport):
        self.transport = transport
        self.world.conns.add(self)
        self.world.calls["connections"] += 1

    def connection_lost(self, exc):
        self.world.conns.discard(self)
        if self.session and self.session.conn is self:
            self.session.conn = None

    def data_received(self, data):
        self.late += data
        if self.world.muted or self.deaf:
            return
        data, self.late = self.late, b""
        begun = self.wire.kind
        try:
            packets = self.wire.feed(data)
        except AssertionError as e:
            self.world.log.append(f"transport: {e}")
            return self.transport.abort()
        if not begun and self.wire.kind:
            self.world.calls["transport " + self.wire.name()] += 1
            hidden, media = self.wire.hidden, bool(self.place.get("media"))
            if hidden and abs(hidden.dc) != self.dc or hidden and (hidden.dc < 0) != media:
                self.world.log.append(f"data center {hidden.dc} was named at {self.here()}")
            if self.place.get("hidden") and not hidden:
                self.world.log.append(f"{self.here()} wants a hidden transport")
        for packet in packets:
            self.packet(packet)

    def here(self):
        return self.transport.get_extra_info("sockname")[0]

    def six(self):
        return ":" in self.transport.get_extra_info("sockname")[0]

    def exit(self):
        there = self.transport.get_extra_info("peername")[0]
        home = SIX if self.six() else HOMES
        return home.get(self.dc, there) if there == self.here() else there

    def two_networks(self, key):
        self.used_at = time.monotonic()
        self.world.ways.add((self.dc, self.exit()))
        key.conns = {c for c in getattr(key, "conns", ()) if not c.transport.is_closing() and self.used_at - c.used_at < 35} | {self}
        if len({c.exit() for c in key.conns}) > 1 and not getattr(key, "cancelled", False):
            key.cancelled = True
            self.world.log.append("a login was used over two ways at the same time")

    def write(self, packet):
        if not self.transport.is_closing() and not self.world.muted:
            self.transport.write(self.wire.wrap(packet))

    def packet(self, packet):
        if packet[:8] == bytes(8):
            return self.handshake(SCHEMA.read(packet[20:]))
        key = self.world.keys.get(packet[:8])
        if self.place.get("media"):
            self.world.calls["media"] += 1
        if key is None or key.dead or key.dc != self.dc or self.place.get("media") and not self.world.media_knows:
            self.world.calls["-404"] += 1
            return self.write(struct.pack("<i", -404))
        self.two_networks(key)
        plain = aes.ige256_decrypt(packet[24:], *ige_keys(key.whole, packet[8:24], True))
        assert sha256(key.whole[88:120] + plain).digest()[8:24] == packet[8:24], "wrong msg_key"
        salt, sid, msg_id, seq, size = struct.unpack_from("<q8sqii", plain)
        session = self.world.sessions.get(sid)
        if session is None:
            session = self.world.sessions[sid] = Session(sid, key)
            fresh = True
        else:
            fresh = False
        assert session.key is key
        session.conn, self.session = self, session
        body = plain[32:32 + size]
        wrong = self.strict(session, msg_id, seq, body)
        if wrong:
            self.world.calls[f"rejected {wrong}"] += 1
            return self.later({"_": "bad_msg_notification", "bad_msg_id": msg_id, "bad_msg_seqno": seq, "error_code": wrong}, content=False)
        if salt != self.world.salt:
            self.world.calls["bad salt"] += 1
            return self.later({"_": "bad_server_salt", "bad_msg_id": msg_id, "bad_msg_seqno": seq, "error_code": 48, "new_server_salt": self.world.salt}, content=False)
        parts = self.parts(msg_id, seq, body)
        if fresh:
            self.later({"_": "new_session_created", "first_msg_id": min(p[0] for p in parts), "unique_id": 1, "server_salt": self.world.salt})
        for part in parts:
            self.message(session, *part)

    def parts(self, msg_id, seq, body):
        if struct.unpack_from("<I", body)[0] != CONTAINER:
            return [(msg_id, seq, body)]
        out, at = [], 8
        for _ in range(struct.unpack_from("<I", body, 4)[0]):
            inner, inner_seq, size = struct.unpack_from("<qii", body, at)
            out.append((inner, inner_seq, body[at + 16:at + 16 + size]))
            at += 16 + size
        assert at == len(body)
        return out

    def strict(self, session, msg_id, seq, body):
        away = msg_id / 2 ** 32 - self.world.time()
        if away < -300:
            return 16
        if away > 30:
            return 17
        for number, inner_seq, inner in self.parts(msg_id, seq, body):
            kind = struct.unpack_from("<I", inner)[0]
            name = SCHEMA.by_id[kind][0]
            free = name in ("ping", "ping_delay_disconnect", "msgs_ack", "get_future_salts", "msgs_state_req", "msg_resend_req")
            if number & 3 or number > msg_id:
                return 18
            if number in session.got:
                return 19
            if not free and not inner_seq & 1:
                return 35
            if free and inner_seq & 1:
                return 34
        return 0

    def handshake(self, q):
        name, nonce = q["_"], q["nonce"]
        if name == "req_pq_multi":
            server = os.urandom(16)
            self.nonces[nonce] = [server, None, None]
            return self.plain({"_": "resPQ", "nonce": nonce, "server_nonce": b64(server), "pq": b64((P * Q).to_bytes(8, "big")), "server_public_key_fingerprints": [1, FINGERPRINT]})
        state = self.nonces[nonce]
        if name == "req_DH_params":
            assert q["public_key_fingerprint"] == FINGERPRINT and un64(q["p"]) == P.to_bytes(4, "big") and un64(q["q"]) == Q.to_bytes(4, "big")
            whole = pow(int.from_bytes(un64(q["encrypted_data"]), "big"), KEY["d"], KEY["n"]).to_bytes(256, "big")
            pad = bytes(a ^ b for a, b in zip(whole[:32], sha256(whole[32:]).digest()))
            both = aes.ige256_decrypt(whole[32:], pad, bytes(32))
            data = both[:192][::-1]
            assert sha256(pad + data).digest() == both[192:]
            inner = SCHEMA.read_object(tl.Reader(data))
            assert inner["nonce"] == nonce and (inner["dc"] == self.dc or self.world.strays)
            if inner["dc"] != self.dc and self.world.strays == "refused":
                return self.write(struct.pack("<i", -444))
            state[1], state[2] = un64(inner["new_nonce"]), int.from_bytes(os.urandom(255), "big")
            answer = SCHEMA.write({"_": "server_DH_inner_data", "nonce": nonce, "server_nonce": q["server_nonce"], "g": 3, "dh_prime": b64(PRIME.to_bytes(256, "big")),
                                   "g_a": b64(pow(3, state[2], PRIME).to_bytes(256, "big")), "server_time": int(self.world.time())})
            answer = sha1(answer).digest() + answer
            answer += os.urandom(-len(answer) % 16)
            return self.plain({"_": "server_DH_params_ok", "nonce": nonce, "server_nonce": q["server_nonce"], "encrypted_answer": b64(aes.ige256_encrypt(answer, *new_keys(state[0], state[1])))})
        inner = SCHEMA.read_object(tl.Reader(aes.ige256_decrypt(un64(q["encrypted_data"]), *new_keys(state[0], state[1]))[20:]))
        key = Key(pow(int.from_bytes(un64(inner["g_b"]), "big"), state[2], PRIME).to_bytes(256, "big"), self.dc)
        self.world.keys[key.id] = key
        proof = sha1(state[1] + b"\1" + sha1(key.whole).digest()[:8]).digest()[-16:]
        self.plain({"_": "dh_gen_ok", "nonce": nonce, "server_nonce": q["server_nonce"], "new_nonce_hash1": b64(proof)})

    def plain(self, value):
        data = SCHEMA.write(value)
        self.write(bytes(8) + struct.pack("<qi", int(self.world.time() * 2 ** 32) & ~3 | 1, len(data)) + data)

    def message(self, session, msg_id, seq, body):
        world = self.world
        value = SCHEMA.read(body)
        name = value["_"]
        if name in ("ping", "ping_delay_disconnect"):
            return self.later({"_": "pong", "msg_id": msg_id, "ping_id": value["ping_id"]}, content=False)
        if name in ("msgs_ack", "msg_resend_req"):
            return
        if name == "get_future_salts":
            now = int(world.time())
            rows = b"".join(struct.pack("<iiq", now + i * 1800, now + 3600 + i * 1800, world.salt) for i in range(min(value["num"], 64)))
            return self.later(struct.pack("<Iqii", FUTURE_SALTS, msg_id, now, len(rows) // 16) + rows, content=False)
        if name == "msgs_state_req":
            info = bytes(4 if i in session.got else 1 for i in value["msg_ids"])
            self.later({"_": "msgs_state_info", "req_msg_id": msg_id, "info": b64(info)})
            for i in value["msg_ids"]:
                if i in session.answers:
                    self.later(session.answers[i])
            return
        session.got[msg_id] = name
        greeted = name == "invokeWithLayer"
        quiet = False
        while name in ("invokeWithLayer", "initConnection", "invokeAfterMsg", "invokeWithoutUpdates"):
            quiet = quiet or name == "invokeWithoutUpdates"
            if name == "initConnection":
                proxy = value.get("proxy", {})
                world.told_proxies.add((proxy.get("address"), proxy.get("port")))
            value = value["query"]
            name = value["_"]
        if greeted:
            session.key.inited = True
        try:
            if not session.key.inited:
                raise Refusal(400, "CONNECTION_NOT_INITED")
            session.quiet = quiet
            found = world.answer(session, value)
            if world.files:
                found = world.fill(found, session.key.person)
        except Refusal as e:
            found = {"_": "rpc_error", "code": e.code, "message": e.text}
        except Exception as e:
            import traceback
            world.log.append(traceback.format_exc())
            found = {"_": "rpc_error", "code": 500, "message": "FAKE_FAILED"}
        gives = SCHEMA.by_name[name][3]
        data = SCHEMA.write_value("Bool" if isinstance(found, bool) else gives if isinstance(found, list) else "X", found)
        if world.rng.random() < world.zipped:
            packer = zlib.compressobj(6, zlib.DEFLATED, 31)
            data = struct.pack("<I", GZIP) + tl.text(packer.compress(data) + packer.flush())
        whole = struct.pack("<Iq", RESULT, msg_id) + data
        if name in world.late_answers:
            return self.later(whole, world.late_answers[name])
        session.answers[msg_id] = whole
        if world.lost_most > 0 and world.rng.random() < world.lost_answers:
            world.lost_most -= 1
            world.calls["lost answer"] += 1
            return
        self.later(whole)

    def later(self, body, wait=0.0, content=True):
        loop = asyncio.get_running_loop()
        at = loop.time() + self.world.rtt
        if wait:
            loop.call_at(at + wait, self.send, body, content)
        else:
            self.due = max(self.due, at)
            loop.call_at(self.due, self.send, body, content)

    def send(self, body, content, again=False):
        session = self.session
        if self.transport.is_closing() or session is None:
            return
        if self.world.files and not isinstance(body, bytes):
            body = self.world.fill(body, session.key.person)
        data = body if isinstance(body, bytes) else SCHEMA.write(body)
        answer = struct.unpack_from("<I", data)[0] in (RESULT, 0x347773c5)
        number = max(int(self.world.time() * 2 ** 32) & ~3, session.last_id + 4)
        session.last_id = number
        seq = session.content * 2 + content
        session.content += content
        plain = struct.pack("<q8sqii", self.world.salt, session.sid, number | (1 if answer else 3), seq, len(data)) + data
        plain += os.urandom(-(len(plain) + 12) % 16 + 12)
        key = session.key.whole
        msg_key = sha256(key[96:128] + plain).digest()[8:24]
        packet = session.key.id + msg_key + aes.ige256_encrypt(plain, *ige_keys(key, msg_key, False))
        self.write(packet)
        if content and not again and self.world.rng.random() < self.world.twice:
            self.world.calls["twice"] += 1
            if self.world.rng.random() < 0.5:
                self.write(packet)
            else:
                inner = struct.pack("<qii", number | (1 if answer else 3), seq, len(data)) + data
                asyncio.get_running_loop().call_later(0.05, self.send, struct.pack("<Ii", CONTAINER, 1) + inner, 0, True)
