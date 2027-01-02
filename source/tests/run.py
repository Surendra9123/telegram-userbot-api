# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, collections, contextlib, inspect, itertools, json, os, re, shutil, signal, sqlite3, struct, subprocess, sys, tempfile, time
import base64, hashlib
import httpx
import proxies, shapes
import telegram
from counter import Counter
from telegram import Group, Person, Room, World, BASE

HERE = os.path.dirname(os.path.abspath(__file__))
RUNS = os.path.join(HERE, os.environ.get("RUNS", "runs"))
API = "http://127.0.0.1:8090"
tests = {}


def test(f):
    tests[f.__name__] = f
    return f


class Wrong(Exception):
    pass


def same(found, wanted, what=""):
    if found != wanted:
        raise Wrong(f"{what}: wanted {wanted!r}, got {found!r}")


def has(found, wanted, what=""):
    if not isinstance(found, dict):
        raise Wrong(f"{what}: wanted {wanted!r}, got {found!r}")
    for k, v in wanted.items():
        if isinstance(v, dict) and isinstance(found.get(k), dict):
            has(found[k], v, f"{what}.{k}")
        else:
            same(found.get(k), v, f"{what}.{k} in {json.dumps(found, ensure_ascii=False)[:600]}")


def strict(method, answer):
    if not os.environ.get("STRICT") or not answer["ok"]:
        return
    if os.environ["STRICT"] not in sys.path:
        sys.path.append(os.environ["STRICT"])
    import aiogram.methods
    import pydantic
    kinds = {n.lower(): getattr(aiogram.methods, n) for n in aiogram.methods.__all__}
    kind = kinds.get(method.lower())
    if kind and hasattr(kind, "__returning__"):
        try:
            pydantic.TypeAdapter(kind.__returning__).validate_python(answer["result"])
        except pydantic.ValidationError as e:
            with open(os.path.join(HERE, "out", "strict.log"), "a") as f:
                for x in e.errors():
                    f.write(json.dumps([method, ".".join("N" if isinstance(p, int) else str(p) for p in x["loc"]), x["type"], str(x["input"])[:120]]) + "\n")


os.environ.setdefault("TEST_LOG", "debug")
SECRETS = {"0123456789abcdef" * 2}


def logs_in(folder):
    found = [os.path.join(place, name) for place, _, names in os.walk(folder) for name in names if name.startswith("userbot_api.log")]
    return {path: open(path, encoding="utf-8", errors="replace").read() for path in found}


def no_secrets(name, world):
    people = world.people.values() if world else []
    secrets = SECRETS | {one.phone for one in people if len(one.phone) > 6} | {one.token.split(":")[1] for one in people if one.token}
    for path, text in logs_in(os.path.join(RUNS, name)).items():
        found = [text[max(at - 80, 0):at + 80] for at in (text.find(secret) for secret in secrets) if at >= 0]
        same(found, [], f"secrets in {path}")


class Program:
    def __init__(self, name, world, **settings):
        self.world, self.folder = world, os.path.join(RUNS, name)
        shutil.rmtree(self.folder, ignore_errors=True)
        os.makedirs(self.folder)
        self.write(**settings)
        self.http = httpx.AsyncClient(timeout=70, limits=httpx.Limits(max_connections=500))
        self.process = None

    def write(self, text="", **settings):
        lines = [f"{k}={v}" for k, v in {"API_ID": 12345, "API_HASH": "0123456789abcdef" * 2, "PORT": 8090, "CONNECTIONS": 2, **settings}.items()]
        with open(self.folder + "/.env.new", "w") as f:
            f.write("\n".join(lines) + "\n" + text)
        os.rename(self.folder + "/.env.new", self.folder + "/.env")

    def log(self):
        names = [n for n in os.listdir(self.folder) if n.startswith("userbot_api.log")]
        return "".join(open(f"{self.folder}/{n}").read() for n in sorted(names, reverse=True))

    async def change(self, text="", **settings):
        before = self.log().count("changed settings are")
        self.write(text, **settings)
        for _ in range(100):
            await asyncio.sleep(0.05)
            if self.log().count("changed settings are") > before:
                return
        raise Wrong("the program does not notice new settings")

    async def start(self, **more):
        out = open(self.folder + "/console.txt", "a")
        self.process = subprocess.Popen([os.path.join(HERE, "userbot_api")], cwd=self.folder, stdout=out, stderr=out, env={**os.environ, "TRUST_KEY": telegram.TRUST, **more})
        for _ in range(200):
            try:
                await self.http.get(API + "/")
                return self
            except httpx.TransportError:
                await asyncio.sleep(0.02)
        raise Wrong("the program does not start: " + open(self.folder + "/console.txt").read()[-500:])

    async def stop(self, how=signal.SIGTERM):
        if self.process:
            self.process.send_signal(how)
            began = time.time()
            while self.process.poll() is None:
                if time.time() - began > 8:
                    self.process.kill()
                    raise Wrong("the program does not stop")
                await asyncio.sleep(0.01)
            code, self.process = self.process.returncode, None
            if how == signal.SIGTERM:
                same(code, 0, "exit code")

    async def ask(self, path, good=True, **more):
        answer = (await self.http.post(API + path, **more)).json()
        strict(path.split("/")[-1], answer)
        if good and not answer["ok"]:
            raise Wrong(f"{path} {str(more)[:200]}: {answer}")
        if answer["ok"] and path.startswith(("/user", "/bot")) and "/raw/" not in path:
            shapes.answer(path.split("/")[-1], answer["result"])
        return answer["result"] if good else answer

    async def login(self, person):
        state = await self.ask("/login", data={"phone_number": "+" + person.phone})
        state = await self.ask("/login", data={"login": state["login"], "code": self.world.codes[person.phone][0]})
        has(state, {"state": "ready", "user": {"id": person.id}}, "login")
        return User(self, state["token"], person)


class User:
    def __init__(self, program, token, person):
        self.program, self.token, self.person, self.offset = program, token, person, 0
        SECRETS.add(token.split(":")[1])

    async def __call__(self, method, good=True, /, **params):
        return await self.program.ask(f"/user{self.token}/{method}", good, json=params)

    async def refused(self, method, code, what, /, **params):
        answer = await self(method, False, **params)
        same((answer["ok"], answer.get("error_code"), answer.get("description")), (False, code, what), method)
        return answer

    async def updates(self, wanted=1, limit=5.0, **more):
        out, end = [], time.time() + limit
        while len(out) < wanted and time.time() < end:
            got = await self("getUpdates", offset=self.offset, timeout=1, **more)
            for u in got:
                self.offset = u["update_id"] + 1
            out += got
        return out


async def world_and_program(name, *people, seed=1, **settings):
    world = World(seed)
    for person in people:
        world.add(person)
    await world.start()
    return world, await Program(name, world, **settings).start()


def anna(**more):
    return Person(1001, "15550001001", name="Anna", username="anna_a", **more)


def ben(**more):
    return Person(1002, "15550001002", name="Ben", username="ben_b", **more)


@test
async def login_code():
    a, b = anna(dc=4), ben()
    world, program = await world_and_program("login_code", a, b)
    has(await program.ask("/login", False), {"ok": False, "error_code": 400})
    has(await program.ask("/login", False, data={"phone_number": "123"}), {"error_code": 400, "description": "Bad Request: the phone number is wrong; give it with the country code."})
    state = await program.ask("/login", json={"phone_number": "+1 (555) 000-1001"})
    has(state, {"state": "code", "sent_by": "app", "length": 5, "resend_by": "sms", "resend_after": 60})
    login = state["login"]
    has(await program.ask("/login", False, data={"login": login, "code": "99999"}), {"error_code": 400, "description": "Bad Request: the code is wrong."})
    has(await program.ask("/login", data={"login": login, "resend": "true"}), {"state": "code", "sent_by": "sms"})
    has(await program.ask("/login", False, data={"login": login, "password": "x"}), {"error_code": 400})
    state = await program.ask("/login", data={"login": login, "code": "5-4-3 21"})
    has(state, {"state": "ready", "user": {"id": 1001, "is_bot": False, "first_name": "Anna", "username": "anna_a"}})
    has(await program.ask("/login", data={"login": login}), {"state": "ready", "token": state["token"]})
    same(state["token"].split(":")[0], "1001")
    same(len(state["token"].split(":")[1]), 35)
    me = User(program, state["token"], a)
    has(await me("getMe"), {"id": 1001, "first_name": "Anna", "is_bot": False, "can_join_groups": True, "supports_inline_queries": False})
    other = await program.ask("/login", data={"phone_number": "15559999999"})
    has(await program.ask("/login", False, data={"login": other["login"], "code": "12345"}), {"error_code": 400, "description": "Bad Request: this phone number has no Telegram account."})
    has(await program.ask("/login", False, data={"login": "nothing", "code": "1"}), {"error_code": 400})
    text = open(program.folder + "/userbot_api.log").read() + open(program.folder + "/console.txt").read()
    assert state["token"].split(":")[1] not in text and "15550001001" not in text, "secrets in the log"
    for name, mode in (("accounts", "0o700"), ("accounts/1001.db", "0o600"), ("accounts.key", "0o600")):
        same(oct(os.stat(f"{program.folder}/{name}").st_mode & 0o777), mode, name)
    return world, program


@test
async def login_password():
    a = anna(password="päss 1 ")
    world, program = await world_and_program("login_password", a)
    state = await program.ask("/login", data={"phone_number": a.phone})
    state = await program.ask("/login", data={"login": state["login"], "code": "12345"})
    has(state, {"state": "password", "hint": "the usual"})
    has(await program.ask("/login", False, data={"login": state["login"], "password": "wrong"}), {"error_code": 400, "description": "Bad Request: the password is wrong."})
    world.refuse["auth.checkPassword"] = [400, "SRP_ID_INVALID", 1]
    state = await program.ask("/login", data={"login": state["login"], "password": "päss 1 "})
    has(state, {"state": "ready"})
    has(await User(program, state["token"], a)("getMe"), {"id": 1001})
    return world, program


@test
async def login_qr():
    a, b, c = anna(dc=5), ben(password="pw"), Person(1003, "15550001003")
    world, program = await world_and_program("login_qr", a, b, c)
    world.qr_life = 2
    raw = lambda url: base64.urlsafe_b64decode(url.split("token=")[1] + "==")
    state = await program.ask("/login", data={"qr": "true"})
    same(state["state"], "qr")
    fresh = await program.ask("/login", data={"login": state["login"], "timeout": 10})
    assert fresh["url"] != state["url"], "the code must be renewed"
    world.qr_life = 30
    fresh = await program.ask("/login", data={"login": state["login"], "timeout": 10})
    waiting = asyncio.create_task(program.ask("/login", data={"login": state["login"], "timeout": 20}))
    await asyncio.sleep(0.2)
    world.scan(raw(fresh["url"]), a)
    began = time.time()
    has(await waiting, {"state": "ready", "user": {"id": 1001}})
    assert time.time() - began < 3, "too slow after the scan"
    state = await program.ask("/login", data={"qr": "1"})
    world.scan(raw(state["url"]), b)
    state = await program.ask("/login", data={"login": state["login"], "timeout": 20})
    has(state, {"state": "password"})
    has(await program.ask("/login", data={"login": state["login"], "password": "pw"}), {"state": "ready", "user": {"id": 1002}})
    return world, program


def logged_in(world, person, dc=2):
    key = telegram.Key(os.urandom(256), dc)
    key.person = person
    world.keys[key.id] = key
    return key, session_text(key, person)


def session_text(key, person, api_id=12345):
    return base64.urlsafe_b64encode(struct.pack(">BI?256sQ?", key.dc % 10000, api_id, key.dc > 10000, key.whole, person.id, bool(person.token))).decode().rstrip("=")


@test
async def session_exported():
    a, b = anna(dc=3), ben()
    bot = Person(7001, name="Balance", username="balance_bot", token="7001:AAbbccddeeffgghhiijjkkllmmnnooppqqr")
    world, program = await world_and_program("session_exported", a, b, bot)
    user = await program.login(a)
    text = await user("exportSessionString")
    key = next(k for k in world.keys.values() if k.person is a)
    same(text, session_text(key, a), "the format of Pyrogram and Kurigram")
    again = await program.ask("/login", data={"session": text})
    same([again["state"], again["token"], again["user"]["id"]], ["ready", user.token, a.id], "a login that is already here")
    same(world.calls["users.getUsers"], 0, "nothing has to be asked for it")
    robot = await program.ask("/login", data={"bot_token": bot.token})
    of_bot = User(program, robot["token"], bot)
    strings = {a.id: text, bot.id: await of_bot("exportSessionString")}
    same(strings[bot.id], session_text(next(k for k in world.keys.values() if k.person is bot), bot))
    for who, person in ((user, a), (of_bot, bot)):
        same(await who("exportSessionString", remove=True), strings[person.id])
        has(await who("getMe", False), {"error_code": 401})
        same([n for n in os.listdir(program.folder + "/accounts") if n.startswith(str(person.id))], [], "the login is not kept here")
        same([world.calls["auth.logOut"], sum(k.person is person for k in world.keys.values())], [0, 1], "it goes on at Telegram")
        state = await program.ask("/login", data={"session": strings[person.id]})
        has(state, {"state": "ready", "user": {"id": person.id, "is_bot": person is bot}})
        back = User(program, state["token"], person)
        same((await back("sendMessage", chat_id="@ben_b", text="back"))["text"], "back")
        same(await back("exportSessionString"), strings[person.id])
    said = "".join(open(os.path.join(program.folder, n)).read() for n in os.listdir(program.folder) if n.startswith("userbot_api.log"))
    same([s for s in strings.values() if s in said or s[20:60] in said], [], "no session string in the log")
    await program.change(SESSION_STRINGS="no")
    has(await back("exportSessionString", False), {"error_code": 403})
    return world, program


@test
async def session_strings():
    world, counter, folder, a, b, c, (bot,), room, news = robots("session_strings")
    await world.start()
    for person in (a, bot):
        key, text = logged_in(world, person)
        for lib, *more in (["telegram_userbot_api"], ["telegram_userbot_api.compat"], ["telegram_userbot_api.compat", "leave"], ["pyrogram"], ["telegram_userbot_api.compat"]):
            talk = Talk(folder, "session_check.py", lib, text, *more, API_ID="", API_HASH="")
            talk.command[0] = sys.executable if lib == "pyrogram" else PYTHON
            await talk.start()
            found = await talk.until("done", seconds=30)
            same([found[:4], await talk.end()], [[person.id, person is bot, f"with {lib}", text], 0])
            same([line for line in talk.said if "nauthorized" in line or "WARN" in line], [], lib)
            same(found[4], "leave" not in more and lib != "telegram_userbot_api", "connected")
            if more or not lib.endswith("compat"):
                await until(lambda: not any(s.conn for s in world.sessions.values() if s.key is key), "still connected")
        same([key.person is person, world.calls["auth.logOut"], world.calls["auth.importBotAuthorization"]], [True, 0, 0], "the login lives on")
        for pid in engines(folder):
            os.kill(pid, signal.SIGTERM)
        await until(lambda: not any(s.conn for s in world.sessions.values() if s.key is key), "still connected")
        for turn in range(2 if shutil.which(NODE) else 0):
            os.makedirs(folder + "/node_modules", exist_ok=True)
            with contextlib.suppress(FileExistsError):
                os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk = Talk(folder, "session_check.mjs", text, API_ID="", API_HASH="")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, "session_check.mjs"), folder)]
            await talk.start()
            same([await talk.until("done"), await talk.end()], [[person.id, person is bot, "with JavaScript", text], 0])
            same(sum("Logged in as" in line for line in talk.said), 1 - turn, "logged in once")
    return world, None


async def placed(folder, script, text, *given, **env):
    talk = Talk(folder, script, *given, API_ID="12345", API_HASH="0123456789abcdef" * 2, USERBOT_API_FOLDER="", XDG_DATA_HOME=folder + "/usual", HOME=folder, **env)
    if script.endswith(".mjs"):
        talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, script), folder)]
    elif given[0] == "pyrogram":
        talk.command[0] = sys.executable
    await talk.start()
    number, found = await talk.until("done", seconds=30)
    same((number, await talk.end()), (1001, 0), "\n".join(talk.said))
    for path in found:
        same(open(path, "rb").read(), open(folder + "/photo.jpg", "rb").read(), path)
    return [os.path.relpath(path, folder) for path in found]


@test
async def own_places():
    world, counter, folder, a, *_ = robots("own_places")
    await world.start()
    _, text = logged_in(world, a)
    paths = ["", "x.bin", "deep/", "deep/y.bin", folder + "/far/", folder + "/far/z.bin"]
    wanted = {}
    for lib in ("pyrogram", "telegram_userbot_api.compat"):
        place = f"{folder}/{lib}"
        os.makedirs(place)
        wanted[lib] = [path.removeprefix(lib) for path in await placed(folder, "places_check.py", text, lib, "shop", json.dumps({"session_string": text, "workdir": place}), json.dumps(paths))]
        shutil.rmtree(folder + "/far")
    same(wanted["telegram_userbot_api.compat"], wanted["pyrogram"], "the same places as in Kurigram")
    os.makedirs(folder + "/node_modules", exist_ok=True)
    os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
    ways = [("places_check.py", ["telegram_userbot_api"], "download_dir", "session_string"), ("places_check.py", ["telegram_userbot_api.compat"], "download_dir", "session_string")]
    ways += [("places_check.mjs", [], "downloadDir", "sessionString")] if shutil.which(NODE) else []
    for script, lib, loads, session in ways:
        own = lib == ["telegram_userbot_api.compat"]

        async def ends():
            for pid in [pid for place in ("one", "two", "three", "telegram_userbot_api.compat") for pid in engines(folder, f"/{place}/telegram_userbot_api")]:
                os.kill(pid, signal.SIGTERM)
            await until(lambda: not world.conns, "still connected")
        await ends()
        go = lambda name, about, paths: placed(folder, script, text, *lib, name, json.dumps(about), json.dumps(paths))
        first = await go("shop", {session: text, "workdir": folder + "/one", loads: folder + "/loads"}, paths)
        same(first, ["loads/photo.jpg", "loads/x.bin", "loads/deep/photo.jpg", "loads/deep/y.bin", "far/photo.jpg", "far/z.bin"])
        await ends()
        same(os.path.isdir(folder + ("/one/telegram_userbot_api/accounts" if own else "/one/shop/accounts")), True)
        os.rename(folder + "/one", folder + "/two")
        same(await go("shop", {"workdir": folder + "/two", loads: "~/loads/more"}, [""]), ["loads/more/photo.jpg"])
        await ends()
        await go(folder + "/three/shop", {session: text}, [folder + "/far/again"])
        await ends()
        await go("~/three/shop", {}, [folder + "/far/again"])
        await ends()
        same(sorted(os.listdir(folder + "/three")), ["telegram_userbot_api"] if own else ["shop"])
        same([name for name in ("usual", "~", "one") if os.path.exists(f"{folder}/{name}")], [], "nothing in other places")
        for name in ("two", "three", "loads", "far"):
            shutil.rmtree(f"{folder}/{name}")
    same(world.calls["auth.logOut"], 0)
    return world, None


@test
async def kurigram_side_by_side():
    world, counter, folder, a, b, c, (bot,), room, news = robots("kurigram_side_by_side")
    trio = world.add(Group(301, "Trio", [a, b, bot]))
    world.add(Person(1004, "15550001004", name="Dora", username="dora_d"))
    address = "https://pictures.example.com/"
    world.pages = {address + "one.jpg": os.urandom(30_000), address + "two.jpg": os.urandom(40_000)}
    film = {"_": "documentAttributeVideo", "duration": 3, "w": 9, "h": 9}
    sound = {"_": "documentAttributeAudio", "duration": 3}
    called = lambda name: {"_": "documentAttributeFilename", "file_name": name}
    photos = [world.keep("photo", os.urandom(20_000), 2) for _ in range(5)]
    for file, letters in zip(photos, ("mxy", "mxyw", "mx", "sm", "s")):
        file.letters = letters
    shown = photos + [world.keep("document", os.urandom(700), 2, mime, about, thumb) for mime, about, thumb in (
        ("video/mp4", [film], b"small"), ("video/mp4", [film, {"_": "documentAttributeAnimated"}], b"small"), ("video/mp4", [{**film, "round_message": True}], None),
        ("audio/mpeg", [sound], None), ("audio/ogg", [{**sound, "voice": True}], None), ("application/pdf", [], b"small"),
        ("image/webp", [{"_": "documentAttributeSticker", "alt": "x", "stickerset": {"_": "inputStickerSetEmpty"}}, {"_": "documentAttributeImageSize", "w": 9, "h": 9}], None),
        ("video/mp4", [{**film, "supports_streaming": True, "video_codec": "h264"}, called("a.mp4")], b"small"), ("video/mp4", [film, {"_": "documentAttributeAnimated"}, called("b.mp4")], None),
        ("audio/mpeg", [{**sound, "title": "One", "performer": "Two"}, called("c.mp3")], b"small"), ("audio/ogg", [{**sound, "voice": True, "waveform": base64.b64encode(bytes(range(63))).decode()}], None),
        ("application/pdf", [called("d.pdf")], None), ("video/webm", [{"_": "documentAttributeSticker", "alt": "y", "stickerset": {"_": "inputStickerSetEmpty"}}, film, called("e.webm")], None),
        ("application/x-tgsticker", [{"_": "documentAttributeSticker", "alt": "z", "stickerset": {"_": "inputStickerSetEmpty"}}, {"_": "documentAttributeImageSize", "w": 9, "h": 9}, called("f.tgs")], None))]
    page = {"_": "webPage", "id": 77, "url": "https://example.com/a", "display_url": "example.com/a", "hash": 0, "type": "article", "site_name": "Example", "title": "A", "description": "About it", "author": "Ann"}
    point = {"_": "geoPoint", "long": 4.5, "lat": 52.25, "access_hash": 1}
    words = lambda text: {"_": "textWithEntities", "text": text, "entities": []}
    others = [("see https://example.com/a", {"_": "messageMediaWebPage", "webpage": {**page, **more}, **how}) for more, how in (({}, {}), ({"has_large_media": True, "photo": photos[0].show(bot)}, {"force_large_media": True}), ({"document": shown[6].show(bot)}, {"force_small_media": True, "manual": True, "safe": True}))]
    others += [("https://example.com/a", {"_": "messageMediaWebPage", "webpage": {"_": kind, "id": 78, **more}}) for kind, more in (("webPageEmpty", {"url": "https://example.com/a"}), ("webPagePending", {"url": "https://example.com/a", "date": 1700000000}), ("webPageEmpty", {}))]
    others += [("", {"_": "messageMediaContact", "phone_number": "15550009", "first_name": "Eve", "last_name": "E", "vcard": "", "user_id": 0}), ("", {"_": "messageMediaGeo", "geo": point}), ("", {"_": "messageMediaDice", "value": 4, "emoticon": "🎲"}),
               ("", {"_": "messageMediaGeoLive", "geo": point, "period": 600, "heading": 90}), ("", {"_": "messageMediaVenue", "geo": point, "title": "Here", "address": "Street 1", "provider": "foursquare", "venue_id": "v1", "venue_type": "food/cafe"}),
               ("", {"_": "messageMediaVenue", "geo": point, "title": "There", "address": "Street 2", "provider": "gplaces", "venue_id": "g1", "venue_type": "bar"}),
               ("", {"_": "messageMediaPoll", "poll": {"_": "poll", "id": 9, "question": words("Which?"), "answers": [{"_": "pollAnswer", "text": words(one), "option": base64.b64encode(one.encode()).decode()} for one in ("a", "b")], "hash": 0}, "results": {"_": "pollResults", "total_voters": 0}})]
    room.more["photo"] = {"_": "chatPhoto", "photo_id": shown[0].id, "dc_id": 2}
    from pyrogram import filters, types
    fields = {name: [one for one in inspect.signature(getattr(types, name).__init__).parameters if one not in ("self", "client")] for name in ("Message", "Animation", "Audio", "Document", "Photo", "Sticker", "Video", "VideoNote", "Voice", "WebPage", "Contact", "Location", "Venue", "Dice", "Poll", "PollOption", "MessageEntity", "FormattedText")}
    with open(folder + "/known.json", "w") as known:
        json.dump([fields, sorted(name for name, one in vars(filters).items() if isinstance(one, filters.Filter) and name not in ("admin", "linked_channel"))], known)
    await world.start()
    key, text = logged_in(world, bot)
    found, ids, back, loaded = {}, "{}", {}, {}
    for lib in ("pyrogram", "telegram_userbot_api.compat"):
        talk = Talk(folder, "kurigram_check.py", lib, text, ids, API_ID="", API_HASH="")
        talk.command[0] = sys.executable if lib == "pyrogram" else PYTHON
        await talk.start()
        await talk.until("up", seconds=30)
        world.say(b, bot, "hi")
        world.post(room, a, "/peers 1001")
        world.in_group(trio, a, "/peers 1001")
        world.say(a, bot, f"/peers 1001 1002 1003 7001 {TEAM} {TRIO} -302 {-BASE - 999}")
        await talk.until("peers", 3)
        turns = [("FLOOD_WAIT_1", 1, ""), ("FLOOD_WAIT_11", 1, ""), ("FLOOD_PREMIUM_WAIT_1", 1, ""), ("SLOWMODE_WAIT_1", 1, ""), ("FLOOD_WAIT_2", 1, " sleep_threshold=1"), ("FLOOD_WAIT_1", 2, " sleep_threshold=-1"), ("FLOOD_WAIT_1", 1, " sleep_threshold=0")]
        for number, (trouble, times, how) in enumerate(turns, 1):
            world.refuse["updates.getState" if how else "messages.sendMessage"] = [420, trouble, times]
            world.say(a, bot, "/send" + how)
            await talk.until("sent", number)
        world.say(a, bot, f"/rawpeers {TEAM} 1002")
        same(await talk.until("rawpeers"), [501, [501], 1002, [1002, bot.id]], lib)
        world.say(a, bot, "/shared one two")
        await talk.until("shared")
        world.say(a, bot, f"/member {TEAM}:1002 {TEAM}:1004 {TRIO}:1002 {TRIO}:1004 {TEAM}:{bot.id}")
        await talk.until("member")
        for file in shown:
            world.say(a, bot, "", media=telegram.Shown(file))
        for text_of, media in others:
            world.say(a, bot, text_of, media=media)
        for text_of, at in (("plain words", 0), ("plain 😀 see https://example.com/b", 13), ("plain example.com", 6), ("plain (https://example.com/d). And http://localhost/e", 7)):
            world.say(a, bot, text_of, entities=[{"_": "messageEntityUrl", "offset": at, "length": len(text_of.encode("utf-16-le")) // 2 - at}] if at else [])
        world.say(a, bot, "plain http://localhost/x https://example.com/code?a=1,", entities=[{"_": "messageEntityCode", "offset": 6, "length": 48}])
        world.say(a, bot, "https://example.com/c", media=telegram.Shown(photos[1]), entities=[{"_": "messageEntityUrl", "offset": 0, "length": 21}])
        world.say(a, bot, "bold", media=telegram.Shown(photos[0], spoiler=True), entities=[{"_": "messageEntityBold", "offset": 0, "length": 4}], noforwards=True, grouped_id=5)
        await talk.until("fields", len(shown) + len(others) + 7, seconds=20)
        talk.notes["ids"].sort()
        talk.notes["fields"] = [one[1:] for one in sorted(talk.notes["fields"])]
        world.say(a, bot, f"/look {TEAM}")
        await talk.until("look")
        before = {name: world.calls[name] for name in ("link", "upload.saveFilePart")}
        world.say(a, bot, "/links " + address)
        await talk.until("links")
        loaded[lib] = [world.calls[name] - count for name, count in before.items()]
        if lib == "pyrogram":
            world.say(a, bot, "/files")
            ids = json.dumps(await talk.until("files", seconds=30))
            same(await talk.end(), 0)
            await until(lambda: not any(s.conn for s in world.sessions.values() if s.key is key), "still connected")
            talk.notes.pop("files")
            found[lib] = dict(talk.notes)
            talk = Talk(folder, "kurigram_check.py", lib, text, ids, API_ID="", API_HASH="")
            talk.command[0] = sys.executable
            await talk.start()
            await talk.until("up", seconds=30)
        world.say(a, bot, "/again")
        found.setdefault(lib, talk.notes)["again"] = [await talk.until("again", seconds=30)]
        if lib != "pyrogram":
            world.say(a, bot, "/files")
            back = await talk.until("files", seconds=30)
            talk.notes.pop("files")
        same(await talk.end(), 0)
        for pid in engines(folder):
            os.kill(pid, signal.SIGTERM)
        await until(lambda: not any(s.conn for s in world.sessions.values() if s.key is key), "still connected")
    talk = Talk(folder, "kurigram_check.py", "pyrogram", text, json.dumps(back), API_ID="", API_HASH="")
    talk.command[0] = sys.executable
    await talk.start()
    await talk.until("up", seconds=30)
    world.say(a, bot, "/again")
    reread = {one[0]: one[1:] for one in await talk.until("again", seconds=30) if one[1] is not True}
    same(await talk.end(), 0)
    from pyrogram.file_id import FileId
    behind = {kind: world.files[FileId.decode(name).media_id] for kind, name in back.items()}
    wanted = {kind: file.thumb if kind == "thumbnail" else file.data for kind, file in behind.items()}
    same(reread, {kind: [len(data), hashlib.sha1(data).hexdigest()] for kind, data in wanted.items()}, "Kurigram reads the names of this package")
    old, new = found["pyrogram"], dict(found["telegram_userbot_api.compat"])
    with open(folder + "/found.json", "w") as out:
        json.dump(found, out, indent=1)
    (*theirs, is_same), (*ours, is_same_here) = (notes.pop("names")[0] for notes in (old, new))
    same([is_same, is_same_here], [True, True], "ChatPrivileges is another name")
    same({part: sorted({*words} - {*dict(ours)[part]}) for part, words in theirs}, {"types": [], "enums": [], "handlers": [], "errors": []}, "classes that Kurigram has and this package has not")
    same([one[0] for one in new["shared"][0]], [0, 2, 4, 6, 7, 8, 104, 106, 107, 108], "handlers with the same conditions")
    same([one[1:3] for one in new["member"][0]], [["ChatMemberStatus.MEMBER"], ["UserNotParticipant", True], ["ChatMemberStatus.MEMBER"], ["UserNotParticipant", True], ["ChatMemberStatus.ADMINISTRATOR"]])
    same(loaded, dict.fromkeys(found, [4, 0]), "Telegram fetches pictures from links, nothing is uploaded")
    same([one[0] for one in new["links"][0]], [30_000, 30_000, 40_000, 40_000])
    for notes in (old, new):
        for _, whole, _ in notes["fields"]:
            if "web_page" in whole:
                [whole["web_page"].pop(name, None) for name in ("manual", "safe")]
            if whole.get("video", {}).get("file_name", "").startswith("video_"):
                whole["video"]["file_name"] = "from the date"
    for name in sorted({*old, *new}):
        same(new.get(name), old.get(name), name)
    same(new["sent"], [["told", 1], [["FloodWait", 11], 0], ["told", 1], [["SlowmodeWait", 1], 0], [["FloodWait", 2], 0], ["State", 2], [["FloodWait", 1], 0]])
    same(new["peers"][-1][0], ["InputPeerUser", {"user_id": 1001, "access_hash": 1001 * 7 + 7001}])
    return world, None


@test
async def usual_file_ids():
    from pyrogram.file_id import FileId, FileType, ThumbnailSource
    world, program, me, b = await pair("usual_file_ids")
    room = world.add(Room(501, "Team", username="team_room"))
    me.person.rooms |= {501}
    get = lambda name, how="GET", **headers: program.http.request(how, f"{API}/file/user{me.token}/{name if '/' in name else 'any/' + name}", headers=headers)
    refused = "Bad Request: wrong file identifier/HTTP URL specified"

    def usual(file, kind, minor, **more):
        return FileId(file_type=kind, dc_id=file.dc, media_id=file.id, access_hash=file.id * 11 + 1001, file_reference=file.reference(), volume_id=0, local_id=0, **more).encode(minor=minor)

    def as_photo(file, minor, size="x", kind=FileType.PHOTO, source=ThumbnailSource.THUMBNAIL, **more):
        return usual(file, kind, minor, thumbnail_source=source, thumbnail_file_type=FileType.PHOTO, thumbnail_size=size, **more)

    for size in (1, 1000, STEP - 1, STEP, STEP + 1, 5 * STEP, 17 * STEP + 9):
        data = os.urandom(size)
        for minor in (30, 57):
            name = usual(world.keep("document", data, 2 + (minor > 30), "application/zip"), FileType.DOCUMENT, minor)
            about = await me("getFile", file_id=name)
            same("file_size" in about, False)
            for place in (about["file_path"], name):
                answer = await get(place)
                same([answer.status_code, answer.content == data, answer.headers.get("content-length")], [200, True, str(size) if size < STEP else None], (size, minor))
            same([(await get(name, "HEAD")).status_code, (await get(name, Range="bytes=0-0")).content], [200, data[:1] if size < STEP else data])
    picture = world.keep("photo", os.urandom(20000), 2)
    for minor in (30, 32, 57):
        for size, end in (("x", 20000), ("m", 9000), ("s", 900)):
            same((await get(as_photo(picture, minor, size))).content == picture.data[:end], True, (minor, size))
        m = await me("sendPhoto", chat_id=1002, photo=as_photo(picture, minor), caption=str(minor))
        same([m["caption"], m["photo"][-1]["file_size"]], [str(minor), 20000])
        same((await get(as_photo(picture, minor, kind=FileType.CHAT_PHOTO))).content == picture.data, True, "a photo of a profile")
        same((await get(as_photo(picture, minor, "m", FileType.THUMBNAIL))).content == picture.data[:9000], True, "a small photo")
    known = as_photo(picture, 57)
    got = await me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": known, "caption": "first"}, {"type": "photo", "media": known}])
    same([m["photo"][-1]["file_size"] for m in got], [20000, 20000])
    has(await me("editMessageMedia", chat_id=1002, message_id=got[0]["message_id"], media={"type": "photo", "media": known, "caption": "new"}), {"caption": "new"})
    same(await me("setChatPhoto", chat_id="@team_room", photo=known), True)
    for size, source in ((900, ThumbnailSource.CHAT_PHOTO_SMALL), (20000, ThumbnailSource.CHAT_PHOTO_BIG)):
        look = usual(picture, FileType.CHAT_PHOTO, 57, thumbnail_source=source, chat_id=TEAM, chat_access_hash=501 * 3 + 1001)
        same((await get(look)).content == picture.data[:size], True, "the photo of a chat")
        await me.refused("sendPhoto", 400, "Bad Request: can't use file of type chat_photo as photo", chat_id=1002, photo=look)
    clip = world.keep("document", b"clip" * 500, 2, "video/mp4", [{"_": "documentAttributeVideo", "duration": 3, "w": 9, "h": 9}], b"thumb" * 9)
    has(await me("sendVideo", chat_id=1002, video=usual(clip, FileType.VIDEO, 30)), {"video": {"file_size": 2000}})
    has(await me("sendCachedMedia", chat_id=1002, file_id=usual(clip, FileType.VIDEO, 57)), {"video": {"file_size": 2000}})
    same((await get(usual(clip, FileType.THUMBNAIL, 57, thumbnail_source=ThumbnailSource.THUMBNAIL, thumbnail_file_type=FileType.THUMBNAIL, thumbnail_size="m"))).content, b"thumb" * 9)
    await me.refused("sendPhoto", 400, "Bad Request: can't use file of type video as photo", chat_id=1002, photo=usual(clip, FileType.VIDEO, 57))
    for wrong in (known[:-6], known[6:], known[:40], usual(clip, FileType.ENCRYPTED, 57), usual(clip, FileType.SECURE, 57), FileId(file_type=FileType.PHOTO, dc_id=2, url="https://example.com/a.jpg", media_id=1, access_hash=5, thumbnail_source=ThumbnailSource.LEGACY, secret=0).encode(minor=57)):
        await me.refused("sendPhoto", 400, refused, chat_id=1002, photo=wrong)
    compat = files_of_the_layer()
    world.say(b, me.person, "", media=telegram.Shown(picture))
    world.say(b, me.person, "", media=telegram.Shown(clip))
    photo, video = [u["message"] for u in await me.updates(2)]
    names = {photo["photo"][-1]["file_id"]: (picture, picture.data), photo["photo"][0]["file_id"]: (picture, picture.data[:900]), video["video"]["file_id"]: (clip, clip.data), video["video"]["thumbnail"]["file_id"]: (clip, clip.thumb)}
    exact, longer = ({compat.file_id(name, is_bot): about for name, about in names.items()} for is_bot in (True, False))
    for name, (file, _) in {**exact, **longer}.items():
        inside = FileId.decode(name)
        same([inside.media_id, inside.dc_id, inside.access_hash, inside.file_reference], [file.id, file.dc, file.id * 11 + 1001, file.reference()])
        same(compat.file_id(name), name, "a name of Pyrogram stays as it is")
    same([compat.file_id(name, True) for name in ("", "abc", "http://example.com/a.jpg", "@#")], ["", "abc", "http://example.com/a.jpg", "@#"])
    for name, (file, data) in {**exact, **longer}.items():
        same((await get(name)).content == data, True, "the names of the layer")
        has(await me("getFile", file_id=name), {"file_size": len(data) if name in longer else None})
    zoe = world.add(Person(7668905736, "15550001077", name="Zoe"))
    hers = await program.login(zoe)
    name = base64.urlsafe_b64encode(struct.pack("<4B6q", 1, 9, 2, 0, 9215339404959890437, 20767808088464247, 1853153858, zoe.id, -1000470521522, 16418003) + b"\x03jpg\x01c\x00").decode().rstrip("=")
    same(await hers("getFile", file_id=compat.file_id(name)), await hers("getFile", file_id=name), "a name that could be taken for an older one")
    clip.version += 1
    before = len(world.sent)
    picture.version += 1
    await me.refused("sendPhoto", 400, "Bad Request: wrong file_id or the file is temporarily unavailable", chat_id=1002, photo=known)
    same([(await get(known)).status_code, len(world.sent)], [400, before], "too old")
    for name in exact:
        same((await get(name)).status_code, 400, "an old name that does not say where the file is from")
    for name, (file, data) in {**longer, **exact}.items():
        same((await get(name)).content == data, True, "an old name that does, and then the others too")
    await program.change(MAX_DOWNLOAD_MB=2)
    for size, good in ((2_000_000, True), (3 * STEP, False)):
        name = usual(world.keep("document", bytes(size), 2), FileType.DOCUMENT, 57)
        try:
            answer = await get(name)
            done = answer.status_code == 200 and len(answer.content) == size
        except httpx.HTTPError:
            done = False
        same(done, good, f"{size} bytes with a limit of 2 MB")
    return world, program


@test
async def login_session():
    a, b = anna(dc=3), ben()
    world, program = await world_and_program("login_session", a, b)
    key, text = logged_in(world, a, 3)
    first = await program.ask("/login", data={"session": text})
    has(first, {"state": "ready", "user": {"id": 1001}})
    telethon = "1" + base64.urlsafe_b64encode(struct.pack(">B4sH256s", 3, b"\x95\x9a\xaf\x64", 443, key.whole)).decode()
    second = await program.ask("/login", data={"session": telethon})
    same(second["token"], first["token"], "same account, same token")
    has(await program.ask("/login", False, data={"session": "abc"}), {"error_code": 400})
    lost = base64.urlsafe_b64encode(struct.pack(">BI?256sQ?", 3, 1, False, os.urandom(256), a.id, False)).decode().rstrip("=")
    has(await program.ask("/login", False, data={"session": lost}, timeout=60), {"ok": False})
    has(await User(program, first["token"], a)("getMe"), {"id": 1001})
    a.phone_login = await program.login(a)
    same(a.phone_login.token, first["token"], "new login, same token")
    await asyncio.sleep(0.5)
    assert key.person is None, "the old login must be ended"
    has(await a.phone_login("getMe"), {"id": 1001})
    return world, program


@test
async def send():
    a, b, c = anna(), ben(), Person(1003, "1", name="Cleo")
    world, program = await world_and_program("send", a, b, c)
    room, channel = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    group = world.add(Group(301, "Trio", [a, b, c]))
    a.rooms |= {501, 502}
    b.rooms |= {501}
    world.post(channel, None, "old post")
    world.post(room, b, "old message")
    channel.changed = room.changed = 0
    me = await program.login(a)
    m = await me("sendMessage", chat_id="@ben_b", text="  hi <b>bold</b> &amp; <a href='tg://user?id=1001'>me</a>\n", parse_mode="HTML")
    has(m, {"text": "hi bold & me", "outgoing": True, "from": {"id": 1001, "first_name": "Anna"}, "chat": {"id": 1002, "type": "private", "username": "ben_b", "first_name": "Ben"}})
    same(world.sent[-1][1]["entities"], [{"_": "messageEntityBold", "offset": 3, "length": 4}, {"_": "inputMessageEntityMentionName", "offset": 10, "length": 2, "user_id": {"_": "inputUserSelf"}}])
    same(m["entities"][0], {"offset": 3, "length": 4, "type": "bold"})
    m = await me("sendMessage", chat_id=-BASE - 501, text="to *all*", parse_mode="MarkdownV2", disable_notification=True, protect_content="true", link_preview_options={"is_disabled": True})
    has(m, {"text": "to all", "chat": {"id": -BASE - 501, "type": "supergroup", "title": "Team"}, "entities": [{"offset": 3, "length": 3, "type": "bold"}]})
    has(world.sent[-1][1], {"silent": True, "noforwards": True, "no_webpage": True})
    m = await me("sendMessage", chat_id=str(-BASE - 502), text="post", reply_parameters='{"message_id": 1, "quote": "old <i>post</i>", "quote_parse_mode": "HTML"}')
    has(m, {"chat": {"id": -BASE - 502, "type": "channel"}, "sender_chat": {"id": -BASE - 502}})
    has(world.sent[-1][1]["reply_to"], {"reply_to_msg_id": 1, "quote_text": "old post", "quote_entities": [{"_": "messageEntityItalic", "offset": 4, "length": 4}]})
    m = await me("sendMessage", chat_id=-301, text="group")
    has(m, {"chat": {"id": -301, "type": "group", "title": "Trio"}, "from": {"id": 1001}})
    m = await me("sendMessage", chat_id="me", text="note")
    has(m, {"chat": {"id": 1001}})
    await me("sendMessage", chat_id="https://t.me/team_room", text="link", message_thread_id=9)
    has(world.sent[-1][1]["reply_to"], {"reply_to_msg_id": 9})
    await me("sendMessage", chat_id="@team_room", text="x", message_thread_id=9, reply_to_message_id=1)
    has(world.sent[-1][1]["reply_to"], {"reply_to_msg_id": 1, "top_msg_id": 9})
    m = await me("sendMessage", chat_id=1002, text="y", reply_to_message_id=404, allow_sending_without_reply=True)
    assert "reply_to" not in world.sent[-1][1]
    m = await me("sendMessage", chat_id=1002, text="z", reply_to_message_id=1)
    has(m["reply_to_message"], {"message_id": 1, "text": "hi bold & me"})
    await me.refused("sendMessage", 400, "Bad Request: message to be replied not found", chat_id=1002, text="y", reply_to_message_id=404)
    await me.refused("sendMessage", 400, "Bad Request: chat not found", chat_id=99999, text="y")
    await me.refused("sendMessage", 400, "Bad Request: chat not found", chat_id="@nobody", text="y")
    await me.refused("sendMessage", 400, "Bad Request: chat not found", chat_id="@no body", text="y")
    await me.refused("sendMessage", 400, "Bad Request: chat not found", chat_id=-BASE - 999, text="y")
    await me.refused("sendMessage", 400, "Bad Request: chat_id is empty", text="y")
    await me.refused("sendMessage", 400, "Bad Request: message text is empty", chat_id=1002, text=" \n ")
    await me.refused("sendMessage", 400, "Bad Request: message text is empty", chat_id=1002)
    await me.refused("sendMessage", 400, "Bad Request: message is too long", chat_id=1002, text="x" * 4097)
    await me.refused("sendMessage", 400, "Bad Request: can't parse entities: Can't find end tag corresponding to start tag \"b\"", chat_id=1002, text="<b>x", parse_mode="html")
    await me.refused("sendMessage", 400, "Bad Request: unsupported parse_mode", chat_id=1002, text="x", parse_mode="rtf")
    await me.refused("sendMessage", 400, "Bad Request: can't parse reply_parameters JSON object", chat_id=1002, text="x", reply_parameters="{")
    has(await me("sendMessage", False, chat_id=1002, text="x", reply_markup={"inline_keyboard": []}), {"error_code": 400})
    world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_17", 1]
    answer = await me.refused("sendMessage", 429, "Too Many Requests: retry after 17", chat_id=1002, text="x")
    same(answer["parameters"], {"retry_after": 17})
    world.refuse["messages.sendMessage"] = [403, "CHAT_WRITE_FORBIDDEN", 1]
    await me.refused("sendMessage", 400, "Bad Request: not enough rights to send text messages to the chat", chat_id=1002, text="x")
    world.refuse["messages.sendMessage"] = [500, "INTERNAL", 1]
    has(await me("sendMessage", False, chat_id=1002, text="x"), {"error_code": 500})
    base = f"{API}/user{me.token}/sendMessage"
    ways = [
        await program.http.get(base, params={"chat_id": 1002, "text": "way 1 + & ü"}),
        await program.http.post(base, data={"chat_id": 1002, "text": "way 1 + & ü"}),
        await program.http.post(base, files={"chat_id": (None, "1002"), "text": (None, "way 1 + & ü")}),
        await program.http.post(base.replace(":", "%3A").replace("http%3A", "http:").replace("1%3A8090", "1:8090").replace("sendMessage", "SENDMESSAGE"), json={"chat_id": 1002, "text": "way 1 + & ü"}),
        await program.http.post(base.replace("/user", "/bot") + "?chat_id=1002", content='{"text": "way 1 + & ü"}'),
    ]
    for way in ways:
        has(way.json(), {"ok": True, "result": {"text": "way 1 + & ü"}})
    before = len(world.sent)
    many = await asyncio.gather(*[me("sendMessage", chat_id=1002, text=f"n{i}") for i in range(200)])
    same(sorted(m["text"] for m in many), sorted(f"n{i}" for i in range(200)))
    same(len(world.sent) - before, 200)
    same(len({m["message_id"] for m in many}), 200)
    await program.stop()
    await program.start()
    has(await me("sendMessage", chat_id=1002, text="after restart"), {"chat": {"first_name": "Ben"}})
    await asyncio.sleep(0.6)
    same(await me("getUpdates", timeout=0), [], "own messages are not reported")
    return world, program


@test
async def receive():
    a, b, c = anna(), ben(), Person(1003, "1", name="Cleo")
    world, program = await world_and_program("receive", a, b, c)
    room, channel = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    group = world.add(Group(301, "Trio", [a, b, c]))
    a.rooms |= {501, 502}
    b.rooms |= {501}
    world.say(b, a, "before the login")
    me = await program.login(a)
    await asyncio.sleep(0.3)
    waiting = asyncio.create_task(me.updates(1))
    await asyncio.sleep(0.2)
    began = time.time()
    first = world.say(b, a, "hello", entities=[{"_": "messageEntityBold", "offset": 0, "length": 2}, {"_": "messageEntityTextUrl", "offset": 1, "length": 1, "url": "http://x.y/"}])
    got = (await waiting)[0]
    took = time.time() - began
    same(sorted(got), ["message", "update_id"])
    has(got["message"], {"text": "hello", "from": {"id": 1002, "first_name": "Ben", "is_bot": False, "username": "ben_b"}, "chat": {"id": 1002, "type": "private"},
                         "entities": [{"offset": 0, "length": 2, "type": "bold"}, {"offset": 1, "length": 1, "url": "http://x.y/", "type": "text_link"}]})
    print(f"      a message reaches a waiting getUpdates after {took * 1000:.1f} ms")
    world.say(b, a, "short one", short=True)
    has((await me.updates(1))[0]["message"], {"text": "short one", "from": {"id": 1002}, "chat": {"id": 1002, "first_name": "Ben"}})
    world.say(c, a, "short from a stranger", short=True)
    has((await me.updates(1))[0]["message"], {"text": "short from a stranger", "from": {"id": 1003, "first_name": "Cleo"}})
    reply = {"_": "messageReplyHeader", "reply_to_msg_id": first, "quote": True, "quote_text": "ell"}
    world.say(b, a, "answer", reply_to=reply)
    has((await me.updates(1))[0]["message"], {"text": "answer", "reply_to_message": {"text": "hello"}, "quote": {"text": "ell", "position": 0, "is_manual": True}})
    world.say(b, a, "answer 2", reply_to={"_": "messageReplyHeader", "reply_to_msg_id": 77777})
    has((await me.updates(1))[0]["message"], {"reply_to_message": {"message_id": 77777, "chat": {"id": 1002, "first_name": "Ben", "type": "private", "username": "ben_b"}, "date": 0}})
    n, _ = world.post(room, b, "in the room", fwd_from={"_": "messageFwdHeader", "from_id": {"_": "peerChannel", "channel_id": 502}, "date": 5, "channel_post": 44, "post_author": "Ed"})
    has((await me.updates(1))[0]["message"], {"message_id": n, "chat": {"id": -BASE - 501, "type": "supergroup", "username": "team_room"}, "from": {"id": 1002},
        "forward_origin": {"type": "channel", "chat": {"id": -BASE - 502, "type": "channel"}, "message_id": 44, "author_signature": "Ed", "date": 5}})
    world.post(channel, None, "news", post_author="Ed", media={"_": "messageMediaDice", "value": 3, "emoticon": "🎲"}, grouped_id=2 ** 60)
    got = (await me.updates(1))[0]
    has(got["channel_post"], {"chat": {"type": "channel", "title": "News"}, "sender_chat": {"id": -BASE - 502}, "caption": "news", "media_type": "dice", "dice": {"emoji": "🎲", "value": 3}, "media_group_id": str(2 ** 60), "author_signature": "Ed"})
    world.edit(channel, 1, "newer")
    has((await me.updates(1))[0]["edited_channel_post"], {"message_id": 1, "text": "newer"})
    world.edit(room, n, "in the room", hidden=True)
    world.edit(room, n, "changed")
    has((await me.updates(1))[0]["edited_message"], {"message_id": n, "text": "changed"})
    world.in_group(group, c, "three")
    has((await me.updates(1))[0]["message"], {"chat": {"id": -301, "type": "group", "title": "Trio"}, "from": {"id": 1003}})
    world.post(room, b, "", service={"_": "messageActionChatAddUser", "users": [1003]})
    has((await me.updates(1))[0]["message"], {"new_chat_members": [{"id": 1003, "is_bot": False, "first_name": "Cleo"}], "service_type": "ChatAddUser"})
    world.post(room, b, "", service={"_": "messageActionPinMessage"}, reply_to={"_": "messageReplyHeader", "reply_to_msg_id": n})
    has((await me.updates(1))[0]["message"], {"pinned_message": {"message_id": n, "text": "changed"}})
    topic = {"_": "messageReplyHeader", "forum_topic": True, "reply_to_msg_id": 9}
    world.post(room, b, "in a topic", reply_to=topic)
    got = (await me.updates(1))[0]["message"]
    has(got, {"message_thread_id": 9, "is_topic_message": True})
    assert "reply_to_message" not in got
    for i in range(20):
        world.say(a, b, f"typed on the phone {i}")
        await me("sendMessage", chat_id=1002, text=f"by the program {i}")
    got = await me.updates(20)
    same([u["message"]["text"] for u in got], [f"typed on the phone {i}" for i in range(20)], "only what was typed elsewhere")
    has(got[0]["message"], {"outgoing": True, "from": {"id": 1001}, "chat": {"id": 1002}})
    world.delete(room, [n])
    same(await me.updates(1, 0.5), [], "deletions only on request")
    await me("getUpdates", offset=me.offset, allowed_updates=["deleted_messages", "raw"])
    world.delete(room, [n, n + 1])
    got = await me.updates(2)
    same([sorted(u)[0] for u in got], ["raw", "deleted_messages"])
    has(got[1]["deleted_messages"], {"message_ids": [n, n + 1], "chat": {"id": -BASE - 501}})
    world.push(a, {"_": "updateShort", "update": {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOnline", "expires": 1}}, "date": 1})
    got = await me.updates(2, 0.6)
    same([u["raw"]["_"] for u in got], ["updateUserStatus"], "once, although two connections get it")
    await program.stop()
    world.delete(room, [1])
    world.say(b, a, "not wanted")
    await program.start()
    got = await me.updates(4, 2)
    same([sorted(u)[0] for u in got], ["raw", "raw", "deleted_messages"], "the wish is kept after a restart")
    await me("getUpdates", offset=me.offset, allowed_updates="[]")
    world.say(b, a, "wanted")
    same([u["message"]["text"] for u in await me.updates(1)], ["wanted"])
    return world, program


@test
async def get_updates():
    a, b = anna(), ben()
    world, program = await world_and_program("get_updates", a, b)
    me = await program.login(a)
    began = time.time()
    same(await me("getUpdates", timeout=1), [])
    assert 0.9 < time.time() - began < 1.5, "the wait must last one second"
    for i in range(10):
        world.say(b, a, str(i))
    await asyncio.sleep(0.3)
    texts = lambda got: [u["message"]["text"] for u in got]
    got = await me("getUpdates")
    same(texts(got), list("0123456789"))
    same([u["update_id"] for u in got], list(range(got[0]["update_id"], got[0]["update_id"] + 10)))
    same(texts(await me("getUpdates", limit=3)), list("012"))
    same(texts(await me("getUpdates", offset=got[4]["update_id"], limit=2)), list("45"))
    same(texts(await me("getUpdates", offset=-2)), list("89"))
    same(texts(await me("getUpdates", offset=0)), list("89"))
    await program.stop()
    await program.start()
    same(texts(await me("getUpdates")), list("89"), "kept over a restart")
    same(await me("getUpdates", offset=got[9]["update_id"] + 1), [])
    first = asyncio.create_task(me("getUpdates", False, timeout=20))
    await asyncio.sleep(0.2)
    second = asyncio.create_task(me("getUpdates", timeout=20))
    has(await first, {"ok": False, "error_code": 409})
    world.say(b, a, "last")
    got = await second
    same(texts(got), ["last"])
    same((await me("getWebhookInfo"))["pending_update_count"], 1)
    same(await me("deleteWebhook", drop_pending_updates=True), True)
    same(await me("getUpdates"), [])
    await program.stop(signal.SIGKILL)
    await program.start()
    world.say(b, a, "new")
    new = await me.updates(1)
    assert new[0]["update_id"] > got[0]["update_id"], "numbers never go back"
    return world, program


async def traffic(world, a, b, room, stop, texts, pause=0.01):
    n = 0
    while not stop.is_set():
        n += 1
        kind = world.rng.randrange(4)
        text = f"{kind}-{n}"
        if kind == 0:
            world.say(b, a, text)
        elif kind == 1:
            world.say(b, a, text, short=True)
        else:
            world.post(room, b, text)
        texts.append(("room" if kind > 1 else "private", text))
        await asyncio.sleep(pause * world.rng.random() * 2)


def compare(got, texts):
    by = lambda place, rows: [t for p, t in rows if p == place]
    found = [("private" if u["message"]["chat"]["id"] > 0 else "room", u["message"]["text"]) for u in got]
    for place in ("private", "room"):
        wanted, real = by(place, texts), by(place, found)
        missing, more = set(wanted) - set(real), len(real) - len(set(real))
        same((len(missing), more), (0, 0), f"{place}: lost {sorted(missing)[:5]}, twice")
        same(real, wanted, f"{place}: order")


async def lively(name, spoil, seconds=12, **more):
    a, b = anna(), ben()
    world, program = await world_and_program(name, a, b)
    room = world.add(Room(501, "Team"))
    a.rooms.add(501)
    b.rooms.add(501)
    me = await program.login(a)
    await asyncio.sleep(0.3)
    stop, texts, got = asyncio.Event(), [], []

    async def read():
        while True:
            try:
                got.extend(await me.updates(1, 1))
            except (httpx.TransportError, json.JSONDecodeError):
                await asyncio.sleep(0.05)

    async def trouble():
        while not stop.is_set():
            await spoil(world, program)

    work = [asyncio.create_task(traffic(world, a, b, room, stop, texts, **more)), asyncio.create_task(trouble())]
    reader = asyncio.create_task(read())
    await asyncio.sleep(seconds)
    stop.set()
    await asyncio.gather(*work)
    world.lost_pushes = world.late_pushes = world.lost_answers = 0
    world.muted, world.slice = False, 100
    if not world.servers:
        await world.start()
    end = time.time() + 25
    while len(got) < len(texts) and time.time() < end:
        if world.lost_at_the_end:
            world.say(b, a, "end")
            world.post(room, b, "end")
            texts += [("private", "end"), ("room", "end")]
            world.lost_at_the_end = False
        await asyncio.sleep(0.1)
    await asyncio.sleep(0.5)
    reader.cancel()
    print(f"      {len(texts)} messages, {len(got)} updates, {dict(world.calls)}")
    compare(got, texts)
    return world, program


World.lost_at_the_end = True


@test
async def lossy_pushes():
    async def spoil(world, program):
        world.lost_pushes, world.late_pushes, world.zipped, world.slice = 0.3, 0.3, 0.5, 7
        await asyncio.sleep(0.5)
    return await lively("lossy_pushes", spoil)


@test
async def cut_connections():
    async def spoil(world, program):
        await asyncio.sleep(world.rng.random())
        for conn in list(world.conns):
            if world.rng.random() < 0.7:
                conn.transport.abort()
    return await lively("cut_connections", spoil)


@test
async def killed():
    async def spoil(world, program):
        await asyncio.sleep(0.5 + world.rng.random())
        await program.stop(signal.SIGKILL)
        await asyncio.sleep(world.rng.random() * 0.5)
        await program.start()
    return await lively("killed", spoil)


@test
async def outages():
    async def spoil(world, program):
        await asyncio.sleep(1)
        world.muted = True
        await asyncio.sleep(2.5)
        world.muted = False
        await asyncio.sleep(1)
        await world.stop()
        await asyncio.sleep(2)
        await world.start()
    return await lively("outages", spoil)


@test
async def unheard():
    a, b = anna(), ben()
    world, program = await world_and_program("unheard", a, b)
    me = await program.login(a)
    said, got, going = [], [], True

    async def talk():
        while going:
            said.append(f"line {len(said)}")
            world.say(b, a, said[-1])
            await asyncio.sleep(0.1)

    async def read():
        while going or len(got) < len(said):
            got.extend(u["message"]["text"] for u in await me.updates(1, 1))
    work = [asyncio.create_task(talk()), asyncio.create_task(read())]
    await asyncio.sleep(3)
    for round in range(2):
        before = set(world.conns)
        for conn in before:
            conn.deaf = True
        began = time.time()
        answer = await asyncio.wait_for(me("sendMessage", chat_id=1002, text=f"round {round}"), 25)
        took = time.time() - began
        has(answer, {"text": f"round {round}"})
        same(4 < took < 9, True, f"{took:.1f} s until Telegram hears the program again: in time")
        await until(lambda: not before & world.conns, "a connection stays on which Telegram hears nothing", 5)
        await until(lambda: len(world.conns) == len(before), "a connection does not come back", 5)
        await asyncio.sleep(0.3)
        kept = set(world.conns)
        await asyncio.sleep(7)
        same(set(world.conns), kept, "good connections with many updates stay")
        print(f"      heard again after {took:.1f} s")
    going = False
    await asyncio.wait_for(asyncio.gather(*work), 10)
    same(got, said, "every update once and in order")
    same([q["message"] for to, q in world.sent if q["_"] == "messages.sendMessage"], ["round 0", "round 1"], "messages sent once")
    return world, program


@test
async def late_answers():
    a, b = anna(), ben()
    world, program = await world_and_program("late_answers", a, b)
    me = await program.login(a)
    world.say(b, a, "hello")
    await me.updates(1)
    texts = []

    async def write(text):
        texts.append(text)
        has(await asyncio.wait_for(me("sendMessage", chat_id=1002, text=text), 20), {"text": text})

    async def calm():
        for i in range(20):
            await write(f"soon {len(texts)}")
        return set(world.conns)
    before = await calm()
    world.muted, began = True, time.time()
    asked = asyncio.create_task(write("after the silence"))
    await until(lambda: not before & world.conns, "a dead connection stays", 5)
    took = time.time() - began
    world.muted = False
    await asked
    print(f"      a dead connection is given up after {took:.1f} s, the message was sent after {time.time() - began:.1f} s")
    kept = await calm()
    for round in range(3):
        world.rtt = 1.0
        await write(f"late {round}")
        world.rtt = 0.002
        await asyncio.sleep(1.5)
    same(set(world.conns), kept, "connections stay if an answer takes 1 s")
    same([q["message"] for to, q in world.sent if q["_"] == "messages.sendMessage"], texts, "messages sent once")
    return world, program


def blocked(on, network="4", ports="443,80,5222", how="DROP"):
    subprocess.run(f"{'iptables' if network == '4' else 'ip6tables'} -w -{'I' if on else 'D'} INPUT -p tcp -m multiport --dports {ports} -j {how}".split(), check=True)


def places_of(world, me):
    return {c.here() for c in world.conns if c.session and c.session.key.person is me.person}


async def until(check, what, limit=10.0):
    end = time.monotonic() + limit
    while not check():
        if time.monotonic() > end:
            raise Wrong(f"it never happened: {what}")
        await asyncio.sleep(0.05)


@test
async def repeated_packets():
    a, b = anna(), ben()
    world, program = await world_and_program("repeated_packets", a, b)
    me = await program.login(a)
    await me("getUpdates", allowed_updates=["raw", "message"], timeout=0)
    world.twice = 0.8
    seen = []
    for n in range(1, 61):
        world.push(a, {"_": "updateShort", "update": {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOnline", "expires": n}}, "date": 1})
        if n % 20 == 0:
            m = await me("sendMessage", chat_id="@ben_b", text=f"number {n}")
            same(m["text"], f"number {n}")
            world.drop_all()
            await until(lambda: len(world.conns) >= 2 and all(c.session for c in world.conns), "connected again")
        await asyncio.sleep(0.02)
    await asyncio.sleep(0.5)
    for u in await me.updates(200, limit=2.0):
        if u.get("raw", {}).get("_") == "updateUserStatus":
            seen.append(u["raw"]["status"]["expires"])
    assert world.calls["twice"] > 40, world.calls["twice"]
    same(len(seen), len(set(seen)), "nothing twice")
    assert len(seen) >= 57, seen
    same([text for _, text in ((x[0], x[1]["message"]) for x in world.sent)], ["number 20", "number 40", "number 60"])
    return world, program


@test
async def address_book():
    a, b = anna(), ben()
    world = World()
    world.add(a), world.add(b)
    usual = [telegram.HOMES[2], telegram.SIX[2]]
    world.places = [
        {"dc": 2, "ip": "149.154.167.41", "fixed": True},
        {"dc": 2, "ip": "149.154.167.151", "media": True},
        {"dc": 2, "ip": "149.154.167.222", "port": 80, "hidden": True, "secret": bytes(range(16))},
        {"dc": 2, "ip": "149.154.167.99", "cdn": True},
        {"dc": 2, "ip": "2001:67c:4e8:f002::b"},
    ]
    await world.start()
    program = await Program("address_book", world, LOG_LEVEL="info").start()
    me = await program.login(a)
    await until(lambda: world.calls["help.getConfig"] == 1, "Telegram's addresses are asked for")
    await asyncio.sleep(0.3)
    data = os.urandom(700_000)
    m = await upload(me, "sendDocument", {"document": ("a.bin", data)}, chat_id="@ben_b")
    same(await whole(me, m["document"]["file_id"]) == data, True)
    assert world.calls["media"] > 3, world.calls["media"]
    same(places_of(world, me), {usual[0], "149.154.167.151"})
    world.media_knows = False
    world.shut("149.154.167.151")
    await world.open_place(world.places[1])
    m = await upload(me, "sendDocument", {"document": ("a.bin", data[::-1])}, chat_id="@ben_b")
    same(await whole(me, m["document"]["file_id"]) == data[::-1], True)
    same((await me("getMe"))["id"], a.id)
    world.media_knows = True
    began = time.monotonic()
    world.shut(*usual)
    same((await me("getMe"))["id"], a.id)
    await until(lambda: "149.154.167.41" in places_of(world, me), "the learned address is used")
    print(f"      at another address after {time.monotonic() - began:.1f}s")
    assert time.monotonic() - began < 3
    world.shut("149.154.167.41")
    await until(lambda: "149.154.167.222" in places_of(world, me), "the hidden address is used")
    same(world.calls["transport obfuscated_abridged"] > 0, True)
    await world.open_place(world.places[0])
    await program.stop()
    await program.start()
    same((await me("getMe"))["id"], a.id)
    assert places_of(world, me) <= {"149.154.167.41", "149.154.167.222"}, places_of(world, me)
    same(world.calls["help.getConfig"], 1, "the addresses were kept")
    new = {"dc": 2, "ip": "149.154.167.77", "port": 5222}
    world.places.insert(0, new)
    await world.open_place(new)
    options = world.options()[:1]
    await asyncio.sleep(0.5)
    world.push(a, {"_": "updateShort", "update": {"_": "updateDcOptions", "dc_options": options}, "date": 1})
    await until(lambda: world.calls["help.getConfig"] >= 2, "a new list is asked for after news about addresses")
    world.shut("149.154.167.41", "149.154.167.222")
    await until(lambda: "149.154.167.77" in places_of(world, me), "the address out of the update is used")
    same(world.log, [])
    return world, program


@test
async def side_by_side():
    a, b = anna(), ben()
    world = World()
    world.add(a), world.add(b)
    await world.start()
    program = await Program("side_by_side", world, LOG_LEVEL="info").start()
    me = await program.login(a)
    there = "149.154.167.41"
    run_all = lambda *commands: [subprocess.run(c.split(), check=True) for c in commands]
    run_all("ip link add d0 type dummy", "ip link set d0 up", f"ip route add {there}/32 dev d0", "ip route add 95.161.76.100/32 dev d0")
    dead = {"dc": 2, "ip": there}
    world.places = [dead]
    await asyncio.sleep(0.5)
    world.push(a, {"_": "updateShort", "update": {"_": "updateDcOptions", "dc_options": world.options()}, "date": 1})
    await until(lambda: world.calls["help.getConfig"] >= 2, "a new list is asked for after news about addresses")
    await asyncio.sleep(0.2)
    world.drop_all()
    began = time.monotonic()
    same((await me("getMe"))["id"], a.id)
    took = time.monotonic() - began
    print(f"      a dead address passed in {took:.1f}s")
    assert took < 1.5
    same(places_of(world, me), {telegram.HOMES[2]})
    same(world.log, [])
    return world, program


@test
async def one_network():
    async def spoil(world, program):
        while not world.calls["messages.getDialogs"]:
            await asyncio.sleep(0.1)
        await asyncio.sleep(0.3)
        for ports in ("443", "443,80", "80,5222"):
            blocked(True, "4", ports, "REJECT --reject-with tcp-reset")
            world.drop_all()
            await asyncio.sleep(1.5)
            blocked(False, "4", ports, "REJECT --reject-with tcp-reset")
            for conn in list(world.conns)[::2]:
                conn.transport.abort()
            await asyncio.sleep(1)
    world, program = await lively("one_network", spoil)
    same(world.log, [], "logins in two networks")
    return world, program


@test
async def network_change():
    async def spoil(world, program):
        await asyncio.sleep(1)
        blocked(True)
        began = time.monotonic()
        while not any(c.six() and c.session for c in world.conns):
            await asyncio.sleep(0.2)
            if time.monotonic() - began > 60:
                raise Wrong("IPv4 is dead, the program does not go to IPv6")
        print(f"      over IPv6 after {time.monotonic() - began:.0f}s")
        await asyncio.sleep(3)
        blocked(False)
    return await lively("network_change", spoil, seconds=62)


async def exercise(world, me, b, size=900_000):
    m = await me("sendMessage", chat_id="@ben_b", text="hello")
    same(world.sent[-1][1]["message"], "hello")
    world.say(b, me.person, "a push")
    same([u["message"]["text"] for u in await me.updates(1)], ["a push"])
    for data in (os.urandom(size), os.urandom(3)):
        m = await upload(me, "sendDocument", {"document": ("a.bin", data)}, chat_id=1002)
        same(await whole(me, m["document"]["file_id"]) == data, True, "the file")
    data = os.urandom(size)
    world.say(b, me.person, "", media=telegram.Shown(world.keep("document", data, 4, "", [])))
    same(await whole(me, (await me.updates(1))[0]["message"]["document"]["file_id"]) == data, True, "a file of another data center")


@test
async def transports():
    a, b = anna(), ben()
    world, program = await world_and_program("transports", a, b)
    me = await program.login(a)
    for name in ("abridged", "full", "intermediate", "padded", "obfuscated_abridged", "obfuscated_intermediate", "obfuscated_padded"):
        if name != "abridged":
            await program.change(TRANSPORT=name)
        has(await me("getProxy"), {"transport": name, "is_own": False})
        before = {k: v for k, v in world.calls.items() if k.startswith("transport ")}
        await exercise(world, me, b)
        used = {k for k, v in world.calls.items() if k.startswith("transport ") and v > before.get(k, 0)}
        same(used, {"transport " + name} if name != "abridged" else used, name)
        assert world.calls["transport " + name] > 2, (name, world.calls)
    answer = await me("setProxy", transport="full")
    same(answer, True)
    has(await me("getProxy"), {"transport": "full", "is_own": True})
    await me.refused("setProxy", 400, "Bad Request: transport must be one of: abridged, intermediate, padded, full, obfuscated_abridged, obfuscated_intermediate, obfuscated_padded.", transport="pigeon")
    await program.stop()
    before = world.calls["transport full"]
    await program.start()
    await exercise(world, me, b)
    assert world.calls["transport full"] > before
    return world, program


def own_hosts(folder):
    with open(folder + "/hosts", "w") as file:
        file.write("127.0.0.1 localhost relay.test safe.test\n")
    subprocess.run(["mount", "--bind", folder + "/hosts", "/etc/hosts"], check=True)


KEY = bytes(range(16))
LOGIN = ("me@home", "a:b c%")
FROM = "me%40home:a%3Ab%20c%25@"


def every_proxy(world, cert):
    make = lambda *given, **more: proxies.Proxy(world, *given, cert=cert, **more)
    dd, ee = b"\xdd" + KEY, b"\xee" + KEY
    domain = "www.example.org"
    return {
        "socks4": (make("socks4", 4001, "127.0.1.1"), "socks4://127.0.0.1:4001"),
        "socks4 with a name": (make("socks4", 4002, "127.0.1.2", login=("me", "")), "socks4a://me@localhost:4002"),
        "socks5": (make("socks5", 4003, "127.0.1.3"), "socks5://127.0.0.1:4003"),
        "socks5 with a login": (make("socks5", 4004, "127.0.2.2", login=LOGIN), f"socks5://{FROM}127.0.0.1:4004"),
        "http": (make("http", 4005, "127.0.1.5"), "http://127.0.0.1:4005"),
        "http with a login": (make("http", 4006, "127.0.1.6", login=LOGIN), f"http://{FROM}127.0.0.1:4006"),
        "https": (make("https", 4007, "127.0.1.7", login=LOGIN), f"https://{FROM}safe.test:4007"),
        "mtproxy": (make("mtproxy", 4008, "127.0.1.8", secret=KEY), f"tg://proxy?server=127.0.0.1&port=4008&secret={KEY.hex()}"),
        "mtproxy padded": (make("mtproxy", 4009, "127.0.1.9", secret=dd), f"https://t.me/proxy?server=localhost&port=4009&secret={base64.urlsafe_b64encode(dd).decode().rstrip('=')}"),
        "mtproxy disguised": (make("mtproxy", 4010, "127.0.1.10", secret=ee, domain=domain), f"mtproxy://{(ee + domain.encode()).hex()}@127.0.0.1:4010"),
        "web": (make("web", 443, "127.0.1.11", secret=KEY), f"tg://webproxy?server=relay.test&secret={KEY.hex()}"),
        "web with a path": (make("web", 4013, "127.0.1.13", secret=KEY, path="hid-den/w_y"), f"web://{KEY.hex()}@relay.test:4013/hid-den/w_y"),
        "web padded": (make("web", 4012, "127.0.1.12", secret=dd), f"web://{dd.hex()}@relay.test:4012"),
    }


async def with_proxies(name, people, **settings):
    world = World()
    for person in people:
        world.add(person)
    await world.start()
    program = Program(name, world, **settings)
    own_hosts(program.folder)
    cert = certificate(program.folder, "relay", "-addext", "subjectAltName=DNS:relay.test,DNS:safe.test", "-addext", "basicConstraints=critical,CA:FALSE")
    os.environ["SSL_CERT_FILE"] = cert[0]
    return world, program, every_proxy(world, cert), cert


@test
async def nothing_late():
    a, b = anna(), ben()
    world, program, found, _ = await with_proxies("nothing_late", (a, b))
    proxy, link = found["socks5"]
    await proxy.start()
    await program.start()
    me = await program.login(a)
    await me("getMe")
    old = [c for c in world.conns if c.session and c.session.key.person is a]
    assert old and proxy.exit not in {c.exit() for c in old}
    for conn in old:
        conn.session.key.cancelled = True
    rule = f"DROP ! -s {proxy.exit}"
    blocked(True, how=rule)
    asked = [asyncio.create_task(me("sendMessage", chat_id="me", text=f"number {n}")) for n in range(20)]
    await asyncio.sleep(0.1)
    left = time.monotonic()
    same(await me("setProxy", proxy=link), True)
    await asyncio.sleep(0.2)
    blocked(False, how=rule)
    await asyncio.gather(*asked, return_exceptions=True)
    await me("sendMessage", chat_id="me", text="a last one")
    await asyncio.sleep(3)
    same(sum(c.used_at > left for c in old), 0, "packets of the login over the old way")
    same({c.exit() for c in world.conns if c.session and c.session.key.person is a}, {proxy.exit})
    return world, program


@test
async def every_kind_of_proxy():
    a, b = anna(), ben()
    world, program, all_of_them, cert = await with_proxies("every_kind_of_proxy", (a, b), LOG_LEVEL="info")
    exits = lambda: {c.exit() for c in world.conns}
    me, shown = None, None
    for name, (proxy, link) in all_of_them.items():
        await proxy.start()
        if me is None:
            program.write(PROXY=link, LOG_LEVEL="info")
            await program.start()
            me = await program.login(a)
        else:
            await program.change(PROXY=link, LOG_LEVEL="info")
        began = time.time()
        world.told_proxies.clear()
        await exercise(world, me, b, 700_000)
        same(exits(), {proxy.exit}, name)
        shown = await me("getProxy")
        has(shown, {"is_own": False, "is_connected": True, "transport": "abridged"})
        has(shown["proxies"][0], {"scheme": proxy.kind, "port": proxy.port})
        whole_road = proxy.kind in ("mtproxy", "web")
        same(world.told_proxies, {(shown["proxies"][0]["hostname"], proxy.port)} if whole_road else {(None, None)}, name)
        same(shown["current"], f"{proxy.kind}://{shown['proxies'][0]['hostname']}:{proxy.port}" + ("/" + proxy.path if proxy.path else ""))
        assert KEY.hex() not in json.dumps(shown) and "a:b" not in json.dumps(shown), shown
        checked = await me("checkProxy")
        has(checked[0], {"is_working": True, "proxy": shown["proxies"][0]})
        assert 0 < checked[0]["seconds"] < 2, checked
        print(f"      {name}: {time.time() - began:.1f}s, {dict(proxy.seen)}")
        if proxy.hellos:
            assert all(proxies.real_site_accepts(hello, cert) for hello in proxy.hellos), "a real site refuses the greeting"
            assert len({len(hello) for hello in proxy.hellos}) > 1, "all greetings have the same length"
        for transport in ("intermediate", "padded", "full") if name in ("mtproxy", "mtproxy padded", "web") else ():
            await program.change(PROXY=link, TRANSPORT=transport, LOG_LEVEL="info")
            await exercise(world, me, b, 100_000)
            same(exits(), {proxy.exit}, name)
    log = program.log()
    assert KEY.hex() not in log and "a:b" not in log and "a%3Ab" not in log, "a secret is in the log"
    await program.change(PROXY="direct", LOG_LEVEL="info")
    await exercise(world, me, b, 1000)
    same(exits() <= set(telegram.HOMES.values()), True)
    for proxy, _ in all_of_them.values():
        await proxy.stop()
    return world, program


@test
async def proxy_choice():
    a, b = anna(), ben()
    world, program, found, cert = await with_proxies("proxy_choice", (a, b), LOG_LEVEL="info")
    slow, quick, third = found["socks5"], found["mtproxy disguised"], found["http"]
    slow[0].delay, third[0].delay = 0.4, 0.8
    for proxy, _ in (slow, quick, third):
        await proxy.start()
    links = f"socks5://127.0.0.1:4999 {slow[1]} {quick[1]} {third[1]}"
    program.write(PROXY=links, LOG_LEVEL="info")
    await program.start()
    me = await program.login(a)
    exits = lambda: {c.exit() for c in world.conns if c.session}
    await exercise(world, me, b, 100_000)
    same(exits(), {quick[0].exit}, "the quickest is used")
    await quick[0].stop()
    began = time.time()
    world.say(b, a, "while the proxy is dead")
    while exits() != {slow[0].exit}:
        await asyncio.sleep(0.1)
        if time.time() - began > 60:
            raise Wrong(f"no other proxy is used: {exits()}")
    print(f"      another proxy after {time.time() - began:.0f}s")
    same([u["message"]["text"] for u in await me.updates(1)], ["while the proxy is dead"])
    await exercise(world, me, b, 100_000)
    same(exits(), {slow[0].exit}, "the next quickest is used")
    checked = await me("checkProxy")
    same([c["is_working"] for c in checked], [False, True, False, True])
    assert all(c.get("error") for c in checked if not c["is_working"]), checked
    await slow[0].stop()
    await third[0].stop()
    await asyncio.sleep(3)
    same(exits(), set(), "the program never goes around the proxies")
    began = time.time()
    await program.change(PROXY=f"socks5://127.0.0.1:4999 direct", LOG_LEVEL="info")
    await exercise(world, me, b, 1000)
    print(f"      direct {time.time() - began:.1f}s after the setting was changed")
    return world, program


@test
async def own_proxy():
    a, b = anna(), ben()
    world, program, found, cert = await with_proxies("own_proxy", (a, b), LOG_LEVEL="info", ADMIN_KEY="k" * 20)
    first, second = found["socks5 with a login"], found["mtproxy padded"]
    for proxy, _ in (first, second):
        await proxy.start()
    await program.start()
    exits = lambda person: {c.exit() for c in world.conns if c.session and c.session.key.person is person}
    state = await program.ask("/login", data={"phone_number": "+" + a.phone, "proxy": first[1], "transport": "full"})
    state = await program.ask("/login", data={"login": state["login"], "code": world.codes[a.phone][0]})
    me, other = User(program, state["token"], a), await program.login(b)
    await exercise(world, me, b, 10_000)
    same(exits(a), {first[0].exit})
    assert world.calls["transport full"] and exits(b) <= set(telegram.HOMES.values()), exits(b)
    wanted = {"proxies": [{"scheme": "socks5", "hostname": "127.0.0.1", "port": 4004, "username": "me@home"}], "transport": "full", "is_own": True, "is_connected": True, "current": "socks5://127.0.0.1:4004"}
    same(await me("getProxy"), wanted)
    await program.stop()
    await program.start()
    await exercise(world, me, b, 10_000)
    same(await me("getProxy"), wanted, "after a restart")
    same(await me("setProxy", proxy={"scheme": "mtproxy", "hostname": "localhost", "port": 4009, "secret": "dd" + KEY.hex()}), True)
    await exercise(world, me, b, 10_000)
    same(exits(a), {second[0].exit})
    has(await me("getProxy"), {"proxies": [{"scheme": "mtproxy", "hostname": "localhost", "port": 4009}], "transport": "full"})
    same(await me("setProxy", proxy=[first[1], "direct"], transport="default"), True)
    await exercise(world, me, b, 10_000)
    has(await me("getProxy"), {"transport": "abridged", "is_own": True, "proxies": [wanted["proxies"][0], {"scheme": "direct"}]})
    again = await program.login(a)
    same(again.token, me.token)
    has(await me("getProxy"), {"is_own": True}, "a new login keeps the proxy")
    same(await me("deleteProxy"), True)
    await exercise(world, me, b, 10_000)
    same(await me("getProxy"), {"proxies": [{"scheme": "direct"}], "transport": "abridged", "is_own": False, "is_connected": True, "current": "direct"})
    for given, what in (
        ("socks5://127.0.0.1:0", "the proxy needs a port from 1 to 65535."),
        ("http://127.0.0.1", "the proxy needs a port from 1 to 65535."),
        ("mtproxy://a*c@127.0.0.1:1", "the secret of the proxy must be hex or base64."),
        ("mtproxy://abcd@127.0.0.1:1", "the secret of the proxy has a wrong length."),
        (f"web://{KEY.hex()}@127.0.0.1", "a web proxy needs a host name with a dot in it and a secret that does not begin with ee."),
        ({"hostname": "a.b"}, "the proxy needs a scheme."),
    ):
        await me.refused("setProxy", 400, f"Bad Request: {what}", proxy=given)
    await me.refused("setProxy", 400, "Bad Request: give proxy, transport or both.")
    good, bad = f"socks5://{FROM}127.0.0.1:4004", "socks5://me:wrong@127.0.0.1:4004"
    checked = await me("checkProxy", proxy=[good, bad, "socks5://127.0.0.1:4004", "http://127.0.0.1:4004", "direct"])
    same([c["is_working"] for c in checked], [True, False, False, False, True])
    same([c["error"] for c in checked[1:3]], ["the proxy cannot be used: it refused the username and password.", "the proxy cannot be used: it wants a username and password."])
    same((await program.ask("/admin" + "k" * 20 + "/checkProxy", data={"proxy": second[1]}))[0]["is_working"], True)
    await program.change(PUBLIC="yes", LOG_LEVEL="info", ADMIN_KEY="k" * 20)
    same([(c["is_working"], c["error"]) for c in await me("checkProxy", proxy=good)], [(False, "the proxy cannot be used: addresses inside this server or its network are not allowed.")])
    same((await me("getProxy"))["proxies"], [], "the server's own way is not shown to strangers")
    await me.refused("checkProxy", 400, "Bad Request: proxy is empty")
    log = program.log()
    assert KEY.hex() not in log and "a:b" not in log and "a%3Ab" not in log, "a secret is in the log"
    return world, program


@test
async def refused_catch_up():
    async def spoil(world, program):
        world.lost_pushes = 0.3
        world.refuse["updates.getDifference"] = [500, "INTERDC_2_CALL_ERROR", 2]
        world.refuse["updates.getChannelDifference"] = [420, "FLOOD_WAIT_1", 1]
        await asyncio.sleep(3)
    return await lively("refused_catch_up", spoil)


@test
async def odd_clock():
    async def spoil(world, program):
        await asyncio.sleep(1)
        world.ahead = world.rng.choice([-4000, 0, 400, 100000])
        await asyncio.sleep(1)
        world.salt += 1
        for session in world.sessions.values():
            session.last_id = 0
    return await lively("odd_clock", spoil)


@test
async def sent_once():
    a, b = anna(), ben()
    world, program = await world_and_program("sent_once", a, b)
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="0")
    stop = False

    async def trouble():
        while not stop:
            await asyncio.sleep(world.rng.random() * 0.6)
            world.lost_answers = 0.3
            await asyncio.sleep(0.1)
            world.drop_all()
            world.lost_answers = 0

    task = asyncio.create_task(trouble())
    good = 0
    for i in range(1, 60):
        many = await asyncio.gather(*[me("sendMessage", False, chat_id=1002, text=f"{i}.{k}") for k in range(5)])
        good += sum(m["ok"] for m in many)
        for m in many:
            if not m["ok"]:
                print("     ", m)
    stop = True
    await task
    texts = [q["message"] for _, q in world.sent]
    print(f"      {good} of 295 answered, {dict(world.calls)}")
    same(len(texts), len(set(texts)), "sent twice")
    same(good, 295, "all answered")
    same(len(texts), 296, "sent")
    await asyncio.sleep(1)
    same(await me("getUpdates"), [], "own messages are not reported")
    return world, program


@test
async def too_long():
    a, b = anna(), ben()
    world, program = await world_and_program("too_long", a, b)
    room = world.add(Room(501, "Team"))
    a.rooms.add(501)
    me = await program.login(a)
    world.post(room, b, "known")
    await me.updates(1)
    await program.stop()
    for i in range(250):
        world.say(b, a, str(i))
        world.post(room, b, f"r{i}")
    await program.start()
    got = await me.updates(500, 6)
    texts = [u["message"]["text"] for u in got]
    same([t for t in texts if t[0] != "r"], [str(i) for i in range(250)])
    same([t for t in texts if t[0] == "r"], [f"r{i}" for i in range(250)])
    await program.stop()
    for i in range(20):
        world.say(b, a, str(i))
        world.post(room, b, f"r{i}")
    world.too_long = world.room_too_long = True
    await program.start()
    await asyncio.sleep(1)
    world.say(b, a, "fresh")
    world.post(room, b, "room fresh")
    texts = [u["message"]["text"] for u in await me.updates(12, 4)]
    assert "fresh" in texts and "room fresh" in texts, texts
    room.private = True
    await program.stop()
    world.post(room, b, "hidden")
    await program.start()
    await asyncio.sleep(1)
    world.say(b, a, "still alive")
    same([u["message"]["text"] for u in await me.updates(1)], ["still alive"])
    return world, program


@test
async def gone():
    a, b = anna(), ben()
    world, program = await world_and_program("gone", a, b)
    me = await program.login(a)
    him = await program.login(b)
    key = next(k for k in world.keys.values() if k.person is a)
    key.person = None
    world.drop_all()
    await asyncio.sleep(1)
    has(await me("getMe", False), {"ok": False, "error_code": 401})
    has(await me("sendMessage", False, chat_id=1002, text="x"), {"error_code": 401})
    has(await him("getMe"), {"id": 1002})
    again = await program.login(a)
    same(again.token, me.token, "the token stays")
    for _ in range(4):
        await asyncio.gather(program.login(a), *[me("sendMessage", False, chat_id="@ben_b", text="between") for _ in range(20)])
        await asyncio.sleep(0.2)
        has(await me("getMe"), {"id": 1001})
        await him.updates(100, 0.3)
    has(await me("getMe"), {"id": 1001})
    world.say(b, a, "hello again")
    same([u["message"]["text"] for u in await me.updates(1)], ["hello again"])
    same([u["message"]["outgoing"] for u in await him.updates(1)], [True])
    waiting = asyncio.create_task(him("getUpdates", False, offset=him.offset, timeout=20))
    await asyncio.sleep(0.1)
    same(await him("logOut"), True)
    has(await waiting, {"error_code": 401})
    await him.refused("getMe", 401, "Unauthorized")
    same([k for k in world.keys.values() if k.person is b], [], "logged out at Telegram too")
    await program.stop()
    await program.start()
    await him.refused("getMe", 401, "Unauthorized")
    has(await me("getMe"), {"id": 1001})
    return world, program


async def by_command(program, *lines):
    shutil.copy(os.path.join(HERE, "login"), program.folder)
    if not os.path.exists(program.folder + "/data"):
        os.symlink(".", program.folder + "/data")
    work = await asyncio.create_subprocess_exec("bash", program.folder + "/login", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out, _ = await asyncio.wait_for(work.communicate("".join(line + "\n" for line in lines).encode()), 30)
    return work.returncode, out.decode()


async def refused_account(name, settings={}, **more):
    a, b = anna(**more), ben()
    world, program = await world_and_program(name, a, b, **settings)
    room = world.add(Room(501, "Team"))
    a.rooms.add(501)
    b.rooms.add(501)
    texts = []

    def write(count, what):
        for n in range(count):
            text = f"{what} {n}"
            world.post(room, b, text) if n % 2 else world.say(b, a, text)
            texts.append(("room" if n % 2 else "private", text))
    return a, world, program, texts, write


@test
async def login_again():
    a, world, program, texts, write = await refused_account("login_again", dict(LOGIN_KEY="open-sesame"), password="päss 1 ")
    has(await program.ask("/login", False, data={"phone_number": "+15550001001"}), {"error_code": 403})
    code, out = await by_command(program, "", "123", "+1 555 000 1001", "99999", "", "54321", "wrong", "päss 1 ")
    for text in ("the phone number is wrong", "the code is wrong.", "the password is wrong.", "Logged in: Anna"):
        assert text in out, f"{text!r} is missing in {out}"
    same(code, 0, "exit code")
    me = User(program, out.split("Token: ")[1].strip(), a)
    await asyncio.sleep(0.5)
    write(10, "before")
    got = await me.updates(10)
    key = next(k for k in world.keys.values() if k.person is a)
    key.person = None
    world.refuse["updates.getState"] = [406, "AUTH_KEY_DUPLICATED", 1]
    world.drop_all()
    await asyncio.sleep(1)
    answer = await me("getMe", False)
    has(answer, {"ok": False, "error_code": 401})
    assert "406 AUTH_KEY_DUPLICATED. Log in again" in answer["description"], answer
    write(60, "while refused")
    tries = world.calls["updates.getState"]
    await asyncio.sleep(6)
    same(world.calls["updates.getState"] - tries, 1, "tries with the refused login")
    has(await me("getUpdates", False, offset=me.offset, timeout=0), {"ok": False, "error_code": 503})
    waiting = asyncio.create_task(me("getUpdates", offset=me.offset, timeout=20))
    code, out = await by_command(program, "+15550001001", "12345", "päss 1 ")
    began = time.time()
    same((code, out.split("Token: ")[1].strip()), (0, me.token), "the token stays")
    first = await waiting
    me.offset = first[-1]["update_id"] + 1
    print(f"      first missed message {time.time() - began:.2f}s after the login")
    write(10, "after")
    got += first + await me.updates(len(texts) - len(got) - len(first))
    compare(got, texts)
    has(await me("getMe"), {"id": 1001})
    log = open(program.folder + "/userbot_api.log").read()
    same((log.count("Telegram refuses this login"), log.count("[1001] Logged in")), (1, 2), "log")
    return world, program


@test
async def full_queue():
    a, b = anna(), ben()
    world, program = await world_and_program("full_queue", a, b, MAX_UPDATES=3000, MAX_UPDATES_MB=1)
    me = await program.login(a)
    await asyncio.sleep(0.3)
    waiting = lambda: me("getWebhookInfo")

    async def settle(wanted):
        end = time.time() + 20
        while (await waiting())["pending_update_count"] != wanted and time.time() < end:
            await asyncio.sleep(0.1)
        await asyncio.sleep(0.5)
        same((await waiting())["pending_update_count"], wanted, "waiting")

    async def say(start, count, text="{}"):
        for n in range(start, start + count):
            world.say(b, a, text.format(n))
            if n % 100 == 0:
                await asyncio.sleep(0.02)

    async def take(count):
        got = []
        while len(got) < count:
            part = await me("getUpdates", offset=me.offset, timeout=2)
            assert part, f"only {len(got)} of {count} updates"
            me.offset = part[-1]["update_id"] + 1
            got += part
        return got

    await say(0, 3200)
    await settle(3000)
    await program.stop(signal.SIGKILL)
    await program.start()
    await settle(3000)
    first = await me("getUpdates", limit=1)
    got = await take(100)
    same(got[0]["update_id"], first[0]["update_id"])
    await me("getUpdates", offset=me.offset, limit=1)
    await settle(2900)
    await say(5000, 50)
    await settle(2950)
    got += await take(2950)
    ids = [u["update_id"] for u in got]
    same(ids, list(range(ids[0], ids[0] + 3050)), "numbers without a gap")
    same([u["message"]["text"] for u in got], [str(n) for n in [*range(3000), *range(5000, 5050)]], "the oldest stay, the newest are dropped")
    await me("getUpdates", offset=me.offset)
    await settle(0)
    await say(0, 400, "{} " + "x" * 4000)
    end = time.time() + 10
    while (await waiting())["pending_update_count"] < 200 and time.time() < end:
        await asyncio.sleep(0.1)
    await asyncio.sleep(1)
    kept = (await waiting())["pending_update_count"]
    print(f"      {kept} big updates fit")
    assert 200 < kept < 262, f"{kept} big updates are kept"
    size = sum(len(json.dumps(u, ensure_ascii=False, separators=(",", ":"))) for u in await take(kept))
    assert (1 << 20) - 5000 < size <= 1 << 20, f"{size} bytes"
    await me("getUpdates", offset=me.offset)
    await say(9000, 5)
    await settle(5)
    await program.stop()
    import sqlite3
    db = sqlite3.connect(program.folder + "/accounts/1001.db")
    rows = [r[0] for r in db.execute("SELECT id FROM updates ORDER BY id")]
    same(len(rows), 5, "in the database")
    db.execute("UPDATE updates SET date = date - 86410 WHERE id < ?", [rows[3]])
    db.execute("UPDATE updates SET date = ? WHERE id = ?", [int(time.time()) - 86396, rows[3]])
    db.commit()
    db.close()
    await program.start()
    await settle(2)
    same([u["message"]["text"] for u in await me("getUpdates")], ["9003", "9004"], "expired updates are gone")
    end = time.time() + 15
    while (await waiting())["pending_update_count"] > 1 and time.time() < end:
        await asyncio.sleep(0.2)
    same([u["message"]["text"] for u in await me("getUpdates")], ["9004"], "the next one is gone too")
    told = [line.split(" : ")[1] for line in program.log().splitlines() if "in time and are gone" in line]
    same(told, ["[1001] 3 updates were not collected in time and are gone; 2 are waiting. This is told once an hour."], "told once")
    assert "New ones are dropped until there is room" in program.log(), "the log does not say that updates are dropped"
    return world, program


@test
async def refused_for_a_while():
    a, world, program, texts, write = await refused_account("refused_for_a_while")
    me = await program.login(a)
    await asyncio.sleep(0.5)
    write(10, "before")
    key, got = next(k for k in world.keys.values() if k.person is a), await me.updates(10)
    for time_refused, limit in ((1, 4), (4, 38)):
        key.person = None
        world.drop_all()
        began = time.time()
        await asyncio.sleep(0.5)
        has(await me("getMe", False), {"error_code": 401})
        write(30, f"refused for {time_refused}s")
        await asyncio.sleep(time_refused - 0.5)
        key.person = a
        while len(got) < len(texts) and time.time() - began < limit + 5:
            answer = await me("getUpdates", False, offset=me.offset, timeout=1)
            for u in answer.get("result", []):
                me.offset = u["update_id"] + 1
                got.append(u)
        took = time.time() - began
        print(f"      refused for {time_refused}s, everything there after {took:.1f}s")
        assert took < limit, f"too slow: {took:.1f}s"
        compare(got, texts)
        has(await me("getMe"), {"id": 1001})
    same(open(program.folder + "/userbot_api.log").read().count("The login works again"), 2, "log")
    return world, program


@test
async def raw():
    a, b = anna(), ben()
    world, program = await world_and_program("raw", a, b)
    room = world.add(Room(501, "Team", username="team_room"))
    a.rooms.add(501)
    for i in range(5):
        world.post(room, b, f"m{i}")
    room.changed = 0
    me = await program.login(a)
    await asyncio.sleep(0.5)
    world.asked.clear()
    got = await me("raw/messages.getHistory", peer="@team_room", limit=2)
    same((got["_"], [m["message"] for m in got["messages"]]), ("messages.messagesSlice", ["m4", "m3"]))
    got = await me("raw/MESSAGES.GETHISTORY", peer=-BASE - 501)
    same(len(got["messages"]), 5)
    answer = await program.http.get(f"{API}/user{me.token}/raw/users.getUsers", params={"id": '["me", "@ben_b"]'})
    same([u["id"] for u in answer.json()["result"]], [1001, 1002])
    peers = {name: (await me("resolvePeer", chat_id=who))["input_peer"] for name, who in (("me", "me"), ("ben", 1002), ("team", -BASE - 501))}
    same([peer["_"] for peer in peers.values()], ["inputPeerSelf", "inputPeerUser", "inputPeerChannel"])
    same([u["id"] for u in await me("raw/users.getUsers", id=[peers["me"], peers["ben"]])], [1001, 1002])
    same((await me("raw/users.getFullUser", id=peers["ben"]))["full_user"]["id"], 1002)
    same([c["id"] for c in (await me("raw/channels.getChannels", id=[peers["team"]]))["chats"]], [501])
    same((await me("raw/channels.getFullChannel", channel=peers["team"]))["full_chat"]["id"], 501)
    same(len((await me("raw/messages.getHistory", peer={**peers["team"], "_": "inputChannel"}))["messages"]), 5)
    await me.refused("raw/channels.getFullChannel", 400, "Bad Request: a chat must be a number or a @username.", channel=peers["ben"])
    same(await me("raw/account.updateStatus", offline=False), False)
    await me.refused("raw/messages.nothing", 400, "Bad Request: method messages.nothing is not in Telegram's list (layer 237).")
    await me.refused("raw/messages.sendMessage", 400, "Bad Request: parameter message is missing in messages.sendMessage.", peer=1002)
    await me.refused("raw/messages.sendMessage", 400, "Bad Request: messages.sendMessage has no parameter text.", peer="@ben_b", text="x")
    await me.refused("raw/account.resetAuthorization", 400, "Bad Request: parameter hash is missing in account.resetAuthorization.")
    await me.refused("raw/messages.sendMessage", 400, "Bad Request: parameter silent in messages.sendMessage must be true or false.", peer="@ben_b", message="x", silent="perhaps")
    await me.refused("raw/messages.sendMessage", 400, "Bad Request: MESSAGE_EMPTY", peer="@ben_b", message=" ")
    got = await me("raw/messages.sendMessage", peer="@team_room", message="raw one", entities=[{"_": "messageEntityBold", "offset": 0, "length": 3}])
    same(got["_"], "updates")
    got = await me("raw/channels.deleteMessages", channel="@team_room", id=[1, 2])
    has(got, {"pts": room.pts, "pts_count": 2})
    world.post(room, b, "after")
    same([u["message"]["text"] for u in await me.updates(1)], ["after"], "own actions leave no gap")
    same(world.asked, [], "no gap to close")
    return world, program


@test
async def http():
    a = anna()
    world, program = await world_and_program("http", a)
    me = await program.login(a)
    client = program.http
    for path, code in [("/", 404), ("/x", 404), ("/user", 401), ("/user1:2/getMe", 401), (f"/user{me.token}", 404), (f"/user{me.token}/nothing", 404), (f"/user{me.token}/a/b/c", 404), (f"/user{me.token}/raw", 404)]:
        answer = await client.get(API + path)
        same((answer.status_code, answer.json()["ok"], answer.json()["error_code"]), (code, False, code), path)
    base = f"{API}/user{me.token}/getMe"
    same((await client.put(base)).status_code, 405)
    same((await client.post(base, content="{bad", headers={"content-type": "application/json"})).status_code, 400)
    same((await client.post(base, content="[1]", headers={"content-type": "application/json"})).status_code, 400)
    same((await client.post(base, content=b"\xff\xfe", headers={"content-type": "application/json"})).status_code, 400)
    same((await client.post(base, content=b"x", headers={"content-type": "multipart/form-data"})).status_code, 400)
    same((await client.post(base, content=b"x" * (5 << 20), headers={"content-type": "application/json"})).status_code, 413)
    deep = '{"id":' + "[" * 5000 + "]" * 5000 + "}"
    same((await client.post(f"{API}/user{me.token}/raw/users.getUsers", content=deep, headers={"content-type": "application/json"})).status_code, 400)
    reader, writer = await asyncio.open_connection("127.0.0.1", 8090)
    writer.write(b"nonsense\r\n\r\n")
    await writer.drain()
    await reader.read(1000)
    writer.close()
    idle = [await asyncio.open_connection("127.0.0.1", 8090) for _ in range(300)]
    answers = await asyncio.gather(*[client.get(base) for _ in range(300)])
    same({r.status_code for r in answers}, {200})
    began = time.time()
    for _ in range(300):
        await me("getWebhookInfo")
    print(f"      a request without Telegram takes {(time.time() - began) / 300 * 1000:.2f} ms")
    for _, writer in idle:
        writer.close()
    probe = await asyncio.create_subprocess_shell("ss -Hltn | grep 8090", stdout=subprocess.PIPE)
    assert b"127.0.0.1:8090" in (await probe.communicate())[0]
    return world, program


@test
async def many_chats():
    a, b = anna(), ben()
    world, program = await world_and_program("many_chats", a, b)
    world.slow_dialogs, world.dialog_page = 0.5, 20
    for i in range(70):
        room = world.add(Room(600 + i, f"Room {i}"))
        a.rooms.add(room.id)
        world.post(room, b, "old")
        room.changed = 0
    me = await program.login(a)
    answers = await asyncio.gather(*[me("sendMessage", chat_id=-BASE - 600 - i, text="at once") for i in range(70)])
    same([m["chat"]["title"] for m in answers], [f"Room {i}" for i in range(70)])
    same(world.calls["messages.getDialogs"], 4, "pages of the chat list")
    await me.refused("sendMessage", 400, "Bad Request: chat not found", chat_id=-BASE - 5, text="x")
    same(world.calls["messages.getDialogs"], 4, "the list is not read again at once")
    return world, program


@test
async def chats_without_date():
    a, b = anna(), ben()
    world, program = await world_and_program("chats_without_date", a, b)
    for i in range(70):
        room = world.add(Room(600 + i, f"Room {i}"))
        a.rooms.add(room.id)
        world.post(room, b, "old")
        room.changed = 0
    newest = [r["peer"]["channel_id"] for r in world.dialogs(a, {"offset_date": 0, "limit": 100})["dialogs"]]
    world.undated = {newest[19], newest[38], newest[39]}
    world.dialog_page = 20
    me = await program.login(a)
    answers = await asyncio.gather(*[me("sendMessage", chat_id=-BASE - 600 - i, text="at once") for i in range(70)])
    same([m["chat"]["title"] for m in answers], [f"Room {i}" for i in range(70)])
    same((world.calls["messages.getDialogs"], world.calls["channels.getChannels"]), (4, 0), "every page is read once")
    return world, program


@test
async def strange():
    a, b = anna(), ben()
    world, program = await world_and_program("strange", a, b)
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="0")
    await asyncio.sleep(0.3)
    known = world.wrap(a, [{"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOnline", "expires": 1}}], [b])
    whole = telegram.SCHEMA.write(known)
    for i in range(150):
        world.push(a, [b"\1\2\3\4" * 5, whole[:-4], whole[:12], whole + bytes(8), b"\xa1\xcf\x72\x30\x07notgzip", {"_": "updatesTooLong"}][i % 6])
        if i % 10 == 0:
            world.say(b, a, str(i))
        await asyncio.sleep(0.005)
    same([u["message"]["text"] for u in await me.updates(15)], [str(i) for i in range(0, 150, 10)])
    answer = world.answer

    def broken(session, q):
        found = answer(session, q)
        if q["_"] == "messages.sendMessage":
            return {"_": "updatesTooLong"} if "long" in q["message"] else True if "true" in q["message"] else {"_": "nearestDc", "country": "", "this_dc": 1, "nearest_dc": 1}
        return found
    world.answer = broken
    for text in ("long", "true", "other"):
        has(await me("sendMessage", False, chat_id=1002, text=text), {"ok": False, "error_code": 500})
    world.answer = answer
    has(await me("sendMessage", chat_id=1002, text="fine again"), {"text": "fine again"})
    await asyncio.sleep(1.5)
    world.say(b, a, "last")
    got = await me.updates(4, 2)
    same(got[-1]["message"]["text"], "last")
    return world, program


@test
async def two_accounts():
    a, b = anna(), ben(dc=4)
    world, program = await world_and_program("two_accounts", a, b)
    me, him = await program.login(a), await program.login(b)
    await asyncio.sleep(0.3)
    await me("sendMessage", chat_id="@ben_b", text="start")
    same([u["message"]["text"] for u in await him.updates(1)], ["start"])
    began = time.time()
    for i in range(100):
        await me("sendMessage", chat_id=1002, text=f"ping {i}")
        has((await him.updates(1))[0]["message"], {"text": f"ping {i}", "from": {"id": 1001}})
        await him("sendMessage", chat_id=1001, text=f"pong {i}")
        has((await me.updates(1))[0]["message"], {"text": f"pong {i}", "from": {"id": 1002}})
    print(f"      send, receive, answer, receive: {(time.time() - began) * 10:.1f} ms with a Telegram that answers after {world.rtt * 1000:.0f} ms")
    return world, program


@test
async def disk_full():
    a, b = anna(), ben()
    folder = os.path.join(RUNS, "disk_full")
    os.makedirs(folder, exist_ok=True)
    world = World()
    world.add(a), world.add(b)
    await world.start()
    program = Program("disk_full", world)
    settings = open(folder + "/.env").read()
    subprocess.run(["mount", "-t", "tmpfs", "-o", "size=3m", "none", folder], check=True)
    open(folder + "/.env", "w").write(settings)
    await program.start()
    me = await program.login(a)
    await asyncio.sleep(0.3)
    world.say(b, a, "0")
    same([u["message"]["text"] for u in await me.updates(1)], ["0"])
    with open(folder + "/filler", "wb", buffering=0) as f:
        try:
            while f.write(bytes(4096)):
                pass
        except OSError:
            pass
    got = []
    for i in range(1, 60):
        world.say(b, a, str(i) + "x" * 3000)
        await asyncio.sleep(0.05)
        if i % 20 == 0:
            got += await me.updates(20, 4)
    got += await me.updates(59 - len(got), 4)
    same([u["message"]["text"].strip("x") for u in got], [str(i) for i in range(1, 60)], "with a full disk")
    has(await me("sendMessage", chat_id="@ben_b", text="works"), {"text": "works"})
    os.remove(folder + "/filler")
    await asyncio.sleep(1.5)
    await program.stop()
    await program.start()
    world.say(b, a, "last")
    same([u["message"]["text"] for u in await me.updates(1)], ["last"], "after the disk has room again")
    assert "cannot be written" in open(folder + "/console.txt").read(), "the disk was never full"
    return world, program


class Site:
    def __init__(self, answer, port, secure=None):
        self.answer, self.port, self.secure, self.got, self.lines, self.open, self.most = answer, port, secure, [], 0, 0, 0

    async def start(self, host="127.0.0.1"):
        import ssl
        context = None
        if self.secure:
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(*self.secure)
        self.server = await asyncio.start_server(self.line, host, self.port, ssl=context)
        return self

    async def stop(self):
        self.server.close()
        for writer in list(getattr(self, "writers", ())):
            writer.transport.abort()
        await asyncio.sleep(0)

    async def line(self, reader, writer):
        self.lines += 1
        self.writers = getattr(self, "writers", set()) | {writer}
        try:
            while True:
                head = (await reader.readuntil(b"\r\n\r\n")).decode().split("\r\n")
                headers = {k.lower(): v for k, v in (h.split(": ", 1) for h in head[1:] if h)}
                body = await reader.readexactly(int(headers.get("content-length", 0)))
                self.open += 1
                self.most = max(self.most, self.open)
                try:
                    found = self.answer(head[0].split(" ")[1], headers, body)
                    status, more, data = await found if asyncio.iscoroutine(found) else found
                finally:
                    self.open -= 1
                if status is None:
                    return writer.close()
                writer.write(f"HTTP/1.1 {status} X\r\n".encode() + b"".join(f"{k}: {v}\r\n".encode() for k, v in more.items()) + f"content-length: {len(data)}\r\n\r\n".encode() + data)
                await writer.drain()
        except (asyncio.IncompleteReadError, ConnectionError, OSError):
            pass


def certificate(folder, name, *more):
    key, cert = f"{folder}/{name}.key", f"{folder}/{name}.pem"
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "3", "-subj", f"/CN={name}", "-keyout", key, "-out", cert, *more], check=True, capture_output=True)
    return cert, key


async def upload(me, method, files, good=True, **params):
    fields = {k: v if isinstance(v, str) else json.dumps(v) for k, v in params.items()}
    return await me.program.ask(f"/user{me.token}/{method}", good, data=fields, files=files)


async def download(me, file_id, **headers):
    about = await me("getFile", file_id=file_id)
    answer = await me.program.http.get(f"{API}/file/user{me.token}/{about['file_path']}", headers=headers)
    return about, answer


async def whole(me, file_id):
    about, answer = await download(me, file_id)
    if answer.status_code != 200:
        raise Wrong(f"download: {answer.status_code} {answer.text[:300]}")
    same(len(answer.content), about["file_size"], "size")
    return answer.content


def files_of_the_layer():
    folder = os.path.join(EXAMPLES, "../packages/python")
    if folder not in sys.path:
        sys.path.append(folder)
    from telegram_userbot_api.compat import files
    return files


async def pair(name, **more):
    a, b = anna(), ben()
    world, program = await world_and_program(name, a, b, **more)
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="start")
    return world, program, me, b


@test
async def one_upload():
    world, program, me, b = await pair("one_upload")
    parts = lambda: world.calls["upload.saveFilePart"] + world.calls["upload.saveBigFilePart"]
    folder = tempfile.TemporaryDirectory()
    path, film, small, other = (os.path.join(folder.name, name) for name in ("same.bin", "film.mp4", "small.jpg", "other name.bin"))
    first, second, whole_film = os.urandom(1_300_000), os.urandom(1_300_000), os.urandom(11 << 20)

    async def put(path, data):
        with open(path, "wb") as file:
            file.write(data)
        await asyncio.sleep(0.2)

    async def sent(wanted, *work):
        before = parts()
        out = await asyncio.gather(*work)
        same(parts() - before, wanted)
        return out

    send = lambda path=path, name="", good=True, **more: me("sendDocument", good, chat_id=1002, document="file://" + path, **({"file_name": name} if name else {}), **more)
    await asyncio.gather(put(path, first), put(film, whole_film), put(small, b"\xff\xd8" + os.urandom(9000)))
    many = await sent(3, *(send(name=f"{i}.bin", caption=str(i)) for i in range(25)))
    same([(m["caption"], m["document"]["file_name"], m["document"]["file_size"]) for m in many], [(str(i), f"{i}.bin", len(first)) for i in range(25)])
    same([await whole(me, m["document"]["file_id"]) == first for m in many[::6]], [True] * 5)
    has((await sent(0, send()))[0]["document"], {"file_name": "same.bin"})
    os.symlink(path, other)
    has((await sent(0, send(other)))[0]["document"], {"file_name": "other name.bin", "file_size": len(first)})
    album = [{"type": "document", "media": "file://" + path, "thumbnail": "file://" + small} for _ in range(4)]
    same(len((await sent(1, me("sendMediaGroup", chat_id=1002, media=album)))[0]), 4)
    await sent(22, *(me("sendVideo", chat_id=1002, video="file://" + film, thumbnail="file://" + small, duration=i) for i in range(1, 6)))
    await sent(0, me("sendPhoto", chat_id=1002, photo="file://" + small), me("sendDocument", chat_id=1002, document="file://" + small))

    about = os.stat(path)
    await put(path, second)
    os.utime(path, ns=(about.st_atime_ns, about.st_mtime_ns))
    await asyncio.sleep(0.2)
    (m,) = await sent(3, send())
    same(await whole(me, m["document"]["file_id"]) == second, True, "a changed file with the same size and date is uploaded again")

    world.parts.clear()
    (m,) = await sent(3, send())
    same(await whole(me, m["document"]["file_id"]) == second, True, "Telegram has forgotten the upload")
    await sent(0, send())
    for trouble, wanted, is_good in (("MEDIA_INVALID", 3, True), ("CHAT_SEND_DOCS_FORBIDDEN", 0, False)):
        world.refuse["messages.sendMedia"] = [400, trouble, 1]
        same((await sent(wanted, send(good=False)))[0]["ok"], is_good)
    world.refuse["messages.sendMedia"] = [400, "MEDIA_INVALID", 2]
    same((await sent(3, send(good=False)))[0]["ok"], False, "a file that Telegram does not want")
    world.parts.clear()
    many = await asyncio.gather(*(send() for _ in range(6)))
    same([await whole(me, m["document"]["file_id"]) == second for m in many], [True] * 6, "many at once after Telegram has forgotten the upload")

    him, before = await program.login(b), parts()
    await him("sendDocument", chat_id=1001, document="file://" + path)
    same(parts() - before, 3, "every account uploads for itself")
    before = parts()
    await asyncio.gather(*(upload(me, "sendDocument", {"document": ("same.bin", first)}, chat_id=1002) for _ in range(2)))
    same(parts() - before, 6, "files that come with the request")
    return world, program


@test
async def media_send():
    world, program, me, b = await pair("media_send")
    room = world.add(Room(501, "Team", username="team_room"))
    me.person.rooms |= {501}
    small, jpeg = os.urandom(3000), b"\xff\xd8" + os.urandom(1_300_000)
    m = await upload(me, "sendPhoto", {"photo": ("cat.jpg", jpeg, "image/jpeg")}, chat_id=1002, caption="a <b>cat</b>", parse_mode="HTML", has_spoiler=True, show_caption_above_media=True)
    has(m, {"caption": "a cat", "caption_entities": [{"offset": 2, "length": 3, "type": "bold"}], "media_type": "photo", "has_media_spoiler": True, "show_caption_above_media": True, "outgoing": True, "chat": {"id": 1002}})
    same([(p["width"], p["height"], p["file_size"]) for p in m["photo"]], [(90, 60, 900), (320, 200, 9000), (800, 500, len(jpeg))])
    same(world.sent[-1][1]["media"]["file"]["name"], "cat.jpg")
    same(await whole(me, m["photo"][-1]["file_id"]), jpeg)
    same(await whole(me, m["photo"][0]["file_id"]), jpeg[:900])
    again = await me("sendPhoto", chat_id="@team_room", photo=m["photo"][-1]["file_id"], disable_notification=True, protect_content=True)
    has(again, {"chat": {"id": -BASE - 501}, "media_type": "photo"})
    has(world.sent[-1][1], {"silent": True, "noforwards": True, "message": ""})
    same([p["file_unique_id"] for p in again["photo"]], [p["file_unique_id"] for p in m["photo"]])
    m = await upload(me, "sendVideo", {"video": ("a.mp4", small, "video/mp4"), "thumbnail": ("t.jpg", small[:500])}, chat_id=1002, duration="12", width=640, height=360, supports_streaming=True)
    has(m["video"], {"duration": 12, "width": 640, "height": 360, "file_name": "a.mp4", "mime_type": "video/mp4", "file_size": 3000, "thumbnail": {"width": 320, "height": 180, "file_size": 500}})
    has(world.sent[-1][1]["media"], {"nosound_video": True})
    same(await whole(me, m["video"]["thumbnail"]["file_id"]), small[:500])
    same((await me("getFile", file_id=m["video"]["file_id"]))["file_path"].split(".")[-1], "mp4")
    video = m["video"]["file_id"]
    m = await me("sendVideo", chat_id=1002, video=video, start_timestamp=7, cover=again["photo"][-1]["file_id"])
    has(m["video"], {"start_timestamp": 7})
    same(m["video"]["cover"][-1]["file_size"], len(jpeg))
    m = await upload(me, "sendVideo", {"video": ("b.mp4", small), "pic": ("t.jpg", small[:700])}, chat_id=1002, cover="attach://pic")
    same(m["video"]["cover"][-1]["file_size"], 700)
    m = await upload(me, "sendAnimation", {"animation": ("x.gif", small)}, chat_id=1002)
    has(m, {"media_type": "animation", "animation": {"mime_type": "image/gif", "file_name": "x.gif"}, "document": {"file_name": "x.gif"}})
    m = await upload(me, "sendDocument", {"document": ("Rechnung März.pdf", small, "x/y")}, chat_id=1002, caption="doc", reply_parameters={"message_id": 1})
    has(m, {"caption": "doc", "document": {"file_name": "Rechnung März.pdf", "mime_type": "application/pdf"}})
    has(world.sent[-1][1]["reply_to"], {"reply_to_msg_id": 1})
    same(await whole(me, m["document"]["file_id"]), small)
    m = await upload(me, "sendDocument", {"document": ("clip.mp4", small)}, chat_id=1002, disable_content_type_detection=True)
    has(m, {"media_type": "document"})
    m = await upload(me, "sendAudio", {"audio": ("s.mp3", small)}, chat_id=1002, title="Song", performer="Who", duration=200)
    has(m["audio"], {"duration": 200, "title": "Song", "performer": "Who", "file_name": "s.mp3", "mime_type": "audio/mpeg"})
    m = await upload(me, "sendVoice", {"voice": ("s.ogg", small)}, chat_id=1002, duration=3)
    has(m["voice"], {"duration": 3, "mime_type": "audio/ogg"})
    m = await upload(me, "sendVideoNote", {"video_note": ("s.mp4", small)}, chat_id=1002, duration=3, length=240)
    has(m["video_note"], {"duration": 3, "length": 240})
    m = await upload(me, "sendSticker", {"sticker": ("s.webp", small)}, chat_id=1002, emoji="🙂")
    has(m["sticker"], {"type": "regular", "emoji": "🙂", "is_animated": False, "is_video": False})
    m = await upload(me, "sendDocument", {"document": ("blob", b"\x00\xff" * 50)}, chat_id=1002)
    has(m["document"], {"file_name": "blob", "mime_type": "application/octet-stream"})
    place = "/tmp/for the test ü.txt"
    open(place, "wb").write(b"local text")
    for path in (place, "/tmp/for%20the%20test%20%C3%BC.txt"):
        m = await me("sendDocument", chat_id=1002, document="file://" + path)
        has(m["document"], {"mime_type": "text/plain", "file_size": 10})
    same(await whole(me, m["document"]["file_id"]), b"local text")
    own = program.folder + "/accounts/1001.db"
    has(await me("sendDocument", False, chat_id=1002, document="file://" + own), {"error_code": 400, "description": "Bad Request: the file on this server cannot be read (it belongs to this program's own data)."})
    has(await me("sendDocument", False, chat_id=1002, document="file:///no/such"), {"error_code": 400})
    has(await me("sendDocument", False, chat_id=1002, document="file:///tmp"), {"error_code": 400})
    await me.refused("sendPhoto", 400, "Bad Request: there is no photo in the request", chat_id=1002)
    await me.refused("sendVideoNote", 400, "Bad Request: there is no video note in the request", chat_id=1002)
    await me.refused("sendPhoto", 400, "Bad Request: can't use file of type video as photo", chat_id=1002, photo=video)
    await me.refused("sendPhoto", 400, "Bad Request: wrong file identifier/HTTP URL specified", chat_id=1002, photo="AgACAgIAAxkBAAI")
    await me.refused("sendPhoto", 400, "Bad Request: wrong file identifier/HTTP URL specified", chat_id=1002, photo=video[:-8])
    await me.refused("sendPhoto", 400, "Bad Request: there is no file named x in the request.", chat_id=1002, photo="attach://x")
    await me.refused("sendPhoto", 400, "Bad Request: chat not found", chat_id=99, photo=video)
    await me.refused("sendPhoto", 400, "Bad Request: chat_id is empty", photo=video)
    await me.refused("getFile", 400, "Bad Request: file_id not specified")
    has(await upload(me, "sendPhoto", {"photo": ("e.jpg", b"")}, False, chat_id=1002), {"error_code": 400, "description": "Bad Request: file must be non-empty"})
    world.refuse["messages.sendMedia"] = [400, "MEDIA_CAPTION_TOO_LONG", 1]
    await me.refused("sendVideo", 400, "Bad Request: message caption is too long", chat_id=1002, video=video, caption="x")
    world.refuse["messages.sendMedia"] = [403, "CHAT_SEND_VIDEOS_FORBIDDEN", 1]
    await me.refused("sendVideo", 400, "Bad Request: not enough rights to send videos to the chat", chat_id=1002, video=video)
    world.refuse["messages.sendMedia"] = [420, "FLOOD_WAIT_9", 1]
    await me.refused("sendVideo", 429, "Too Many Requests: retry after 9", chat_id=1002, video=video)
    world.refuse["messages.sendMedia"] = [400, "FILE_PART_0_MISSING", 1]
    has(await upload(me, "sendDocument", {"document": ("r.txt", b"repeated")}, chat_id=1002), {"document": {"file_size": 8}})
    big = os.urandom(23 << 20) + b"end"
    m = await upload(me, "sendDocument", {"document": ("big.bin", big)}, chat_id=1002)
    same(world.sent[-1][1]["media"]["file"]["_"], "inputFileBig")
    same(await whole(me, m["document"]["file_id"]) == big, True, "23 MB there and back")
    before = len(world.files)
    many = await asyncio.gather(*[upload(me, "sendPhoto", {"photo": (f"{i}.jpg", jpeg[:50000 + i])}, chat_id=1002, caption=str(i)) for i in range(60)])
    same([(m["caption"], m["photo"][-1]["file_size"]) for m in many], [(str(i), 50000 + i) for i in range(60)])
    same(len(world.files) - before, 60)
    open("/tmp/film.mp4", "wb").write(big)
    curl = await asyncio.create_subprocess_exec("curl", "-s", f"{API}/user{me.token}/sendVideo", "--form-string", "chat_id=@ben_b", "-F", "caption=über curl", "-F", "video=@/tmp/film.mp4", "-S", stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    answer, error = await curl.communicate()
    assert answer, (curl.returncode, error)
    has(json.loads(answer), {"ok": True, "result": {"caption": "über curl", "video": {"file_size": len(big), "file_name": "film.mp4", "mime_type": "video/mp4"}}})
    him = await program.login(b)
    has(await him("getFile", False, file_id=video), {"error_code": 400})
    same((await me.program.http.get(f"{API}/file/user{him.token}/videos/{video}.mp4")).status_code, 404)
    same((await me.program.http.get(f"{API}/file/user1:wrong/videos/{video}.mp4")).status_code, 401)
    await asyncio.sleep(0.4)
    same(await me("getUpdates", timeout=0), [], "own files are not reported")
    return world, program


@test
async def media_receive():
    world, program, me, b = await pair("media_receive")
    room = world.add(Room(502, "News", broadcast=True))
    me.person.rooms |= {502}
    data = os.urandom(5000)
    photo, clip = world.keep("photo", data, 2), world.keep("document", data, 2, "video/mp4", [{"_": "documentAttributeVideo", "duration": 4.6, "w": 100, "h": 50}, {"_": "documentAttributeFilename", "file_name": "ä.mp4"}])
    world.say(b, me.person, "look", media=telegram.Shown(photo, True))
    got = (await me.updates(1))[0]["message"]
    has(got, {"caption": "look", "media_type": "photo", "has_media_spoiler": True, "from": {"id": 1002}})
    same(await whole(me, got["photo"][-1]["file_id"]), data)
    world.post(room, None, "", media=telegram.Shown(clip), grouped_id=77)
    got = (await me.updates(1))[0]["channel_post"]
    has(got, {"media_type": "video", "media_group_id": "77", "video": {"duration": 5, "width": 100, "height": 50, "file_name": "ä.mp4", "mime_type": "video/mp4", "file_size": 5000}})
    same("caption" in got, False)
    same(await whole(me, got["video"]["file_id"]), data)
    sticker = world.keep("document", data, 2, "application/x-tgsticker", [{"_": "documentAttributeImageSize", "w": 512, "h": 512}, {"_": "documentAttributeSticker", "alt": "🐸", "stickerset": {"_": "inputStickerSetID", "id": 5, "access_hash": 6}}])
    world.say(b, me.person, "", media=telegram.Shown(sticker))
    got = (await me.updates(1))[0]["message"]
    has(got, {"media_type": "sticker", "sticker": {"type": "regular", "width": 512, "height": 512, "is_animated": True, "emoji": "🐸"}})
    world.say(b, me.person, "gone", media={"_": "messageMediaPhoto", "ttl_seconds": 5})
    got = (await me.updates(1))[0]["message"]
    has(got, {"media_type": "photo", "caption": "gone"})
    same("photo" in got, False)
    header = {"_": "messageReplyHeader", "reply_to_msg_id": 9, "reply_to_peer_id": {"_": "peerChannel", "channel_id": 502}, "reply_from": {"_": "messageFwdHeader", "date": 1, "from_name": "X"}, "reply_media": telegram.Shown(photo)}
    world.say(b, me.person, "quoted", reply_to=header)
    got = (await me.updates(1))[0]["message"]
    has(got["external_reply"], {"media_type": "photo", "message_id": 9})
    photo.version += 1
    same(await whole(me, got["external_reply"]["photo"][-1]["file_id"]), data, "found again through the reply")
    await program.stop()
    world.say(b, me.person, "missed", media=telegram.Shown(clip))
    await program.start()
    got = (await me.updates(1))[0]["message"]
    has(got, {"caption": "missed", "video": {"file_size": 5000}})
    return world, program


@test
async def album():
    world, program, me, b = await pair("album")
    data = [os.urandom(4000 + i) for i in range(4)]
    m = await upload(me, "sendPhoto", {"photo": ("k.jpg", data[3])}, chat_id=1002)
    known = m["photo"][-1]["file_id"]
    media = [{"type": "photo", "media": "attach://a", "caption": "<i>one</i>", "parse_mode": "HTML", "has_spoiler": True}, {"type": "video", "media": "attach://b", "width": 10, "height": 20, "duration": 3, "thumbnail": "attach://t"}, {"type": "photo", "media": known}]
    got = await upload(me, "sendMediaGroup", {"a": ("a.jpg", data[0]), "b": ("b.mp4", data[1]), "t": ("t.jpg", data[2])}, chat_id=1002, media=media, reply_to_message_id=1)
    same([m["media_type"] for m in got], ["photo", "video", "photo"])
    same(len({m["media_group_id"] for m in got}), 1)
    has(got[0], {"caption": "one", "caption_entities": [{"offset": 0, "length": 3, "type": "italic"}], "has_media_spoiler": True})
    has(got[1]["video"], {"width": 10, "height": 20, "duration": 3, "thumbnail": {"file_size": 4002}})
    same([await whole(me, i) for i in (got[0]["photo"][-1]["file_id"], got[1]["video"]["file_id"], got[2]["photo"][-1]["file_id"])], [data[0], data[1], data[3]])
    world.files[max(i for i, f in world.files.items() if f.data == data[3])].version += 1
    got = await me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": known}, {"type": "photo", "media": known}])
    same(len(got), 2, "with an expired reference")
    got = await me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": known, "caption": "alone"}], protect_content=True)
    same([m["caption"] for m in got], ["alone"])
    has(world.sent[-1][1], {"noforwards": True})
    before = len(world.sent)
    has(await me("sendMediaGroup", False, chat_id=1002, media=[{"type": "photo", "media": known}] * 11), {"error_code": 400})
    has(await me("sendMediaGroup", False, chat_id=1002, media=[]), {"error_code": 400})
    has(await me("sendMediaGroup", False, chat_id=1002, media="{"), {"error_code": 400})
    has(await me("sendMediaGroup", False, chat_id=1002, media=[{"type": "voice", "media": known}, {"type": "photo", "media": known}]), {"error_code": 400})
    has(await me("sendMediaGroup", False, chat_id=1002, media=[{"type": "photo", "media": "attach://no"}, {"type": "photo", "media": known}]), {"error_code": 400})
    same(len(world.sent), before)
    return world, program


@test
async def download_ways():
    world, program, me, b = await pair("download_ways")
    data = os.urandom((17 << 20) + 12345)
    file = world.keep("document", data, 2, "video/mp4", [{"_": "documentAttributeFilename", "file_name": "film.mp4"}])
    world.say(b, me.person, "", media=telegram.Shown(file))
    file_id = (await me.updates(1))[0]["message"]["document"]["file_id"]
    about, answer = await download(me, file_id)
    same((answer.status_code, answer.headers["content-type"], answer.headers["content-length"], answer.headers["accept-ranges"], answer.content == data), (200, "video/mp4", str(len(data)), "bytes", True))
    size = len(data)
    for asked, start, end in [("0-0", 0, 1), ("100-", 100, size), ("1048576-2097151", 1 << 20, 2 << 20), ("1048575-1048576", (1 << 20) - 1, (1 << 20) + 1), ("-500", size - 500, size), (f"5000000-{size * 2}", 5000000, size), ("3000000-9999999", 3000000, 10000000)]:
        _, answer = await download(me, file_id, range=f"bytes={asked}")
        same((answer.status_code, answer.headers["content-range"], answer.content == data[start:end]), (206, f"bytes {start}-{end - 1}/{size}", True), asked)
    _, answer = await download(me, file_id, range=f"bytes={size}-")
    same((answer.status_code, answer.headers["content-range"]), (416, f"bytes */{size}"))
    url = f"{API}/file/user{me.token}/{about['file_path']}"
    answer = await program.http.head(url)
    same((answer.status_code, answer.headers["content-length"]), (200, str(size)))
    same((await program.http.get(url.replace("/file/user", "/file/bot"))).content == data, True)
    same((await program.http.get(f"{API}/file/user{me.token}/documents/nothing.mp4")).status_code, 404)
    same((await program.http.get(f"{API}/file/user{me.token}")).status_code, 404)
    same((await program.http.post(url)).status_code, 405)
    asked = world.calls["upload.getFile"]
    long = world.keep("document", bytes(90 << 20), 2, "", [])
    world.say(b, me.person, "", media=telegram.Shown(long))
    other = await me("getFile", file_id=(await me.updates(1))[0]["message"]["document"]["file_id"])
    async with program.http.stream("GET", f"{API}/file/user{me.token}/{other['file_path']}") as answer:
        async for part in answer.aiter_bytes():
            break
    await asyncio.sleep(0.5)
    before = world.calls["upload.getFile"]
    assert before - asked <= 40, f"a cancelled download asked for {before - asked} parts"
    await asyncio.sleep(0.5)
    same(world.calls["upload.getFile"], before, "a cancelled download goes on")
    got = await asyncio.gather(*[whole(me, file_id) for _ in range(5)])
    same([g == data for g in got], [True] * 5)
    world.refuse["upload.getFile"] = [420, "FLOOD_WAIT_1", 3]
    same(await whole(me, file_id) == data, True, "with flood waits")
    world.refuse["upload.getFile"] = [500, "INTERNAL", 3]
    same(await whole(me, file_id) == data, True, "with errors")
    world.refuse["upload.getFile"] = [400, "LOCATION_INVALID", 1]
    _, answer = await download(me, file_id, range="bytes=0-5")
    has(answer.json(), {"ok": False, "error_code": 400, "description": "Bad Request: wrong file_id or the file is temporarily unavailable"})
    return world, program


@test
async def other_centers():
    world, program, me, b = await pair("other_centers")
    ids, all_data = [], []
    for dc in (1, 3, 4, 5):
        data = os.urandom(3 << 20)
        world.say(b, me.person, "", media=telegram.Shown(world.keep("document", data, dc, "", [])))
        ids.append((await me.updates(1))[0]["message"]["document"]["file_id"])
        all_data.append(data)
    same([g == d for g, d in zip(await asyncio.gather(*[whole(me, i) for i in ids]), all_data)], [True] * 4)
    same(world.calls["auth.importAuthorization"], 4)
    await program.stop()
    await program.start()
    same(await whole(me, ids[1]) == all_data[1], True)
    same(world.calls["auth.importAuthorization"], 4, "the keys are kept")
    for key in world.keys.values():
        if key.dc == 3:
            key.person = None
    same(await whole(me, ids[1]) == all_data[1], True, "after the access was taken away")
    same(world.calls["auth.importAuthorization"], 5)
    for key in world.keys.values():
        if key.dc == 3:
            key.dead = True
    world.drop_all()
    same(await whole(me, ids[1]) == all_data[1], True, "after the key was forgotten")
    file = world.files[max(world.files)]
    file.dc = 1
    same(await whole(me, ids[3]) == all_data[3], True, "after the file has moved")
    world.refuse["auth.exportAuthorization"] = [500, "INTERNAL", 1]
    for key in world.keys.values():
        if key.dc == 4:
            key.person = None
    same(await whole(me, ids[2]) == all_data[2], True, "with an error on the way")
    await me("sendMessage", chat_id=1002, text="still fine")
    assert len(world.conns) > 10, len(world.conns)
    end = time.time() + 14
    while len(world.conns) > 2 and time.time() < end:
        await asyncio.sleep(0.2)
    same(len(world.conns), 2, "unused file connections are closed")
    same(await whole(me, ids[2]) == all_data[2], True, "after a long pause")
    same(world.calls["auth.importAuthorization"], 7)
    fresh = await program.login(me.person)
    same(fresh.token, me.token)
    same(await whole(me, ids[2]) == all_data[2], True, "after a new login")
    m = await upload(me, "sendDocument", {"document": ("n.txt", b"new login")}, chat_id=1002)
    same(await whole(me, m["document"]["file_id"]), b"new login")
    return world, program


@test
async def old_references():
    world, program, me, b = await pair("old_references")
    room = world.add(Room(502, "News", broadcast=True))
    me.person.rooms |= {502}
    data = os.urandom(6 << 20)
    file = world.keep("document", data, 2, "application/pdf", [{"_": "documentAttributeFilename", "file_name": "a.pdf"}])
    n, _ = world.post(room, None, "post", media=telegram.Shown(file))
    file_id = (await me.updates(1))[0]["channel_post"]["document"]["file_id"]
    file.version += 1
    same(await whole(me, file_id) == data, True, "download with an old reference")
    same(world.calls["channels.getMessages"], 1, "one new reference is enough for all parts")
    file.version += 1
    has(await me("sendDocument", chat_id=1002, document=file_id), {"document": {"file_name": "a.pdf"}})
    same(world.calls["channels.getMessages"], 2)
    has(await me("sendDocument", chat_id=1002, document=file_id), {"document": {"file_name": "a.pdf"}})
    same(world.calls["channels.getMessages"], 2, "the new reference is remembered")
    m = await me("sendDocument", chat_id=1002, document=file_id)
    file.version += 1
    same(await whole(me, m["document"]["file_id"]) == data, True, "own message")
    file.version += 1
    await program.stop()
    await program.start()
    same(await whole(me, file_id) == data, True, "after a restart")
    room.log = [u for u in room.log if u.get("message", {}).get("id") != n]
    file.version += 1
    gone = "Bad Request: wrong file_id or the file is temporarily unavailable"
    await me.refused("sendDocument", 400, gone, chat_id=1002, document=file_id)
    _, answer = await download(me, file_id)
    has(answer.json(), {"error_code": 400, "description": gone})
    return world, program


@test
async def broken_transfers():
    world, program, me, b = await pair("broken_transfers", seed=5)
    data = os.urandom((20 << 20) + 99)
    world.rtt = 0.02
    going = True

    async def cuts():
        while going:
            await asyncio.sleep(0.35)
            world.drop_all()
    for trouble in ("cuts", "lost answers", "silence"):
        going = trouble == "cuts"
        cutting = asyncio.create_task(cuts())
        world.lost_answers, world.lost_most = 0.02 if trouble == "lost answers" else 0.0, 3
        began = time.time()
        sending = asyncio.create_task(upload(me, "sendDocument", {"document": (trouble, data)}, chat_id=1002))
        if trouble == "silence":
            await asyncio.sleep(0.15)
            world.muted = True
            await asyncio.sleep(4)
            world.muted = False
            world.drop_all()
        m = await sending
        same(world.files[max(world.files)].data == data, True, f"upload with {trouble}")
        same(await whole(me, m["document"]["file_id"]) == data, True, f"download with {trouble}")
        took = time.time() - began
        same(took < 50, True, f"{took:.1f} s for a file with {trouble}: in time")
        going = False
        await cutting
        print(f"      with {trouble}: {dict((k, world.calls[k]) for k in ('connections', 'lost answer', 'twice', 'upload.getFile', 'upload.saveBigFilePart'))}")
    world.lost_answers = 0.0
    same(len([1 for to, q in world.sent if q["_"] == "messages.sendMedia"]), 3, "each file is sent once")
    sending = asyncio.create_task(upload(me, "sendDocument", {"document": ("x", data * 3)}, chat_id=1002))
    took = []
    while not sending.done():
        began = time.time()
        await me("sendMessage", chat_id=1002, text="small")
        took.append(time.time() - began)
    await sending
    print(f"      sendMessage during an upload of 60 MB: {len(took)} messages, half within {sorted(took)[len(took) // 2] * 1000:.0f} ms, slowest {max(took) * 1000:.0f} ms (Telegram answers after 20 ms)")
    return world, program


@test
async def links():
    a, b = anna(), ben()
    folder = os.path.join(RUNS, "links_keys")
    os.makedirs(folder, exist_ok=True)
    cert = certificate(folder, "localhost", "-addext", "subjectAltName=DNS:localhost", "-addext", "basicConstraints=critical,CA:FALSE")
    os.environ["SSL_CERT_FILE"] = cert[0]
    data = os.urandom(700_000)

    async def pages(path, headers, body):
        if path == "/moved":
            return 302, {"Location": "/pics/new%20cat.jpg?x=1"}, b""
        if path == "/far":
            return 301, {"Location": "https://localhost:8443/doc"}, b""
        if path == "/round":
            return 302, {"Location": "/round"}, b""
        if path == "/doc":
            return 200, {"Content-Type": "application/pdf", "Content-Disposition": 'attachment; filename="paper.pdf"'}, data
        if path == "/slow":
            await asyncio.sleep(0.5)
        if path == "/cut":
            return None, {}, b""
        return (200, {"Content-Type": "image/jpeg"}, data) if path.startswith("/pics/") or path == "/slow" else (404, {}, b"no")
    plain, secure = await Site(pages, 8081).start(), await Site(pages, 8443, cert).start()
    world, program = await world_and_program("links", a, b)
    me = await program.login(a)
    m = await me("sendPhoto", chat_id="@ben_b", photo="http://127.0.0.1:8081/pics/cat.jpg")
    same(await whole(me, m["photo"][-1]["file_id"]), data)
    await me("sendPhoto", chat_id=1002, photo="http://127.0.0.1:8081/moved")
    same(world.sent[-1][1]["media"]["file"]["name"], "new cat.jpg")
    m = await me("sendDocument", chat_id=1002, document="http://localhost:8081/far")
    has(m["document"], {"file_name": "paper.pdf", "mime_type": "application/pdf", "file_size": len(data)})
    m = await me("sendDocument", chat_id=1002, document="HTTPS://localhost:8443/slow")
    has(m["document"], {"mime_type": "image/jpeg"})
    m = await me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": "https://localhost:8443/pics/1"}, {"type": "photo", "media": "http://localhost:8081/pics/2"}])
    same(len(m), 2)
    for url, why in [("http://127.0.0.1:8081/none", "failed to get HTTP URL content (404 Not Found)"), ("http://127.0.0.1:8081/round", "failed to get HTTP URL content (too many redirects)"), ("http://127.0.0.1:1/x", None), ("http://127.0.0.1:8081/cut", None),
                     ("https://127.0.0.1:8443/doc", None), ("http://nowhere.invalid/x", None), ("https:///x", None)]:
        answer = await me("sendPhoto", False, chat_id=1002, photo=url)
        has(answer, {"ok": False, "error_code": 400})
        assert why is None or answer["description"] == "Bad Request: " + why, answer
        print(f"      {url}: {answer['description']}")
    same(world.calls["link"], 1, "of all these addresses Telegram only gets http://nowhere.invalid/x")

    address, here = "https://pictures.example.com/", "http://149.154.167.51:8082/"
    near = await Site(lambda path, *more: near.got.append(path) or pages(path, *more), 8082).start("149.154.167.51")
    cat, dog = os.urandom(50_000), os.urandom(60_000)
    world.pages = {address + "cat.jpg": cat, address + "dog.jpg": dog, here + "pics/empty": b""}
    asked = lambda: [world.calls["link"], world.calls["upload.saveFilePart"] + world.calls["upload.saveBigFilePart"] > uploads, len(near.got) - seen]

    async def picture(work, *wanted):
        nonlocal uploads, seen
        world.calls["link"], uploads, seen = 0, world.calls["upload.saveFilePart"] + world.calls["upload.saveBigFilePart"], len(near.got)
        out = await work
        same(asked(), list(wanted))
        return out

    uploads = seen = 0
    m = await picture(me("sendPhoto", chat_id=1002, photo=address + "cat.jpg", caption="by link", has_spoiler=True), 1, False, 0)
    same([await whole(me, m["photo"][-1]["file_id"]) == cat, m["caption"], m["has_media_spoiler"]], [True, "by link", True])
    has(world.sent[-1][1]["media"], {"_": "inputMediaPhotoExternal", "url": address + "cat.jpg", "spoiler": True})
    m = await picture(me("editMessageMedia", chat_id=1002, message_id=m["message_id"], media={"type": "photo", "media": address + "dog.jpg"}), 1, False, 0)
    same(await whole(me, m["photo"][-1]["file_id"]) == dog, True)
    m = await picture(me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": address + name} for name in ("cat.jpg", "dog.jpg")]), 2, False, 0)
    same([await whole(me, one["photo"][-1]["file_id"]) for one in m] == [cat, dog], True)
    for name in ("pics/cat.jpg", "pics/empty"):
        m = await picture(me("sendPhoto", chat_id=1002, photo=here + name), 1, True, 1)
        same(await whole(me, m["photo"][-1]["file_id"]) == data, True, "what Telegram cannot fetch is loaded here")
    m = await picture(me("sendMediaGroup", chat_id=1002, media=[{"type": "photo", "media": one} for one in (address + "cat.jpg", here + "pics/x")]), 2, True, 1)
    same([await whole(me, one["photo"][-1]["file_id"]) for one in m] == [cat, data], True)
    answer = await picture(me("sendPhoto", False, chat_id=1002, photo=here + "none"), 1, False, 1)
    has(answer, {"ok": False, "description": "Bad Request: failed to get HTTP URL content (404 Not Found)"})
    world.refuse["messages.sendMedia"] = [400, "CHAT_SEND_PHOTOS_FORBIDDEN", 1]
    has(await picture(me("sendPhoto", False, chat_id=1002, photo=address + "cat.jpg"), 0, False, 0), {"ok": False})
    await picture(me("sendDocument", chat_id=1002, document=here + "doc"), 0, True, 1)
    for site in (plain, secure, near):
        await site.stop()
    return world, program


@test
async def webhook():
    world, program, me, b = await pair("webhook")
    c = world.add(Person(1003, "1", name="Cleo"))
    folder = os.path.join(RUNS, "webhook_keys")
    os.makedirs(folder, exist_ok=True)
    cert = certificate(folder, "own.example")
    got, answers = [], []

    async def hook(path, headers, body):
        update = json.loads(body)
        got.append((path, headers, update))
        status, more, data = answers.pop(0) if answers else (200, {}, b"")
        return status, more, data
    site = await Site(hook, 8081).start()

    async def wait_for(count, limit=5.0):
        end = time.time() + limit
        while len(got) < count and time.time() < end:
            await asyncio.sleep(0.005)
        same(len(got), count, f"updates at the webhook, info {await me('getWebhookInfo')}")
        out = [u for _, _, u in got]
        got.clear()
        return out
    same(await me("getWebhookInfo"), {"url": "", "has_custom_certificate": False, "pending_update_count": 0})
    world.say(b, me.person, "early")
    await asyncio.sleep(0.2)
    waiting = asyncio.create_task(me("getUpdates", False, offset=10 ** 6, timeout=20))
    await asyncio.sleep(0.2)
    world.say(b, me.person, "early 2")
    has(await waiting, {"ok": True})
    await me("getUpdates", offset=1, timeout=0)
    waiting = asyncio.create_task(me("getUpdates", False, offset=10 ** 7, timeout=20))
    await asyncio.sleep(0.2)
    same(await me("setWebhook", url="http://127.0.0.1:8081/hook/me?a=1", secret_token="s3cret_-", max_connections=5), True)
    has(await waiting, {"ok": False, "error_code": 409})
    took = []
    for i in range(60):
        began = time.time()
        world.say(b, me.person, str(i))
        while not got:
            await asyncio.sleep(0)
        took.append(time.time() - began)
        got.clear()
    print(f"      a message reaches the webhook after {sorted(took)[30] * 1000:.1f} ms (half of them, Telegram's {world.rtt * 1000:.0f} ms included)")
    world.say(b, me.person, "hello")
    update = (await wait_for(1))[0]
    has(update["message"], {"text": "hello", "from": {"id": 1002}})
    world.say(b, me.person, "headers")
    while not got:
        await asyncio.sleep(0.01)
    path, headers, _ = got[0]
    same((path, headers["x-telegram-bot-api-secret-token"], headers["content-type"], headers["host"]), ("/hook/me?a=1", "s3cret_-", "application/json", "127.0.0.1:8081"))
    got.clear()
    same(site.lines, 1, "one connection is used again and again")
    has(await me("getUpdates", False), {"error_code": 409, "description": "Conflict: can't use getUpdates method while webhook is active; use deleteWebhook to delete the webhook first"})
    await asyncio.sleep(0.1)
    info = await me("getWebhookInfo")
    same(info, {"url": "http://127.0.0.1:8081/hook/me?a=1", "has_custom_certificate": False, "pending_update_count": 0, "max_connections": 5, "ip_address": "127.0.0.1"})
    answers += [(500, {}, b""), (200, {"Content-Type": "application/json"}, json.dumps({"method": "sendMessage", "chat_id": 1002, "text": "answer from the hook"}).encode())]
    world.say(b, me.person, "twice")
    update = await wait_for(2)
    same([u["message"]["text"] for u in update], ["twice", "twice"])
    same(update[0]["update_id"], update[1]["update_id"])
    has(await me("getWebhookInfo"), {"last_error_message": "wrong response from the webhook: 500 Internal Server Error"})
    await asyncio.sleep(0.1)
    same(world.sent[-1][1]["message"], "answer from the hook")
    answers += [(200, {"Content-Type": "text/html"}, b"<b>ok</b>"), (429, {"Retry-After": "2"}, b""), (200, {}, b"OK")]
    world.say(b, me.person, "html")
    await wait_for(1)
    began = time.time()
    world.say(b, me.person, "later")
    world.say(c, me.person, "other chat")
    await wait_for(3)
    assert 1.8 < time.time() - began < 3, f"Retry-After: {time.time() - began}"
    await site.stop()
    for i in range(30):
        world.say(b if i % 2 else c, me.person, str(i))
    await asyncio.sleep(2.5)
    info = await me("getWebhookInfo")
    same(info["pending_update_count"], 30)
    assert "connection failed" in info["last_error_message"], info
    site = await Site(hook, 8081).start()
    began = time.time()
    texts = [u["message"]["text"] for u in await wait_for(30, 8)]
    print(f"      {time.time() - began:.1f}s after the webhook is back everything has arrived")
    same([t for t in texts if int(t) % 2], [str(i) for i in range(1, 30, 2)])
    same([t for t in texts if not int(t) % 2], [str(i) for i in range(0, 30, 2)])
    await program.stop()
    world.say(b, me.person, "while stopped")
    await program.start()
    same([u["message"]["text"] for u in await wait_for(1)], ["while stopped"], "the webhook survives a restart")
    await site.stop()
    secure = await Site(hook, 8443, cert).start()
    await me("setWebhook", url="https://127.0.0.1:8443/x")
    world.say(b, me.person, "not trusted")
    await asyncio.sleep(1)
    info = await me("getWebhookInfo")
    assert "SSL error" in info["last_error_message"] and not got, info
    same(await upload(me, "setWebhook", {"certificate": ("c.pem", open(cert[0], "rb").read())}, url="https://127.0.0.1:8443/x"), True)
    same([u["message"]["text"] for u in await wait_for(1)], ["not trusted"])
    has(await me("getWebhookInfo"), {"has_custom_certificate": True})
    await program.stop()
    await program.start()
    world.say(b, me.person, "own certificate")
    same([u["message"]["text"] for u in await wait_for(1)], ["own certificate"])
    for wrong in [dict(url="ftp://x/"), dict(url="http://127.0.0.1/", secret_token="a b"), dict(url="http://127.0.0.1/", secret_token="a" * 257), dict(url="http://nowhere.invalid/"), dict(url="http://127.0.0.1/", ip_address="x"), dict(url="https://127.0.0.1/", certificate="x")]:
        has(await me("setWebhook", False, **wrong), {"ok": False, "error_code": 400})
    has(await me("getWebhookInfo"), {"url": "https://127.0.0.1:8443/x"})
    await secure.stop()
    world.say(b, me.person, "kept for getUpdates")
    await asyncio.sleep(0.3)
    same(await me("deleteWebhook"), True)
    me.offset = 0
    same([u["message"]["text"] for u in await me.updates(1)], ["kept for getUpdates"])
    await me("setWebhook", url="http://127.0.0.1:8081/", drop_pending_updates=True, allowed_updates=["edited_message"])
    has(await me("getWebhookInfo"), {"pending_update_count": 0, "allowed_updates": ["edited_message"]})
    await me("setWebhook", url="")
    has(await me("getWebhookInfo"), {"url": ""})
    return world, program


@test
async def webhook_order():
    a = anna()
    people = [Person(2000 + i, str(i), name=f"P{i}") for i in range(12)]
    world, program = await world_and_program("webhook_order", a, *people, seed=9)
    me = await program.login(a)
    got = []

    async def hook(path, headers, body):
        await asyncio.sleep(world.rng.random() * 0.02)
        m = json.loads(body)["message"]
        if world.rng.random() < 0.01:
            return None, {}, b""
        got.append((m["chat"]["id"], int(m["text"])))
        return 200, {}, b""
    site = await Site(hook, 8081).start()
    await me("setWebhook", url="http://127.0.0.1:8081/", max_connections=8)
    for i in range(1200):
        world.say(people[i % 12], a, str(i))
        if i % 40 == 0:
            await asyncio.sleep(0.02)
        if i == 600:
            await program.stop(signal.SIGKILL)
            await program.start()
    end = time.time() + 40
    while (await me("getWebhookInfo"))["pending_update_count"] and time.time() < end:
        await asyncio.sleep(0.2)
    for person in people:
        texts = [t for c, t in got if c == person.id]
        same(sorted(set(texts)), list(range(person.id - 2000, 1200, 12)), "every update arrives")
        firsts = list(dict.fromkeys(texts))
        same(firsts, sorted(firsts), "in order within a chat")
    double = len(got) - 1200
    print(f"      {double} of 1200 updates came twice after a kill, at most {site.most} at once")
    assert double <= 16 and 2 <= site.most <= 8, (double, site.most)
    await site.stop()
    return world, program


@test
async def file_speed():
    world, program, me, b = await pair("file_speed")
    world.rtt = 0.0
    data = os.urandom(100 << 20)
    began = time.time()
    m = await upload(me, "sendVideo", {"video": ("film.mp4", data)}, chat_id=1002)
    up = time.time() - began
    began = time.time()
    same(await whole(me, m["video"]["file_id"]) == data, True)
    down = time.time() - began
    text = open(f"/proc/{program.process.pid}/status").read()
    peak = int(text.split("VmHWM:")[1].split()[0]) // 1024
    ticks = open(f"/proc/{program.process.pid}/stat").read().rsplit(")", 1)[1].split()
    cpu = (int(ticks[11]) + int(ticks[12])) / os.sysconf("SC_CLK_TCK")
    print(f"      100 MB up in {up:.1f}s, down in {down:.1f}s through a fake Telegram in Python; the program itself used {cpu:.1f}s of processor time and at most {peak} MB of memory")
    return world, program


@test
async def databases():
    a, b = anna(), ben()
    world, program = await world_and_program("databases", a, b)
    me, him = await program.login(a), await program.login(b)
    await me("sendMessage", chat_id="@ben_b", text="hello")
    has((await him.updates(1))[0]["message"], {"text": "hello"})
    data = os.urandom(1000)
    world.say(b, a, "secret words", media=telegram.Shown(world.keep("document", data, 4, "", [])))
    got = (await me.updates(1))[0]["message"]
    same(await whole(me, got["document"]["file_id"]), data)
    world.say(b, a, "secret words that wait")
    await asyncio.sleep(0.3)
    await program.stop()
    place = program.folder + "/accounts/"
    same(sorted(os.listdir(place)), ["1001.db", "1002.db"])
    keys = [k.whole for k in world.keys.values()]
    for name in ("1001.db", "1002.db"):
        raw = open(place + name, "rb").read()
        hidden = [b"secret", b"Anna", b"Ben", b"ben_b", me.token[5:].encode(), him.token[5:].encode(), b'"pts"', *[base64.b64encode(k)[:40] for k in keys], *[k[:32] for k in keys], struct.pack(">q", 1002), struct.pack("<q", 1002)]
        same([h for h in hidden if h in raw], [], f"readable in {name}")
    await program.start()
    same([u["message"]["text"] for u in await me.updates(1)], ["secret words that wait"])
    await program.stop()

    def spoil(name, at, size):
        with open(place + name, "r+b") as f:
            f.seek(at)
            f.write(os.urandom(size))
    size = os.path.getsize(place + "1001.db")
    spoil("1001.db", 0, 4096)
    await program.start()
    has(await him("getMe"), {"id": 1002})
    has(await me("getMe", False), {"error_code": 401})
    me = await program.login(a)
    has(await me("sendMessage", chat_id="@ben_b", text="logged in again"), {"text": "logged in again"})
    same(sorted(n for n in os.listdir(place) if "-" not in n), ["1001.db", "1001.db.damaged", "1002.db"])
    for i in range(300):
        world.say(b, a, f"{i} " + os.urandom(150).hex())
    await asyncio.sleep(1)
    await program.stop()
    size = os.path.getsize(place + "1001.db")
    spoil("1001.db", size - 3 * 4096, 4096)
    world.say(b, a, "after the damage")
    await program.start()
    got = await me.updates(301, 3)
    same(got[-1]["message"]["text"], "after the damage", "a damaged part does not stop the account")
    print(f"      {301 - len(got)} of 300 waiting updates were in the damaged part")
    assert len(got) > 250
    await program.stop()
    key = open(program.folder + "/accounts.key").read()
    os.remove(program.folder + "/accounts.key")
    out = subprocess.run([os.path.join(HERE, "userbot_api")], cwd=program.folder, capture_output=True, text=True, timeout=10)
    same((out.returncode, "accounts.key is missing" in out.stderr), (2, True), out.stderr)
    same(os.path.exists(program.folder + "/accounts.key"), False)
    open(program.folder + "/accounts.key", "w").write(key)
    await program.start()
    has(await me("getMe"), {"id": 1001})
    await me("logOut")
    same(sorted(n for n in os.listdir(place) if "-" not in n), ["1001.db.damaged", "1002.db"])
    has(await him("sendMessage", chat_id="@anna_a", text="still here"), {"text": "still here"})
    return world, program


def plain_requests(token, bodies):
    import socket
    line = socket.create_connection(("127.0.0.1", 8090))
    line.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    took = []
    for method, body in bodies:
        data = json.dumps(body).encode()
        whole = f"POST /user{token}/{method} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {len(data)}\r\n\r\n".encode() + data
        began = time.perf_counter()
        line.sendall(whole)
        answer = b""
        while b"\r\n\r\n" not in answer or len(answer.split(b"\r\n\r\n", 1)[1]) < int(answer.lower().split(b"content-length: ")[1].split(b"\r")[0]):
            answer += line.recv(65536)
        took.append(time.perf_counter() - began)
        assert b'{"ok":true' in answer, answer
    line.close()
    return sorted(took)[len(took) // 2] * 1000


@test
async def speed():
    a, b = anna(), ben()
    world, program = await world_and_program("speed", a, b)
    world.rtt = 0.0
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="0")
    loop = asyncio.get_running_loop()
    local = await loop.run_in_executor(None, plain_requests, me.token, [("getWebhookInfo", {})] * 2000)
    arrived = []
    answer = world.answer

    def timed(session, q):
        began = time.perf_counter()
        found = answer(session, q)
        arrived.append(time.perf_counter() - began)
        return found
    world.answer = timed
    sent = await loop.run_in_executor(None, plain_requests, me.token, [("sendMessage", {"chat_id": 1002, "text": f"<b>n</b> {i}", "parse_mode": "HTML"}) for i in range(500)])
    print(f"      half of all requests take at most: {local:.3f} ms without Telegram, {sent:.2f} ms for sendMessage through this fake Telegram (in Python, on the same computer)")
    return world, program


async def club(name):
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    world, program = await world_and_program(name, a, b, c)
    room, channel = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    world.add(Group(301, "Trio", [a, b, c]))
    a.rooms |= {501, 502}
    b.rooms |= {501}
    c.rooms |= {501}
    office = world.office
    for place in (501, 502):
        office.staff[place, 1001] = {"_": "channelParticipantCreator", "user_id": 1001, "admin_rights": {"_": "chatAdminRights", "anonymous": place == 502}, "rank": "Boss"}
    world.post(room, b, "room one")
    world.post(channel, None, "news one")
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="to ben")
    await me("sendMessage", chat_id="@cleo_c", text="to cleo")
    return world, program, me, office


TEAM, NEWS, TRIO = -BASE - 501, -BASE - 502, -301
STEP = 1 << 20


@test
async def editing():
    world, program, me, office = await club("editing")
    room = world.rooms[501]
    m = await me("sendMessage", chat_id=TEAM, text="first")
    number = m["message_id"]
    m = await me("editMessageText", chat_id=TEAM, message_id=number, text="<b>second</b> try", parse_mode="HTML")
    has(m, {"message_id": number, "text": "second try", "entities": [{"offset": 0, "length": 6, "type": "bold"}], "chat": {"id": TEAM}})
    assert m["edit_date"] > 0
    await me.refused("editMessageText", 400, "Bad Request: message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message", chat_id=TEAM, message_id=number, text="second try", entities=[{"type": "bold", "offset": 0, "length": 6}])
    await me.refused("editMessageText", 400, "Bad Request: message to edit not found", chat_id=TEAM, message_id=9999, text="x")
    await me.refused("editMessageText", 400, "Bad Request: message can't be edited", chat_id=TEAM, message_id=1, text="x")
    await me.refused("editMessageText", 400, "Bad Request: message identifier is not specified", chat_id=TEAM, text="x")
    await me.refused("editMessageText", 400, "Bad Request: message text is empty", chat_id=TEAM, message_id=number)
    await me.refused("editMessageText", 400, "Bad Request: inline messages belong to bots.", inline_message_id="abc", text="x")
    m = await me("editMessageText", chat_id=TEAM, message_id=number, text="see http://a.b/c.", link_preview_options={"prefer_large_media": True, "show_above_text": True})
    has(m, {"text": "see http://a.b/c.", "link_preview_options": {"url": "http://a.b/c", "prefer_large_media": True, "show_above_text": True}})
    private = await me("sendMessage", chat_id=1002, text="hi ben")
    has(await me("editMessageText", chat_id=1002, message_id=private["message_id"], text="hello ben"), {"text": "hello ben", "chat": {"id": 1002}})
    photo = await upload(me, "sendPhoto", {"photo": ("a.jpg", b"p" * 5000)}, chat_id=TEAM, caption="old")
    m = await me("editMessageCaption", chat_id=TEAM, message_id=photo["message_id"], caption="*new*", parse_mode="MarkdownV2")
    has(m, {"caption": "new", "caption_entities": [{"offset": 0, "length": 3, "type": "bold"}], "media_type": "photo"})
    m = await upload(me, "editMessageMedia", {"clip": ("b.mp4", b"v" * 7000)}, chat_id=TEAM, message_id=photo["message_id"], media={"type": "video", "media": "attach://clip", "caption": "film", "duration": 9})
    has(m, {"caption": "film", "media_type": "video", "video": {"file_size": 7000, "duration": 9, "file_name": "b.mp4"}})
    same(await whole(me, m["video"]["file_id"]), b"v" * 7000)
    m = await me("editMessageMedia", chat_id=TEAM, message_id=photo["message_id"], media=json.dumps({"type": "photo", "media": photo["photo"][-1]["file_id"]}))
    has(m, {"media_type": "photo"})
    same("caption" in m, False)
    has(await me("editMessageMedia", False, chat_id=TEAM, message_id=photo["message_id"], media={"type": "sticker", "media": "x"}), {"error_code": 400})
    live = await me("sendLocation", chat_id=1002, latitude=1.5, longitude="2.5", live_period=600)
    has(live, {"location": {"latitude": 1.5, "longitude": 2.5, "live_period": 600}, "media_type": "location"})
    m = await me("editMessageLiveLocation", chat_id=1002, message_id=live["message_id"], latitude=3, longitude=4, heading=90)
    has(m["location"], {"latitude": 3.0, "longitude": 4.0})
    has(world.sent[-1][1]["media"], {"_": "inputMediaGeoLive"})
    has(await me("stopMessageLiveLocation", chat_id=1002, message_id=live["message_id"]), {"media_type": "location"})
    await me("editMessageText", chat_id=TEAM, message_id=number, text="for the pins")
    same(await me("pinChatMessage", chat_id=TEAM, message_id=number, disable_notification=True), True)
    same(await me("pinChatMessage", chat_id=TEAM, message_id=number), True, "pinned already")
    same(await me("pinChatMessage", chat_id=1002, message_id=private["message_id"], only_for_me=True), True)
    has(office.look["pin"], {"pm_oneside": True})
    has((await me("getChat", chat_id=TEAM))["pinned_message"], {"message_id": number, "text": "for the pins"})
    same(await me("unpinChatMessage", chat_id=TEAM), True)
    same(office.pins[id(room)], [])
    await me.refused("unpinChatMessage", 400, "Bad Request: message to unpin not found", chat_id=TEAM)
    await me.refused("pinChatMessage", 400, "Bad Request: message to pin not found", chat_id=TEAM, message_id=9999)
    office.pins[id(room)] = [1, 2, 3]
    same(await me("unpinAllChatMessages", chat_id=TEAM), True)
    same(office.pins[id(room)], [], "all rounds")
    same(await me("setMessageReaction", chat_id=TEAM, message_id=1, reaction=[{"type": "emoji", "emoji": "👍"}, {"type": "custom_emoji", "custom_emoji_id": "77"}], is_big=True), True)
    has((await me("getMessages", chat_id=TEAM, message_id=1))[0], {"reactions": [{"type": {"type": "emoji", "emoji": "👍"}, "total_count": 1, "is_chosen": True}, {"type": {"type": "custom_emoji", "custom_emoji_id": "77"}, "total_count": 1, "is_chosen": True}]})
    same(await me("setMessageReaction", chat_id=TEAM, message_id=1, reaction="👎"), True)
    same(await me("setMessageReaction", chat_id=TEAM, message_id=1, reaction="👎"), True, "the same again")
    same(await me("setMessageReaction", chat_id=TEAM, message_id=1), True, "no reaction")
    same(office.reacted[id(room), 1, 1001], [])
    await me.refused("setMessageReaction", 400, "Bad Request: message to react not found", chat_id=TEAM, message_id=9999, reaction="👎")
    same(await me("deleteMessageReaction", chat_id=TEAM, message_id=1, user_id=1002), True)
    same(await me("deleteAllMessageReactions", chat_id=TEAM, user_id=1003), True)
    same((office.look["messages.deleteParticipantReaction"], office.look["messages.deleteParticipantReactions"]), (1002, 1003))
    for action in ("typing", "upload_photo", "record_voice", "upload_audio", "cancel"):
        same(await me("sendChatAction", chat_id=TEAM, action=action, message_thread_id=5), True)
    same([(t["action"]["_"], t["top_msg_id"]) for t in office.typed], [(f"sendMessage{n}Action", 5) for n in ("Typing", "UploadPhoto", "RecordAudio", "UploadAudio", "Cancel")])
    await me.refused("sendChatAction", 400, "Bad Request: wrong parameter action in request", chat_id=TEAM, action="dance")
    same(await me("deleteMessage", chat_id=TEAM, message_id=number), True)
    await me.refused("deleteMessage", 400, "Bad Request: message to delete not found", chat_id=TEAM, message_id=number)
    same(await me("getMessages", chat_id=TEAM, message_ids=[number, 1]), await me("getMessages", chat_id=TEAM, message_id=1))
    await me.refused("deleteMessage", 400, "Bad Request: message to delete not found", chat_id=1003, message_id=private["message_id"])
    same((id(me.person), private["message_id"]) in office.gone, False, "a message of another chat is never deleted")
    same(await me("deleteMessages", chat_id=1003, message_ids=[private["message_id"], live["message_id"]]), True)
    same((id(me.person), private["message_id"]) in office.gone, False, "also not in a list")
    same(await me("deleteMessage", chat_id=1002, message_id=private["message_id"], revoke=False), True)
    same(office.look["revoke"], False)
    same(await me("deleteMessages", chat_id=1002, message_ids=json.dumps([live["message_id"], 9999])), True)
    same(office.look["revoke"], True)
    world.refuse["channels.deleteMessages"] = [403, "MESSAGE_DELETE_FORBIDDEN", 1]
    await me.refused("deleteMessage", 400, "Bad Request: message can't be deleted", chat_id=TEAM, message_id=1)
    has(await me("deleteMessages", False, chat_id=TEAM, message_ids=list(range(1, 102))), {"error_code": 400})
    has(await me("editMessageReplyMarkup", False, chat_id=TEAM, message_id=1), {"error_code": 400, "description": "Bad Request: only bots can use this method, not user accounts."})
    has(await me("noSuchMethod", False), {"error_code": 404})
    await asyncio.sleep(0.5)
    same(await me("getUpdates", timeout=0), [], "own changes are not reported")
    return world, program


@test
async def forwarding():
    world, program, me, office = await club("forwarding")
    room, channel = world.rooms[501], world.rooms[502]
    await me("getUpdates", timeout=0)
    m = await me("forwardMessage", chat_id=1002, from_chat_id=NEWS, message_id=1, disable_notification=True)
    has(m, {"text": "news one", "chat": {"id": 1002}, "forward_origin": {"type": "channel", "message_id": 1, "chat": {"id": NEWS}}, "outgoing": True})
    has(office.look["forward"], {"silent": True})
    m = await me("copyMessage", chat_id=TEAM, from_chat_id=NEWS, message_id=1)
    same(list(m), ["message_id"])
    has((await me("getMessages", chat_id=TEAM, message_id=m["message_id"]))[0], {"text": "news one", "from": {"id": 1001}})
    same("forward_origin" in (await me("getMessages", chat_id=TEAM, message_id=m["message_id"]))[0], False)
    for i in range(2, 8):
        world.post(room, world.people[1002], f"room {i}")
    many = await me("forwardMessages", chat_id=1003, from_chat_id="@team_room", message_ids=[3, 4, 5])
    same([list(m) for m in many], [["message_id"]] * 3)
    same([m["text"] for m in await me("getMessages", chat_id=1003, message_ids=[m["message_id"] for m in many])], ["room 2", "room 3", "room 4"])
    many = await me("copyMessages", chat_id=1003, from_chat_id=TEAM, message_ids="[3, 888, 5]")
    same([m["text"] for m in await me("getMessages", chat_id=1003, message_ids=[m["message_id"] for m in many])], ["room 2", "room 4"], "missing ones are skipped")
    await me.refused("forwardMessages", 400, "Bad Request: message to forward not found", chat_id=1003, from_chat_id=TEAM, message_ids=[888, 889])
    await me.refused("forwardMessage", 400, "Bad Request: message to forward not found", chat_id=1003, from_chat_id=TEAM, message_id=888)
    await me.refused("copyMessage", 400, "Bad Request: message to copy not found", chat_id=1003, from_chat_id=TEAM, message_id=888)
    await me.refused("forwardMessage", 400, "Bad Request: chat to take the message from not found", chat_id=1003, from_chat_id=-BASE - 9, message_id=8)
    await me.refused("forwardMessage", 400, "Bad Request: chat not found", chat_id=99, from_chat_id=TEAM, message_id=8)
    photo = await upload(me, "sendPhoto", {"photo": ("a.jpg", b"p" * 5000)}, chat_id=TEAM, caption="old")
    m = await me("copyMessage", chat_id=1002, from_chat_id=TEAM, message_id=photo["message_id"], caption="<i>fresh</i>", parse_mode="HTML", reply_parameters={"message_id": 1})
    got = (await me("getMessages", chat_id=1002, message_id=m["message_id"]))[0]
    has(got, {"caption": "fresh", "caption_entities": [{"offset": 0, "length": 5, "type": "italic"}], "media_type": "photo"})
    same(await whole(me, got["photo"][-1]["file_id"]), b"p" * 5000)
    m = await me("copyMessages", chat_id=1002, from_chat_id=TEAM, message_ids=[photo["message_id"]], remove_caption=True)
    same("caption" in (await me("getMessages", chat_id=1002, message_id=m[0]["message_id"]))[0], False)
    await me("copyMessage", chat_id=TEAM, from_chat_id=NEWS, message_id=1, reply_to_message_id=3, message_thread_id=2)
    has(office.look["forward"]["reply_to"], {"reply_to_msg_id": 3, "top_msg_id": 2})
    await me("copyMessage", chat_id=TEAM, from_chat_id=NEWS, message_id=1, message_thread_id=2)
    has(office.look["forward"], {"top_msg_id": 2})
    await me("copyMessage", chat_id=TEAM, from_chat_id=NEWS, message_id=1, reply_parameters={"message_id": 404, "allow_sending_without_reply": True})
    same("reply_to" in office.look["forward"], False)
    world.post(channel, None, "secret", noforwards=True)
    await me.refused("forwardMessage", 400, "Bad Request: message can't be forwarded", chat_id=1002, from_chat_id=NEWS, message_id=2)
    await me.refused("copyMessage", 400, "Bad Request: message can't be copied", chat_id=1002, from_chat_id=NEWS, message_id=2)
    m = await me("sendMessage", chat_id=TEAM, text="see <a href='https://x.y/z'>this</a>", parse_mode="HTML", link_preview_options={"prefer_small_media": True})
    has(m, {"text": "see this", "link_preview_options": {"url": "https://x.y/z", "prefer_small_media": True}})
    has(world.sent[-1][1]["media"], {"_": "inputMediaWebPage", "url": "https://x.y/z", "optional": True})
    m = await me("sendMessage", chat_id=TEAM, text="see https://1.2/3", link_preview_options={"url": "https://4.5/6"})
    has(m["link_preview_options"], {"url": "https://4.5/6"})
    return world, program


@test
async def other_messages():
    world, program, me, office = await club("other_messages")
    m = await me("sendLocation", chat_id=1002, latitude=52.5, longitude=13.25, horizontal_accuracy=10.2)
    has(m["location"], {"latitude": 52.5, "longitude": 13.25, "horizontal_accuracy": 11})
    await me.refused("sendLocation", 400, "Bad Request: longitude is empty", chat_id=1002, latitude=52.5)
    m = await me("sendVenue", chat_id=TEAM, latitude=1, longitude=2, title="Café", address="Main St", foursquare_id="f1")
    has(m["venue"], {"title": "Café", "address": "Main St", "location": {"latitude": 1.0, "longitude": 2.0}})
    has(world.sent[-1][1]["media"], {"provider": "foursquare", "venue_id": "f1"})
    m = await me("sendContact", chat_id=1002, phone_number="+1555", first_name="Zoe", vcard="BEGIN")
    has(m["contact"], {"phone_number": "+1555", "first_name": "Zoe", "vcard": "BEGIN"})
    has(await me("sendDice", chat_id=1002), {"dice": {"emoji": "🎲", "value": 4}, "media_type": "dice"})
    has(await me("sendDice", chat_id=1002, emoji="🎯", disable_notification=True), {"dice": {"emoji": "🎯"}})
    has(world.sent[-1][1], {"silent": True})
    m = await me("sendPoll", chat_id=TEAM, question="Who?", options=["A", {"text": "<b>B</b>", "text_parse_mode": "HTML"}, {"text": "C"}], is_anonymous=False, allows_multiple_answers=True, open_period=60, description="more")
    poll = m["poll"]
    has(poll, {"question": "Who?", "is_anonymous": False, "allows_multiple_answers": True, "allows_revoting": True, "type": "regular", "is_closed": False, "total_voter_count": 0, "open_period": 60})
    same([o["text"] for o in poll["options"]], ["A", "B", "C"])
    same(m["caption"], "more")
    voted = await me("votePoll", chat_id=TEAM, message_id=m["message_id"], option_ids=[1])
    has(voted, {"id": poll["id"], "total_voter_count": 1, "chosen_option_ids": [1]})
    same([o["voter_count"] for o in voted["options"]], [0, 1, 0])
    has(await me("votePoll", False, chat_id=TEAM, message_id=m["message_id"], option_ids=[7]), {"error_code": 400, "description": "Bad Request: the poll has no option 7."})
    has(await me("stopPoll", chat_id=TEAM, message_id=m["message_id"]), {"id": poll["id"], "is_closed": True, "total_voter_count": 1})
    await me.refused("stopPoll", 400, "Bad Request: poll has already been closed", chat_id=TEAM, message_id=m["message_id"])
    m = await me("sendPoll", chat_id=1002, question="2+2", options='["3", "4"]', type="quiz", correct_option_id=1, explanation="_math_", explanation_parse_mode="MarkdownV2")
    has(m["poll"], {"type": "quiz", "allows_revoting": False, "is_anonymous": True})
    has(world.sent[-1][1]["media"], {"correct_answers": [1], "solution": "math", "solution_entities": [{"_": "messageEntityItalic", "offset": 0, "length": 4}]})
    await me.refused("sendPoll", 400, "Bad Request: wrong correct option ID specified", chat_id=1002, question="q", options=["1", "2"], type="quiz", correct_option_ids=[2])
    await me.refused("sendPoll", 400, "Bad Request: poll question must be non-empty", chat_id=1002, question=" ", options=["1", "2"])
    has(await me("sendPoll", False, chat_id=1002, question="q"), {"error_code": 400})
    m = await me("sendChecklist", chat_id=1002, checklist={"title": "Shopping", "tasks": [{"id": 1, "text": "Milk"}, {"id": 5, "text": "*Tea*", "parse_mode": "MarkdownV2"}], "others_can_mark_tasks_as_done": True})
    has(m["checklist"], {"title": "Shopping", "others_can_mark_tasks_as_done": True})
    same([(t["id"], t["text"]) for t in m["checklist"]["tasks"]], [(1, "Milk"), (5, "Tea")])
    m = await me("editMessageChecklist", chat_id=1002, message_id=m["message_id"], checklist={"title": "Done", "tasks": [{"text": "Nothing"}]})
    has(m["checklist"], {"title": "Done"})
    m = await upload(me, "sendPaidMedia", {"one": ("1.jpg", b"1" * 3000), "two": ("2.mp4", b"2" * 4000)}, chat_id=NEWS, star_count=5, media=[{"type": "photo", "media": "attach://one"}, {"type": "video", "media": "attach://two"}], caption="pay")
    has(m, {"caption": "pay", "media_type": "paid_media", "chat": {"id": NEWS}})
    same((m["paid_media"]["star_count"], [p["type"] for p in m["paid_media"]["paid_media"]]), (5, ["photo", "video"]))
    same(await whole(me, m["paid_media"]["paid_media"][1]["video"]["file_id"]), b"2" * 4000, "paid video")
    world.refuse["messages.sendMedia"] = [403, "CHAT_SEND_POLLS_FORBIDDEN", 1]
    await me.refused("sendPoll", 400, "Bad Request: not enough rights to send polls to the chat", chat_id=1002, question="q", options=["1", "2"])
    await me("getUpdates", timeout=0, allowed_updates=["message", "poll", "message_reaction_count"])
    room = world.rooms[501]
    fresh = {"_": "poll", "id": 88, "question": {"_": "textWithEntities", "text": "Now?", "entities": []}, "answers": [{"_": "pollAnswer", "text": {"_": "textWithEntities", "text": t, "entities": []}, "option": telegram.b64(t.encode())} for t in ("yes", "no")], "hash": 0}
    n, _ = world.post(room, world.people[1002], "", media={"_": "messageMediaPoll", "poll": fresh, "results": {"_": "pollResults"}})
    has((await me.updates(1))[0]["message"]["poll"], {"id": "88", "question": "Now?"})
    world.push(me.person, world.wrap(me.person, [{"_": "updateMessagePoll", "poll_id": 88, "results": {"_": "pollResults", "min": True, "total_voters": 3, "results": [{"_": "pollAnswerVoters", "option": telegram.b64(b"no"), "voters": 3, "recent_voters": []}]}}]))
    got = (await me.updates(1))[0]["poll"]
    has(got, {"id": "88", "question": "Now?", "total_voter_count": 3})
    same([(o["text"], o["voter_count"]) for o in got["options"]], [("yes", 0), ("no", 3)])
    world.push(me.person, world.wrap(me.person, [{"_": "updateMessageReactions", "peer": {"_": "peerChannel", "channel_id": 501}, "msg_id": n, "reactions": {"_": "messageReactions", "results": [{"_": "reactionCount", "reaction": {"_": "reactionEmoji", "emoticon": "🔥"}, "count": 4}]}}]))
    has((await me.updates(1))[0]["message_reaction_count"], {"message_id": n, "chat": {"id": TEAM}, "reactions": [{"type": {"type": "emoji", "emoji": "🔥"}, "total_count": 4}]})
    return world, program


@test
async def chat_info():
    world, program, me, office = await club("chat_info")
    room = world.rooms[501]
    office.about.update({501: "We are a team", 1002: "I am Ben"})
    office.look["full", 501] = {"slowmode_seconds": 30, "linked_chat_id": 502, "ttl_period": 86400, "available_reactions": {"_": "chatReactionsSome", "reactions": [{"_": "reactionEmoji", "emoticon": "👍"}]}, "hidden_prehistory": True, "exported_invite": {"_": "chatInviteExported", "link": "https://t.me/+main", "admin_id": 1001, "date": 1, "permanent": True}}
    office.look["full", 1002] = {"birthday": {"_": "birthday", "day": 3, "month": 4}, "personal_channel_id": 502, "personal_channel_message": 1, "disallowed_gifts": {"_": "disallowedGiftsSettings", "disallow_premium_gifts": True}}
    room.more.update(default_banned_rights={"_": "chatBannedRights", "send_polls": True, "send_stickers": True, "until_date": 0}, noforwards=True, forum=True)
    chat = await me("getChat", chat_id="@team_room")
    has(chat, {"id": TEAM, "type": "supergroup", "title": "Team", "username": "team_room", "active_usernames": ["team_room"], "description": "We are a team", "slow_mode_delay": 30, "linked_chat_id": NEWS, "message_auto_delete_time": 86400,
               "invite_link": "https://t.me/+main", "member_count": 3, "is_forum": True, "has_protected_content": True, "available_reactions": [{"type": "emoji", "emoji": "👍"}], "max_reaction_count": 11})
    has(chat["permissions"], {"can_send_messages": True, "can_send_polls": False, "can_send_other_messages": False, "can_send_photos": True, "can_pin_messages": True})
    same("has_visible_history" in chat, False)
    has(await me("getChat", chat_id=1002), {"id": 1002, "type": "private", "first_name": "Ben", "bio": "I am Ben", "birthdate": {"day": 3, "month": 4}, "personal_chat": {"id": NEWS, "title": "News"}, "common_chat_count": 2,
               "accepted_gift_types": {"unlimited_gifts": True, "limited_gifts": True, "unique_gifts": True, "premium_subscription": False, "gifts_from_channels": True}})
    same(set((await me("getChat", chat_id=TRIO))["accepted_gift_types"].values()), {False})
    has(await me("getChat", chat_id=TRIO), {"type": "group", "title": "Trio", "member_count": 3})
    has(await me("getChat", chat_id="me"), {"id": 1001})
    await me.refused("getChat", 400, "Bad Request: chat not found", chat_id="@nobody_here")
    same([await me("getChatMemberCount", chat_id=c) for c in (TEAM, TRIO, 1002, "me")], [3, 3, 2, 1])
    same(await me("setChatTitle", chat_id=TEAM, title="Crew"), True)
    same(await me("setChatTitle", chat_id=TEAM, title="Crew"), True, "the same title again")
    same((await me("getChat", chat_id=TEAM))["title"], "Crew")
    same(await me("setChatTitle", chat_id=TRIO, title="Quartet"), True)
    await me.refused("setChatTitle", 400, "Bad Request: title must be non-empty", chat_id=TEAM, title=" ")
    await me.refused("setChatTitle", 400, "Bad Request: can't change private chat title", chat_id=1002, title="x")
    same(await me("setChatDescription", chat_id=TEAM, description="New words"), True)
    await me.refused("setChatDescription", 400, "Bad Request: chat description is not modified", chat_id=TEAM, description="New words")
    same(await me("setChatDescription", chat_id=TEAM), True)
    same("description" in await me("getChat", chat_id=TEAM), False)
    picture = os.urandom(40_000)
    same(await upload(me, "setChatPhoto", {"photo": ("p.jpg", picture)}, chat_id=TEAM), True)
    photo = (await me("getChat", chat_id=TEAM))["photo"]
    for name, data in (("big_file_id", picture), ("small_file_id", picture[:900])):
        about = await me("getFile", file_id=photo[name])
        same("file_size" in about, False)
        answer = await program.http.get(f"{API}/file/user{me.token}/{about['file_path']}")
        same((answer.status_code, answer.content == data, answer.headers["content-type"]), (200, True, "image/jpeg"), name)
    part = await program.http.get(f"{API}/file/user{me.token}/{about['file_path']}", headers={"Range": "bytes=10-19"})
    same((part.status_code, part.content, part.headers["content-range"]), (206, picture[10:20], "bytes 10-19/900"))
    has(await me("sendPhoto", False, chat_id=1002, photo=photo["big_file_id"]), {"error_code": 400, "description": "Bad Request: can't use file of type chat_photo as photo"})
    sent = await upload(me, "sendPhoto", {"photo": ("q.jpg", picture[:9999])}, chat_id=1002)
    same(await me("setChatPhoto", chat_id=TRIO, photo=sent["photo"][-1]["file_id"]), True)
    assert "photo" in await me("getChat", chat_id=TRIO)
    same(await me("deleteChatPhoto", chat_id=TEAM), True)
    same("photo" in await me("getChat", chat_id=TEAM), False)
    same((await program.http.get(f"{API}/file/user{me.token}/{about['file_path']}")).status_code, 400, "an old photo is gone")
    has(await me("setChatPhoto", False, chat_id=TEAM), {"error_code": 400, "description": "Bad Request: there is no photo in the request"})
    same(await me("setChatStickerSet", chat_id=TEAM, sticker_set_name="frogs"), True)
    same(office.look["stickers"], {"_": "inputStickerSetShortName", "short_name": "frogs"})
    same(await me("deleteChatStickerSet", chat_id=TEAM), True)
    same(office.look["stickers"], {"_": "inputStickerSetEmpty"})
    frog = lambda e: world.keep("document", e.encode() * 500, 2, "image/webp", [{"_": "documentAttributeImageSize", "w": 512, "h": 512}, {"_": "documentAttributeSticker", "alt": e, "stickerset": {"_": "inputStickerSetID", "id": 60, "access_hash": 63}}])
    office.sets["frogs"] = {"id": 60, "name": "frogs", "title": "Frogs", "files": [frog("🐸"), frog("🐊")]}
    icon = world.keep("document", b"icon" * 90, 2, "image/webp", [{"_": "documentAttributeCustomEmoji", "alt": "⭐", "free": True, "stickerset": {"_": "inputStickerSetEmpty"}}])
    office.sets["icons"] = {"id": 61, "name": "icons", "title": "Icons", "files": [icon], "emojis": True, "special": "inputStickerSetEmojiDefaultTopicIcons"}
    found = await me("getStickerSet", name="frogs")
    has(found, {"name": "frogs", "title": "Frogs", "sticker_type": "regular"})
    same([(s["emoji"], s["set_name"], s["width"]) for s in found["stickers"]], [("🐸", "frogs", 512), ("🐊", "frogs", 512)])
    for file in office.sets["frogs"]["files"] + [icon]:
        file.version += 1
    same(await whole(me, found["stickers"][1]["file_id"]), "🐊".encode() * 500, "renewed through the set")
    has((await me("getForumTopicIconStickers"))[0], {"type": "custom_emoji", "emoji": "⭐", "custom_emoji_id": str(icon.id)})
    emoji = (await me("getCustomEmojiStickers", custom_emoji_ids=[str(icon.id), "5"]))[0]
    icon.version += 1
    same(await whole(me, emoji["file_id"]), b"icon" * 90, "renewed through its number")
    await me.refused("getStickerSet", 400, "Bad Request: STICKERSET_INVALID", name="nothing")
    has((await me("getUserChatBoosts", chat_id=NEWS, user_id=1002))["boosts"][0], {"boost_id": "b1", "source": {"source": "premium", "user": {"id": 1002}}})
    same(await me("leaveChat", chat_id=TEAM), True)
    same(await me("leaveChat", chat_id=TEAM), True, "left already")
    same(await me("leaveChat", chat_id=TRIO), True)
    same(me.person in world.groups[301].members, False)
    has(await me("leaveChat", False, chat_id=1002), {"error_code": 400})
    return world, program


@test
async def members():
    world, program, me, office = await club("members")
    room, ben_, cleo = world.rooms[501], world.people[1002], world.people[1003]
    has(await me("getChatMember", chat_id=TEAM, user_id=1001), {"status": "creator", "custom_title": "Boss", "is_anonymous": False, "user": {"id": 1001}})
    has(await me("getChatMember", chat_id=TEAM, user_id="@ben_b"), {"status": "member", "user": {"id": 1002, "first_name": "Ben"}})
    has(await me("getChatMember", chat_id=TRIO, user_id=1003), {"status": "member", "user": {"id": 1003}})
    has(await me("getChatMember", chat_id=TRIO, user_id=1001), {"status": "creator"})
    has(await me("getChatMember", chat_id=NEWS, user_id=1003), {"status": "left"})
    await me.refused("getChatMember", 400, "Bad Request: user not found", chat_id=TEAM, user_id=4242)
    same(await me("restrictChatMember", chat_id=TEAM, user_id=1002, permissions={"can_send_messages": True, "can_send_photos": True}, until_date=2000000000), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "restricted", "is_member": True, "until_date": 2000000000, "can_send_messages": True, "can_send_photos": True, "can_send_videos": False, "can_send_other_messages": False, "can_pin_messages": False, "can_react_to_messages": True})
    same(await me("restrictChatMember", chat_id=TEAM, user_id=1002, permissions=json.dumps({"can_send_other_messages": True})), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"can_send_messages": True, "can_send_audios": True, "can_send_other_messages": True, "can_send_polls": False, "until_date": 0})
    same(await me("restrictChatMember", chat_id=TEAM, user_id=1002, permissions={"can_send_other_messages": True}, use_independent_chat_permissions=True), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"can_send_messages": False, "can_send_audios": False, "can_send_other_messages": True})
    await me.refused("restrictChatMember", 400, "Bad Request: method is available only in supergroups", chat_id=NEWS, user_id=1002, permissions={})
    await me.refused("restrictChatMember", 400, "Bad Request: user is an administrator of the chat", chat_id=TEAM, user_id=1001, permissions={})
    has(await me("restrictChatMember", False, chat_id=TEAM, user_id=1002), {"error_code": 400})
    same(await me("unbanChatMember", chat_id=TEAM, user_id=1002, only_if_banned=True), True)
    same(1002 in [p.id for p in world.members(room)], True, "a restricted member is not removed")
    same(await me("banChatMember", chat_id=TEAM, user_id=1002, revoke_messages=True), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "kicked", "until_date": 0})
    same(world.calls["channels.deleteParticipantHistory"], 3, "all rounds")
    same([m["user"]["id"] for m in (await me("getChatMembers", chat_id=TEAM, filter="banned"))["members"]], [1002])
    same(await me("unbanChatMember", chat_id=TEAM, user_id=1002), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "left"})
    same(await me("unbanChatMember", chat_id=TEAM, user_id=1003), True)
    same(501 in cleo.rooms, False, "unban of a member removes them, as in the Bot API")
    same(await me("addChatMembers", chat_id=TEAM, user_ids=[1002, "@cleo_c"]), {"missing_user_ids": []})
    same(501 in cleo.rooms and 501 in ben_.rooms, True)
    same(await me("promoteChatMember", chat_id=TEAM, user_id=1002, can_delete_messages=True, can_manage_video_chats=True, can_pin_messages="true"), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "administrator", "can_be_edited": True, "can_manage_chat": True, "can_delete_messages": True, "can_manage_video_chats": True, "can_pin_messages": True, "can_promote_members": False, "is_anonymous": False})
    same("can_post_messages" in await me("getChatMember", chat_id=TEAM, user_id=1002), False)
    same(await me("setChatAdministratorCustomTitle", chat_id=TEAM, user_id=1002, custom_title="Helper"), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"custom_title": "Helper", "can_delete_messages": True})
    await me.refused("setChatAdministratorCustomTitle", 400, "Bad Request: user is not an administrator", chat_id=TEAM, user_id=1003, custom_title="x")
    ben_.more["bot"] = True
    ben_.more["bot_info_version"] = 1
    same([m["user"]["id"] for m in await me("getChatAdministrators", chat_id=TEAM)], [1001])
    same([m["user"]["id"] for m in await me("getChatAdministrators", chat_id=TEAM, return_bots=True)], [1001, 1002])
    ben_.more.clear()
    same(await me("promoteChatMember", chat_id=TEAM, user_id=1002), True)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "member"})
    same(await me("promoteChatMember", chat_id=TRIO, user_id=1002, can_manage_chat=True), True)
    has(await me("getChatMember", chat_id=TRIO, user_id=1002), {"status": "administrator", "can_delete_messages": True, "can_promote_members": False})
    same([m["user"]["id"] for m in await me("getChatAdministrators", chat_id=TRIO)], [1001, 1002])
    await me.refused("getChatAdministrators", 400, "Bad Request: there are no administrators in the private chat", chat_id=1002)
    same(await me("setChatMemberTag", chat_id=TEAM, user_id=1003, tag="Star"), True)
    same(office.look["rank"], (1003, "Star"))
    has(await me("getChatMembers", chat_id=TEAM, limit=2), {"total_count": 3})
    same([m["user"]["id"] for m in (await me("getChatMembers", chat_id=TEAM, offset=2))["members"]], [1003])
    same([m["user"]["id"] for m in (await me("getChatMembers", chat_id=TEAM, query="cle"))["members"]], [1003])
    same([m["user"]["id"] for m in (await me("getChatMembers", chat_id=TRIO, query="cle"))["members"]], [1003])
    same(await me("setChatPermissions", chat_id=TEAM, permissions={"can_send_messages": True, "can_pin_messages": True}), True)
    same(await me("setChatPermissions", chat_id=TEAM, permissions={"can_send_messages": True, "can_pin_messages": True}), True, "the same again")
    has((await me("getChat", chat_id=TEAM))["permissions"], {"can_send_messages": True, "can_send_photos": False, "can_manage_topics": True, "can_edit_tag": True, "can_invite_users": False})
    same(await me("banChatSenderChat", chat_id=TEAM, sender_chat_id=NEWS), True)
    same(-BASE - 502 in [-BASE - k[1] for k in office.staff if k[0] == 501], True)
    same(await me("unbanChatSenderChat", chat_id=TEAM, sender_chat_id=NEWS), True)
    same((501, 502) in office.staff, False)
    same(await me("banChatMember", chat_id=TRIO, user_id=1003), True)
    same([p.id for p in world.groups[301].members], [1001, 1002])
    cleo.private = True
    same(await me("addChatMembers", chat_id=TRIO, user_id=1003), {"missing_user_ids": [1003]})
    await me.refused("unbanChatMember", 400, "Bad Request: method is available only in supergroup and channel chats", chat_id=TRIO, user_id=1003)
    office.staff.pop((501, 1001))
    await me.refused("banChatMember", 400, "Bad Request: not enough rights", chat_id=TEAM, user_id=1002)
    stranger = world.add(Person(1009, "15550001009", name="Shy"))
    stranger.shy = True
    stranger.rooms |= {501}
    office.staff[501, 1001] = {"_": "channelParticipantCreator", "user_id": 1001, "admin_rights": {"_": "chatAdminRights"}}
    await me.refused("banChatMember", 400, "Bad Request: user not found", chat_id=TEAM, user_id=1009)
    await me("getUpdates", timeout=0)
    world.post(room, stranger, "buy now")
    has((await me.updates(1))[0]["message"], {"text": "buy now", "from": {"id": 1009, "first_name": "Shy"}})
    same(await me("banChatMember", chat_id=TEAM, user_id=1009), True, "someone only known from a message")
    has(await me("getChatMember", chat_id=TEAM, user_id=1009), {"status": "kicked"})
    has(await me("sendMessage", chat_id=1009, text="why?"), {"chat": {"id": 1009}})
    assert world.calls["from message"] >= 3
    return world, program


@test
async def invites_and_topics():
    world, program, me, office = await club("invites_and_topics")
    room, cleo = world.rooms[501], world.people[1003]
    link = await me("exportChatInviteLink", chat_id=TEAM)
    same(link, "https://t.me/+hash1")
    made = await me("createChatInviteLink", chat_id=TEAM, name="Party", expire_date=2000000000, member_limit=5)
    has(made, {"invite_link": "https://t.me/+hash2", "name": "Party", "expire_date": 2000000000, "member_limit": 5, "creates_join_request": False, "is_primary": False, "is_revoked": False, "creator": {"id": 1001}})
    has(await me("editChatInviteLink", chat_id=TEAM, invite_link=made["invite_link"], name="Later"), {"name": "Later", "invite_link": made["invite_link"]})
    same("member_limit" in await me("editChatInviteLink", chat_id=TEAM, invite_link=made["invite_link"], name="Later"), False)
    has(await me("createChatSubscriptionInviteLink", chat_id=NEWS, subscription_period=2592000, subscription_price=50), {"subscription_period": 2592000, "subscription_price": 50})
    has(await me("revokeChatInviteLink", chat_id=TEAM, invite_link=made["invite_link"]), {"is_revoked": True})
    has(await me("getChatInviteLinks", chat_id=TEAM), {"total_count": 1})
    has(await me("getChatInviteLinks", chat_id=TEAM, revoked=True), {"total_count": 1})
    await me.refused("revokeChatInviteLink", 400, "Bad Request: the invite link is wrong or has expired.", chat_id=TEAM, invite_link="https://t.me/+nope")
    ask = await me("createChatInviteLink", chat_id=TEAM, creates_join_request=True)
    world.people[1002].rooms.clear()
    him = await program.login(world.people[1002])
    has(await him("getInviteLinkInfo", invite_link=ask["invite_link"]), {"is_member": False, "title": "Team", "type": "supergroup", "member_count": 2, "creates_join_request": True, "description": "abc"})
    same(await him("joinChat", invite_link=ask["invite_link"]), {"status": "requested"})
    has((await me("getChatJoinRequests", chat_id=TEAM))["requests"][0], {"user": {"id": 1002}, "bio": "please"})
    same(await me("approveChatJoinRequest", chat_id=TEAM, user_id=1002), True)
    same(501 in world.people[1002].rooms, True)
    has(await me("declineChatJoinRequest", False, chat_id=TEAM, user_id=1002), {"error_code": 400})
    has(await him("joinChat", invite_link=link), {"status": "joined", "chat": {"id": TEAM, "title": "Team"}})
    world.people[1002].rooms.clear()
    has(await him("joinChat", chat_id="t.me/joinchat/hash1"), {"status": "joined", "chat": {"id": TEAM}})
    has(await him("joinChat", chat_id=link), {"status": "joined", "chat": {"id": TEAM}})
    has(await him("getInviteLinkInfo", invite_link=link), {"is_member": True, "chat": {"id": TEAM}})
    world.people[1002].rooms.clear()
    has(await him("joinChat", chat_id="@team_room"), {"status": "joined", "chat": {"id": TEAM}})
    has(await him("joinChat", chat_id="@team_room"), {"status": "joined"})
    await him.refused("joinChat", 400, "Bad Request: the invite link is wrong or has expired.", invite_link=made["invite_link"])
    await him("getUpdates", timeout=0)
    world.post(room, cleo, "welcome")
    has((await him.updates(1))[0]["message"], {"text": "welcome", "chat": {"id": TEAM}})
    topic = await me("createForumTopic", chat_id=TEAM, name="Ideas", icon_color=16766590, icon_custom_emoji_id="123")
    has(topic, {"name": "Ideas", "icon_color": 16766590, "icon_custom_emoji_id": "123"})
    has((await him.updates(1))[0]["message"], {"service_type": "TopicCreate", "forum_topic_created": {"name": "Ideas"}})
    thread = topic["message_thread_id"]
    same(await me("editForumTopic", chat_id=TEAM, message_thread_id=thread, name="Plans", icon_custom_emoji_id=""), True)
    same(await me("closeForumTopic", chat_id=TEAM, message_thread_id=thread), True)
    await me.refused("closeForumTopic", 400, "Bad Request: TOPIC_NOT_MODIFIED", chat_id=TEAM, message_thread_id=thread)
    has((await me("getForumTopics", chat_id=TEAM))["topics"][0], {"message_thread_id": thread, "name": "Plans", "is_closed": True, "is_hidden": False})
    same(await me("reopenForumTopic", chat_id=TEAM, message_thread_id=thread), True)
    for method in ("closeGeneralForumTopic", "reopenGeneralForumTopic", "hideGeneralForumTopic", "unhideGeneralForumTopic"):
        same(await me(method, chat_id=TEAM), True, method)
    same(await me("editGeneralForumTopic", chat_id=TEAM, name="Lobby"), True)
    has(office.topics[501][1], {"title": "Lobby", "closed": False, "hidden": False})
    same(await me("unpinAllForumTopicMessages", chat_id=TEAM, message_thread_id=thread), True)
    same(office.look["unpin all"]["top_msg_id"], thread)
    same(await me("unpinAllGeneralForumTopicMessages", chat_id=TEAM), True)
    same(office.look["unpin all"]["top_msg_id"], 1)
    same(await me("deleteForumTopic", chat_id=TEAM, message_thread_id=thread), True)
    same(thread in office.topics[501], False)
    await me.refused("closeForumTopic", 400, "Bad Request: message_thread_id is empty", chat_id=TEAM)
    return world, program


@test
async def own_account():
    world, program, me, office = await club("own_account")
    room, ben_ = world.rooms[501], world.people[1002]
    for i in range(2, 31):
        world.post(room, ben_, f"line {i}", quiet=True)
    world.say(ben_, me.person, "answer from ben")
    chats = await me("getChats")
    same({c["chat"]["id"] for c in chats["chats"]}, {TEAM, NEWS, 1002, 1003})
    row = next(c for c in chats["chats"] if c["chat"]["id"] == TEAM)
    has(row, {"last_message": {"text": "line 30", "from": {"id": 1002}}, "unread_count": 0, "is_pinned": False, "is_muted": False, "chat": {"title": "Team"}})
    world.dialog_page = 2
    seen, more = [], {}
    for _ in range(5):
        page = await me("getChats", limit=2, **more)
        seen += [c["chat"]["id"] for c in page["chats"]]
        if "next_offset" not in page:
            break
        more = {"offset": page["next_offset"]}
    same((len(seen), set(seen)), (4, {TEAM, NEWS, 1002, 1003}), "all pages")
    world.dialog_page = 100
    for size in (1, 2, 3):
        for places in itertools.chain.from_iterable(itertools.combinations(range(4), n) for n in range(1, 5)):
            world.undated = {abs(seen[i]) % BASE for i in places}
            found, more = [], {}
            for _ in range(6):
                page = await me("getChats", limit=size, **more)
                assert len(page["chats"]) <= size, (size, places, page)
                found += [c["chat"]["id"] for c in page["chats"]]
                same({abs(c["chat"]["id"]) % BASE for c in page["chats"] if "last_message" not in c} - world.undated, set(), "only those have no last message")
                if "next_offset" not in page:
                    break
                more = {"offset": page["next_offset"]}
            same((found, [i for i, c in enumerate(found) if c in seen]), (seen, [0, 1, 2, 3]), f"pages of {size}, without a date at {places}")
    world.undated = set()
    await me.refused("getChats", 400, "Bad Request: offset must be the next_offset of the answer before.", offset="null_5_1002")
    page = await me("getChatHistory", chat_id=TEAM, limit=3)
    same((page["total_count"], [m["text"] for m in page["messages"]]), (30, ["line 30", "line 29", "line 28"]))
    page = await me("getChatHistory", chat_id=TEAM, limit=3, offset_id=page["messages"][-1]["message_id"])
    same([m["text"] for m in page["messages"]], ["line 27", "line 26", "line 25"])
    same([m["text"] for m in (await me("getChatHistory", chat_id=1002))["messages"]], ["answer from ben", "to ben"])
    world.post(room, ben_, "in the thread", quiet=True, reply_to={"_": "messageReplyHeader", "reply_to_msg_id": 5})
    same([m["text"] for m in (await me("getChatHistory", chat_id=TEAM, message_thread_id=5))["messages"]], ["in the thread"])
    same([m["text"] for m in (await me("searchMessages", chat_id=TEAM, query="LINE 2", limit=2))["messages"]], ["line 29", "line 28"])
    same((await me("searchMessages", chat_id=TEAM, from_user_id=1001))["total_count"], 0)
    photo = await upload(me, "sendPhoto", {"photo": ("a.jpg", b"p" * 5000)}, chat_id=TEAM, caption="pic")
    same([m["message_id"] for m in (await me("searchMessages", chat_id=TEAM, filter="photo"))["messages"]], [photo["message_id"]])
    has(await me("searchMessages", False, chat_id=TEAM, filter="nonsense"), {"error_code": 400})
    page = await me("searchMessages", query="ben", limit=1)
    same((page["total_count"], len(page["messages"]), page["next_offset"].count("_")), (2, 1, 2))
    await me("searchMessages", query="ben", limit=1, offset=page["next_offset"])
    has(await me("searchMessages", False, query="ben", offset="junk"), {"error_code": 400})
    same(await me("readChatHistory", chat_id=TEAM), True)
    same(await me("readChatHistory", chat_id=1002, message_id=2), True)
    same((office.seen_up_to[501], office.seen_up_to[1002]), (("channels.readHistory", 0), ("messages.readHistory", 2)))
    same(await me("readChatHistory", chat_id=TEAM, message_thread_id=5, message_id=9), True)
    same(office.seen_up_to[501], ("messages.readDiscussion", 9))
    world.people[1003].private = True
    group = await me("createGroup", title="Trip", user_ids=[1002, 1003])
    has(group, {"id": -777, "type": "group", "title": "Trip", "missing_user_ids": [1003]})
    has(await me("sendMessage", chat_id=-777, text="hello all"), {"chat": {"id": -777}})
    made = await me("createSupergroup", title="Big", description="many", is_forum=True)
    has(made, {"type": "supergroup", "title": "Big", "is_forum": True})
    has(await me("getChat", chat_id=made["id"]), {"description": "many"})
    has(await me("sendMessage", chat_id=made["id"], text="first here"), {"chat": {"id": made["id"]}})
    has(await me("createChannel", title="My news"), {"type": "channel", "title": "My news"})
    same(await me("getContacts"), [])
    has(await me("addContact", user_id=1002, first_name="Benny"), {"id": 1002, "first_name": "Benny"})
    has(await me("addContact", phone_number="+1 555 000 1003", first_name="C"), {"id": 1003, "phone_number": "15550001003"})
    has(await me("addContact", False, phone_number="+1999", first_name="C"), {"error_code": 400})
    same([c["id"] for c in await me("getContacts")], [1002, 1003])
    same(await me("deleteContacts", user_ids=[1002]), True)
    same([c["id"] for c in await me("getContacts")], [1003])
    same(await me("blockUser", user_id=1003), True)
    same(office.blocked, {1003})
    same(await me("unblockUser", user_id=1003), True)
    same(office.blocked, set())
    same([c["id"] for c in await me("getCommonChats", user_id=1002)], [TEAM])
    same(await me("setMyName", first_name="Annika", last_name="K"), True)
    same(await me("setMyDescription", description="about me"), True)
    has(await me("getMe"), {"first_name": "Annika"})
    same((await me("getChat", chat_id="me"))["bio"], "about me")
    same([await me("getMyName"), await me("getMyDescription"), await me("getMyShortDescription")], [{"name": "Annika K"}, {"description": "about me"}, {"short_description": "about me"}])
    same(await me("setMyShortDescription", short_description="shorter"), True)
    same(await me("getMyDescription"), {"description": "shorter"})
    same(await me("setMyName", name="Solo"), True)
    same(await me("getMyName"), {"name": "Solo K"})
    for method in ("verifyUser", "sendMessageDraft", "sendWidget", "setGameScore"):
        await me.refused(method, 400, "Bad Request: only bots can use this method, not user accounts.")
    same(await me("setMyUsername", username="@annika_k"), True)
    same(await me("setMyUsername", username="annika_k"), True, "the same again")
    has(await me("getMe"), {"username": "annika_k"})
    faces = [os.urandom(3000 + i) for i in range(3)]
    same(await upload(me, "setMyProfilePhoto", {"photo": ("1.jpg", faces[0])}), True)
    same(await upload(me, "setMyProfilePhoto", {"pic": ("2.jpg", faces[1])}, photo={"type": "static", "photo": "attach://pic"}), True)
    same(await me("setMyProfilePhoto", photo=photo["photo"][-1]["file_id"]), True)
    found = await me("getUserProfilePhotos", user_id="me")
    same((found["total_count"], len(found["photos"])), (3, 3))
    for file in world.files.values():
        file.version += 1
    same(await whole(me, found["photos"][1][-1]["file_id"]), faces[1], "renewed through the profile")
    same(len((await me("getUserProfilePhotos", user_id=1001, offset=1, limit=1))["photos"]), 1)
    same(await me("removeMyProfilePhoto"), True)
    same((await me("getUserProfilePhotos", user_id="me"))["total_count"], 2)
    has(await me("answerCallbackQuery", False, callback_query_id="1"), {"error_code": 400})
    return world, program


@test
async def big_body():
    a = anna()
    world, program = await world_and_program("big_body", a)
    me = await program.login(a)

    async def late_reader(method, path, size, kind="application/json"):
        reader, writer = await asyncio.open_connection("127.0.0.1", 8090)
        writer.write(f"{method} {path} HTTP/1.1\r\nhost: x\r\ncontent-type: {kind}\r\ncontent-length: {size}\r\n\r\n".encode() + b"x" * size)
        try:
            await writer.drain()
            await asyncio.sleep(0.3)
            head = await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"), 5)
            length = next(int(line.split(b":")[1]) for line in head.split(b"\r\n") if line.lower().startswith(b"content-length"))
            await reader.readexactly(length)
            writer.write(f"GET /user{me.token}/getMe HTTP/1.1\r\nhost: x\r\n\r\n".encode())
            again = await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"), 5)
            return int(head.split()[1]), int(again.split()[1])
        except Exception as e:
            return type(e).__name__
        finally:
            writer.close()

    whole = f"/user{me.token}/sendMessage"
    results = await asyncio.gather(
        late_reader("POST", whole, 5 << 20), late_reader("POST", "/user1:nope/sendDocument", 20 << 20, "multipart/form-data; boundary=x"),
        late_reader("POST", "/nothing", 20 << 20), late_reader("PUT", whole, 20 << 20), late_reader("POST", whole, 20 << 20, "multipart/form-data"))
    same(results, [(413, 200), (401, 200), (404, 200), (405, 200), (400, 200)])
    answer = await asyncio.create_subprocess_exec("curl", "-s", "-m", "10", "-H", "Expect: 100-continue", "-w", " %{size_upload}", "--data-binary", "@/proc/self/exe", f"{API}/user1:nope/sendDocument", stdout=subprocess.PIPE)
    out = (await answer.communicate())[0]
    same((b'"error_code":401' in out, out.split()[-1]), (True, b"0"), "nothing is uploaded with a wrong token")
    return world, program


@test
async def who_is_it():
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    helper = Person(1004, "15550001004", name="Helper", username="helper_bot")
    helper.more["bot"] = True
    helper.more["bot_info_version"] = 1
    world, program = await world_and_program("who_is_it", a, b)
    room = world.add(Room(501, "Team"))
    a.rooms |= {501}
    world.post(room, b, "room one")
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="to ben")
    await me("getUpdates", timeout=0)
    world.add(c)
    asked = world.calls["updates.getDifference"]
    world.say(c, a, "who am I", short=True)
    has((await me.updates(1))[0]["message"], {"text": "who am I", "from": {"id": 1003, "first_name": "Cleo", "username": "cleo_c"}, "chat": {"id": 1003, "type": "private", "first_name": "Cleo"}})
    same(world.calls["updates.getDifference"], asked + 1, "the names are fetched")
    has(await me("sendMessage", chat_id=1003, text="now I know you"), {"chat": {"id": 1003}})
    n = world.say(c, a, "again", short=True)
    has((await me.updates(1))[0]["message"], {"text": "again", "from": {"first_name": "Cleo"}})
    same(world.calls["updates.getDifference"], asked + 1, "and only once")
    same(await me("setMessageReaction", chat_id=1003, message_id=a.next_id - 1, reaction="👍"), True)
    news, far = world.add(Room(502, "News", broadcast=True)), world.add(Room(503, "Far away", broadcast=True, username="far_away"))
    world.post(far, None, "far one")
    far.shy = True
    header = lambda **more: {"_": "messageFwdHeader", "date": 1700000000, **more}
    from_news = header(from_id={"_": "peerChannel", "channel_id": 502}, channel_post=7, post_author="Ed")
    world.say(b, a, "forwarded", short=True, fwd_from=from_news)
    world.add(helper)
    world.say(b, a, "by a bot", short=True, via_bot_id=1004)
    world.say(b, a, "from somebody", short=True, fwd_from=header(from_name="Nobody"))
    got = [u["message"] for u in await me.updates(3)]
    same([m["text"] for m in got], ["forwarded", "by a bot", "from somebody"])
    has(got[0]["forward_origin"], {"type": "channel", "chat": {"id": NEWS, "title": "News", "type": "channel"}, "message_id": 7, "author_signature": "Ed", "date": 1700000000})
    has(got[1]["via_bot"], {"id": 1004, "username": "helper_bot", "is_bot": True})
    has(got[2]["forward_origin"], {"type": "hidden_user", "sender_user_name": "Nobody"})
    eve = world.add(Person(1005, "15550001005", name="Eve"))
    _, update = world.post(room, eve, "no names", quiet=True)
    world.push(a, {"_": "updateShort", "update": update, "date": 1700000000})
    world.post(room, b, "after it")
    got = [u["message"] for u in await me.updates(2)]
    same([(m["text"], m["from"]["first_name"]) for m in got], [("no names", "Eve"), ("after it", "Ben")])
    fay = world.add(Person(1006, "15550001006", name="Fay"))
    world.refuse["updates.getChannelDifference"] = [400, "CHANNEL_PRIVATE", 1]
    _, update = world.post(room, fay, "names refused", quiet=True)
    world.push(a, {"_": "updateShort", "update": update, "date": 1700000000})
    has((await me.updates(1))[0]["message"], {"text": "names refused", "from": {"id": 1006}})
    world.post(room, b, "goes on")
    has((await me.updates(1))[0]["message"], {"text": "goes on"})
    _, update = world.post(room, b, "from far away", quiet=True, fwd_from=header(from_id={"_": "peerChannel", "channel_id": 503}, channel_post=1))
    world.push(a, world.wrap(a, [update], [b], [room, far]))
    origin = (await me.updates(1))[0]["message"]["forward_origin"]
    has(origin, {"type": "channel", "chat": {"id": -BASE - 503, "title": "Far away", "username": "far_away"}, "message_id": 1})
    has(await me("getChat", chat_id=origin["chat"]["id"]), {"title": "Far away", "type": "channel"})
    same(world.calls["from message"], 1, "opened through the message")
    same([m["text"] for m in (await me("getChatHistory", chat_id=origin["chat"]["id"]))["messages"]], ["far one"])
    same([m["text"] for m in await me("getMessages", chat_id=origin["chat"]["id"], message_id=origin["message_id"])], ["far one"], "the original post")
    return world, program


@test
async def many_behind():
    a, b = anna(), ben()
    world, program = await world_and_program("many_behind", a, b)
    rooms = [world.add(Room(1000 + i, f"Room {i}")) for i in range(250)]
    for room in rooms:
        a.rooms.add(room.id)
        world.post(room, b, "old")
        room.changed = 0
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="0")
    await me("getUpdates", timeout=0)
    await asyncio.sleep(0.5)
    await program.stop()
    for room in rooms:
        for i in range(3):
            world.post(room, b, f"missed {room.id} {i}", quiet=True)
    world.say(b, a, "missed in private")
    world.flood = (100, 5, time.time(), 0)
    world.refuse["updates.getDifference"] = [420, "FLOOD_WAIT_4", 1]
    await program.start()
    began = time.time()
    seen, live, order = collections.Counter(), {}, collections.defaultdict(list)
    todo = asyncio.create_task(asyncio.sleep(0))

    async def talk():
        for n in range(3):
            await asyncio.sleep(1.2 if n else 0.8)
            for room in rooms:
                live[f"live {room.id} {n}"] = time.time()
                world.post(room, b, f"live {room.id} {n}")
            live[f"private {n}"] = time.time()
            world.say(b, a, f"private {n}")

    todo = asyncio.create_task(talk())
    late, offset, wanted = [], 0, 250 * 6 + 4
    while sum(seen.values()) < wanted and time.time() - began < 40:
        for u in await me("getUpdates", offset=offset, timeout=2):
            offset = u["update_id"] + 1
            text = u["message"]["text"]
            seen[text] += 1
            order[u["message"]["chat"]["id"]].append(text.split()[0])
            if text in live:
                late.append(time.time() - live[text])
    await todo
    same((len(seen), max(seen.values())), (wanted, 1), "nothing is lost and nothing comes twice")
    late.sort()
    print(f"      250 chats behind, Telegram refuses {world.calls['flood']} of {world.calls['updates.getChannelDifference']} questions: new messages come after {late[len(late) // 2] * 1000:.0f} ms, slowest {late[-1] * 1000:.0f} ms, all missed ones are there after {time.time() - began:.1f} s")
    assert late[-1] < 1.5, late[-1]
    assert world.calls["flood"] <= 40, world.calls["flood"]
    await asyncio.sleep(1)
    same(await me("getUpdates", offset=offset, timeout=0), [])
    asked = world.calls["updates.getChannelDifference"]
    world.post(rooms[0], b, "all is well")
    has((await me("getUpdates", offset=offset, timeout=5))[0]["message"], {"text": "all is well"})
    same(world.calls["updates.getChannelDifference"], asked)
    return world, program


@test
async def no_position():
    a, b = anna(), ben()
    world, program = await world_and_program("no_position", a, b)
    room, other = world.add(Room(501, "Team")), world.add(Room(502, "Other"))
    a.rooms |= {501, 502}
    world.post(room, b, "old")
    world.refuse["updates.getState"] = [500, "RPC_CALL_FAIL", 3]
    me = await program.login(a)
    for body in ({"_": "updatesTooLong"}, world.wrap(a, [{"_": "updateChannelTooLong", "channel_id": 501}]), world.wrap(a, [{"_": "updateChannelTooLong", "channel_id": 777, "pts": 5}]), world.wrap(a, [{"_": "updateChannelTooLong", "channel_id": 778}])):
        world.push(a, body)
    world.post(room, b, "before the position")
    has((await me.updates(1))[0]["message"], {"text": "before the position"})
    await asyncio.sleep(3)
    world.say(b, a, "with a position")
    has((await me.updates(1))[0]["message"], {"text": "with a position"})
    world.refuse["updates.getDifference"] = [400, "PERSISTENT_TIMESTAMP_INVALID", 1]
    world.push(a, {"_": "updatesTooLong"})
    world.push(a, world.wrap(a, [{"_": "updateChannelTooLong", "channel_id": 501, "pts": room.pts}]))
    world.post(room, b, "position lost")
    has((await me.updates(1))[0]["message"], {"text": "position lost"})
    await asyncio.sleep(1)
    world.say(b, a, "found again")
    world.post(other, b, "a new chat")
    same({u["message"]["text"] for u in await me.updates(2)}, {"found again", "a new chat"})
    await program.stop()
    await program.start()
    world.say(b, a, "after a restart")
    has((await me.updates(1))[0]["message"], {"text": "after a restart"})
    return world, program


class Terminal:
    def __init__(self, *command, folder, **more):
        self.ours, theirs = os.openpty()
        os.set_blocking(self.ours, False)
        self.shown = ""
        self.process = subprocess.Popen([os.path.join(HERE, "userbot_api"), *command], cwd=folder, stdin=theirs, stdout=theirs, stderr=theirs, env={**os.environ, "TRUST_KEY": telegram.TRUST, **more}, start_new_session=True)
        os.close(theirs)

    async def until(self, text):
        for _ in range(500):
            try:
                self.shown += os.read(self.ours, 10000).decode().replace("\r\n", "\n")
            except OSError:
                pass
            if text in self.shown:
                before, self.shown = self.shown.split(text, 1)
                return before
            await asyncio.sleep(0.02)
        raise Wrong(f"the terminal does not show {text!r}, only {self.shown!r}")

    async def answer(self, question, text):
        shown = await self.until(question)
        os.write(self.ours, text.encode() + b"\n")
        return shown

    async def end(self):
        await asyncio.to_thread(self.process.wait, 8)
        os.close(self.ours)
        return self.process.returncode


async def one_call(folder, *command, given=None, account=None, **more):
    what = ["call", "home", *(["--account", str(account)] if account else []), *command]
    process = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), *what, cwd=folder, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE, env={**os.environ, "TRUST_KEY": telegram.TRUST, **more})
    out, problem = await asyncio.wait_for(process.communicate(given and given.encode()), 20)
    return process.returncode, json.loads(out) if out else None, problem.decode().strip()


@test
async def terminal():
    a, bot = anna(password="päss 1 ", dc=4), Person(7001, name="Robot", username="robot_bot", token="7001:AAbbccddeeffgghhiijjkkllmmnnooppqqr")
    world, program = await world_and_program("terminal", a, bot)
    await program.stop()
    folder = program.folder
    os.remove(folder + "/.env")
    login = Terminal("login", "home", folder=folder)
    await login.answer("API_ID: ", "12345")
    await login.answer("API_HASH: ", "0123456789abcdef" * 2)
    await login.answer("the token of a bot: ", "123")
    assert "the phone number is wrong" in await login.answer("the token of a bot: ", "+1 555 000 1001")
    await login.answer("sent another way): ", "99999")
    assert "the code is wrong." in await login.answer("(sent by app, empty to have it sent another way): ", "")
    await login.answer("(sent by sms, empty to have it sent another way): ", "54321")
    await login.answer("Password: ", "wrong")
    shown = await login.answer("Password: ", "päss 1 ")
    assert "the password is wrong." in shown and "wrong.\n" not in shown.replace("the password is wrong.\n", ""), shown
    assert "päss" not in await login.until("Logged in: Anna (1001).\n")
    same(await login.end(), 0)
    same(os.stat(folder + "/home/.env").st_mode & 0o777, 0o600)
    call = lambda *command, **more: one_call(folder, *command, **more)
    done, me, problem = await call("getMe")
    has(me, {"id": 1001, "first_name": "Anna"}, problem)
    done, sent, _ = await call("sendMessage", "chat_id=me", "text=<b>a = b</b> 5", "parse_mode=HTML")
    has(sent, {"text": "a = b 5", "entities": [{"type": "bold", "offset": 0, "length": 5}]})
    has((await call("sendMessage", '{"chat_id": "me", "text": "an object", "disable_notification": true}'))[1], {"text": "an object"})
    has((await call("sendMessage", "-", given='{"chat_id": "me",\n "text": "two\\nlines"}'))[1], {"text": "two\nlines"})
    with open(folder + "/a list.txt", "w") as file:
        file.write("one, two")
    has((await call("sendDocument", "chat_id=me", "document=file:a list.txt"))[1], {"document": {"file_name": "a list.txt", "file_size": 8}})
    has((await call("raw/users.getUsers", 'id=["me"]'))[1][0], {"_": "user", "id": 1001})
    same(await call("sendMessage", "chat_id=me"), (1, None, "Bad Request: message text is empty"))
    same(await call("sendMessage", "me"), (1, None, "me is not a parameter. Write name=value."))
    same(await call("sendMessage", "{"), (1, None, "The parameters must be a JSON object."))
    login = Terminal("login", "home", folder=folder)
    await login.answer("the token of a bot: ", "7001:wrong_wrong_wrong_wrong_wrong_wrong")
    shown = await login.answer("the token of a bot: ", bot.token)
    assert "token" in shown, shown
    await login.until("Logged in: Robot (7001).\n")
    same(await login.end(), 0)
    same((await call("getMe"))[2], "Bad Request: account not specified; several are logged in.")
    has((await call("getMe", account=7001))[1], {"id": 7001, "is_bot": True})
    shared = subprocess.Popen([os.path.join(HERE, "userbot_api"), "share", "home"], cwd=folder, env={**os.environ, "TRUST_KEY": telegram.TRUST})
    try:
        for _ in range(200):
            if os.path.exists(folder + "/home/engine.sock"):
                break
            await asyncio.sleep(0.02)
        has((await call("getMe", account=1001))[1], {"id": 1001}, "through the shared program")
        has((await call("sendDocument", "chat_id=me", "document=file:a list.txt", account=1001))[1], {"document": {"file_name": "a list.txt"}})
        login = Terminal("login", "home", folder=folder)
        await login.answer("the token of a bot: ", bot.token)
        await login.until("Logged in: Robot (7001).\n")
        same(await login.end(), 0)
    finally:
        shared.terminate()
        same(await asyncio.to_thread(shared.wait, 8), 0)
    login = Terminal("login", "home", folder=folder)
    await login.until("the token of a bot: ")
    os.killpg(login.process.pid, signal.SIGINT)
    same(await login.end(), 0)
    done = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), "login", stderr=asyncio.subprocess.PIPE)
    assert b"userbot_api pipe" in (await done.communicate())[1] and done.returncode == 2
    program.process = None
    return world, program


EXAMPLES = os.environ.get("EXAMPLES", os.path.join(HERE, "../../../examples"))
PYTHON = os.environ.get("EXAMPLES_PYTHON", sys.executable)
LANGUAGES = {
    "Python": (PYTHON, "python/bot.py"),
    "JavaScript": ("node", "javascript/bot.mjs"),
    "PHP": ("php", "php/bot.php"),
    "Ruby": ("ruby", "ruby/bot.rb"),
    "Go": ("go", "run", "go/bot.go"),
    "Java": ("java", "-cp", "java/gson.jar", "java/Bot.java"),
    "C#": ("dotnet", "run", "csharp/bot.cs"),
    "Rust": ("cargo", "run", "-q", "--offline", "--manifest-path", "rust/Cargo.toml"),
    "Bash": ("bash", "bash/bot.sh"),
    "aiogram": (PYTHON, "python/aiogram_bot.py"),
    "grammY": ("node", "javascript/grammy_bot.mjs"),
    "webhook in Python": (PYTHON, "python/webhook.py"),
    "webhook in JavaScript": ("node", "javascript/webhook.mjs"),
}
NEEDS = {"Java": "java/gson.jar", "grammY": "javascript/node_modules/grammy", "Rust": "rust/target"}


def runs_here(name, command):
    if not shutil.which(command[0]) or name in NEEDS and not os.path.exists(os.path.join(EXAMPLES, NEEDS[name])):
        return False
    module = "aiogram" if name == "aiogram" else "requests"
    return command[0] != PYTHON or subprocess.run([command[0], "-c", f"import {module}"], stderr=subprocess.DEVNULL).returncode == 0


async def example(world, me, a, b, name, command):
    saved = lambda: [u["message"] for u in a.log if u.get("message", {}).get("peer_id", {}).get("user_id") == a.id]
    pongs = lambda: [(to, q) for to, q in world.sent if q.get("message") == "pong"]
    hellos, answers = len(saved()), len(pongs())
    out = open(os.path.join(RUNS, "example.log"), "w+")
    process = subprocess.Popen(command, cwd=EXAMPLES, stdout=out, stderr=out, env={**os.environ, "TOKEN": me.token, "PYTHONUNBUFFERED": "1", "CARGO_HOME": os.environ.get("EXAMPLES_CARGO_HOME", "")}, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
    said = lambda: open(out.name).read()

    async def until(true, what):
        end = time.time() + 40
        while not true():
            if time.time() > end or process.poll() is not None:
                raise Wrong(f"{name}: {what}: {said()[-1500:]}")
            await asyncio.sleep(0.02)

    try:
        began = time.time()
        await until(lambda: "Write .ping" in said(), "does not start")
        if "webhook" not in name:
            assert "Logged in as Anna" in said(), said()
            text, file = saved()[hellos:]
            same((text["message"], text["entities"]), (f"Hello from {name}", [{"_": "messageEntityBold", "offset": 11, "length": len(name)}]), name)
            same((file["message"], file["media"].file.data), (f"A file from {name}", f"Hello from {name}\n".encode()), name)
            same([x["file_name"] for x in file["media"].file.attributes if "file_name" in x], ["hello.txt"], name)
        world.say(b, a, ".ping")
        world.say(a, b, "no ping")
        world.say(a, b, ".ping")
        asked = a.next_id - 1
        await until(lambda: len(pongs()) > answers, "does not answer")
        world.say(a, a, ".ping")
        await until(lambda: len(pongs()) > answers + 1, "does not answer in Saved Messages")
        await asyncio.sleep(0.3)
        found = pongs()[answers:]
        same([to.id for to, _ in found], [b.id, a.id], name)
        same(found[0][1]["reply_to"]["reply_to_msg_id"], asked, name)
        if "webhook" not in name and name not in ("aiogram", "grammY"):
            world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_1", 1]
            world.say(a, b, ".ping")
            await until(lambda: len(pongs()) > answers + 2, "does not repeat after a flood wait")
        assert me.token not in said(), f"{name} prints the token"
        assert "Problem" not in said() and "rror" not in said(), said()
        await asyncio.sleep(0.3)
        os.killpg(process.pid, signal.SIGINT)
        end = time.time() + 8
        while process.poll() is None and time.time() < end:
            await asyncio.sleep(0.02)
        assert process.poll() is not None, f"{name} does not end: {said()[-1500:]}"
        same((await me("getWebhookInfo"))["url"], "", name)
        if rest := await me("getUpdates", timeout=0):
            await me("getUpdates", offset=rest[-1]["update_id"] + 1, timeout=0)
        print(f"      {name}: good ({time.time() - began:.1f}s)")
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        out.close()


@test
async def examples():
    a, b = anna(), ben()
    world, program = await world_and_program("examples", a, b)
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="to ben")
    left = []
    for name, command in LANGUAGES.items():
        if runs_here(name, command):
            await example(world, me, a, b, name, command)
        else:
            left.append(name)
    if left:
        print("      not installed here:", ", ".join(left))
    return world, program


def too_many(answer, most):
    has(answer, {"ok": False, "error_code": 429})
    wait = answer["parameters"]["retry_after"]
    same(answer["description"].endswith(f"retry after {wait}"), True, answer["description"])
    assert 1 <= wait <= most, answer


@test
async def limits():
    a, b = anna(), ben()
    world, program = await world_and_program("limits", a, b)
    room = world.add(Room(501, "Team", username="team_room"))
    a.rooms.add(501)
    me = await program.login(a)
    m = await me("sendMessage", chat_id="@ben_b", text="start")
    usual = (await me("getLimits"))["limits"]
    has(usual, {"max_updates": 100000, "max_updates_mb": 128, "requests_per_second": 0, "messages_per_minute": 0, "max_upload_mb": 4000})
    same([a["ok"] for a in await asyncio.gather(*[me("getMe", False) for _ in range(200)])], [True] * 200, "no limits at first")

    await program.change(REQUESTS_PER_SECOND=10)
    answers = await asyncio.gather(*[me("getMe", False) for _ in range(50)])
    good = sum(a["ok"] for a in answers)
    assert 10 <= good <= 14, f"{good} of 50 requests"
    [too_many(a, 1) for a in answers if not a["ok"]]
    await asyncio.sleep(1)
    has(await me("getMe"), {"id": 1001})

    await program.change(MESSAGES_PER_MINUTE=6)
    world.calls.clear()
    await me("sendMessage", chat_id=1002, text="1")
    await me("raw/messages.sendMessage", peer="@ben_b", message="2")
    await me("copyMessages", chat_id=1002, from_chat_id=1002, message_ids=[m["message_id"]])
    await me("sendMediaGroup", chat_id=1002, media=[{"type": "document", "media": (await upload(me, "sendDocument", {"document": ("a.txt", b"4")}, chat_id="1002"))["document"]["file_id"]}] * 2)
    for method, about in [("sendMessage", dict(chat_id=1002, text="7")), ("raw/messages.sendMessage", dict(peer="@ben_b", message="7")), ("forwardMessage", dict(chat_id=1002, from_chat_id=1002, message_id=m["message_id"]))]:
        too_many(await me(method, False, **about), 15)
    has(await me("getMe"), {"id": 1001})
    same(world.calls["messages.sendMessage"], 2, "messages that reached Telegram")

    await program.change(REQUESTS_AT_ONCE=2)
    lines = []
    for _ in range(2):
        reader, writer = await asyncio.open_connection("127.0.0.1", 8090)
        writer.write(f"POST /user{me.token}/sendMessage HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 100\r\n\r\n{{".encode())
        lines.append(writer)
    await asyncio.sleep(0.2)
    too_many(await me("getMe", False), 1)
    [w.close() for w in lines]
    await asyncio.sleep(0.2)
    same((await me("getLimits"))["used"]["requests_at_once"], 1, "requests that run")

    await program.change(MAX_UPLOAD_MB=1, MAX_DOWNLOAD_MB=1)
    big, small, folder = os.urandom((1 << 20) + 1), os.urandom(1 << 20), program.folder

    async def pages(path, headers, body):
        return 200, {"Content-Type": "application/pdf"}, big if path == "/big" else small
    site = await Site(pages, 8081).start()
    open(folder + "/../limits_big", "wb").write(big)
    has(await upload(me, "sendDocument", {"document": ("a.bin", big)}, False, chat_id="1002"), {"error_code": 413, "description": "Request Entity Too Large: file is too big"})
    has(await me("sendDocument", False, chat_id=1002, document="http://127.0.0.1:8081/big"), {"error_code": 413})
    has(await me("sendDocument", False, chat_id=1002, document=f"file://{RUNS}/limits_big"), {"error_code": 413})
    m = await upload(me, "sendDocument", {"document": ("a.bin", small)}, chat_id="1002")
    same(await whole(me, m["document"]["file_id"]), small)
    has(await me("sendDocument", chat_id=1002, document="http://127.0.0.1:8081/small"), {"document": {"file_size": 1 << 20}})
    await site.stop()
    os.remove(folder + "/../limits_big")
    world.say(b, a, "big", media=telegram.Shown(world.keep("document", big, 2, "", [])))
    got = (await me.updates(1))[-1]["message"]["document"]["file_id"]
    has(await me("getFile", False, file_id=got), {"error_code": 400, "description": "Bad Request: file is too big"})
    answer = await program.http.get(f"{API}/file/user{me.token}/documents/{got}.bin")
    has(answer.json(), {"error_code": 400, "description": "Bad Request: file is too big"})
    await program.change(MAX_UPLOAD_MB=1)
    same(await whole(me, got), big)

    parts = [("document", ("a.bin", b"x"))] + [(f"f{n}", ("b.bin", b"x")) for n in range(200)]
    has(await upload(me, "sendDocument", parts, False, chat_id="1002"), {"error_code": 413})

    await program.change(MAX_UPDATES=5)
    await me("getUpdates", offset=me.offset)
    for n in range(20):
        world.say(b, a, str(n))
    await asyncio.sleep(0.5)
    same([u["message"]["text"] for u in await me("getUpdates")], [str(n) for n in range(5)])
    same((await me("getLimits"))["used"]["updates"], 5)

    for wrong, why in [("MAX_UPDATES=0", "MAX_UPDATES must be a number from 1 to"), ("MAX_UPDATE=5", "unknown setting MAX_UPDATE"), ("LOG_LEVEL=loud", "LOG_LEVEL must be"), ("PUBLIC=maybe", "PUBLIC must be yes or no"), ("LISTEN=0.0.0.0", "needs PUBLIC=yes"), ("ADMIN_KEY=short", "at least 20")]:
        await program.change(wrong)
        assert why in program.log(), f"{wrong}: {why!r} is not in the log"
        same((await me("getLimits"))["limits"]["max_updates"], 5, "the old settings stay")
    program.write("PORT=8091")
    await asyncio.sleep(2.5)
    assert "PORT only change after a restart" in program.log()
    has((await me("getLimits"))["limits"], usual)
    return world, program


@test
async def every_setting():
    def filled(text):
        text = text.replace("API_ID=\n", "API_ID=12345\n").replace("API_HASH=\n", "API_HASH=" + "0123456789abcdef" * 2 + "\n")
        return text
    world = World()
    world.add(anna()), world.add(ben())
    await world.start()
    text = subprocess.run([os.path.join(HERE, "userbot_api"), "settings"], capture_output=True, text=True, check=True).stdout
    same(open(HERE + "/env.example").read(), text, ".env.example")
    text = filled(text)
    names = [l[1:].split("=")[0] for l in text.splitlines() if l.startswith("#") and l[1:2].isupper() and "=" in l.split(" ")[0]]
    assert len(names) > 25, names
    seen = []
    for number, wanted in enumerate((text, "\n".join(l[1:] if l[1:].split("=")[0] in names else l for l in text.splitlines()))):
        program = Program(f"every_setting", world)
        open(program.folder + "/.env", "w").write(wanted)
        await program.start(TEST_CACHE="usual")
        me = await program.login(world.people[1001])
        seen.append((await me("getLimits"))["limits"])
        if not number:
            await program.stop()
    same(seen[0], seen[1], "the values in the template are the usual ones")
    return world, program


async def by_hand(folder, **more):
    work = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out, _ = await asyncio.wait_for(work.communicate(), 10)
    return work.returncode, out.decode()


@test
async def public_mode():
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    world = World()
    [world.add(p) for p in (a, b, c)]
    await world.start()
    far = await asyncio.create_subprocess_exec("unshare", "-n", sys.executable, os.path.join(HERE, "outside.py"), stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    async def outside(command=None):
        if command:
            far.stdin.write((command + "\n").encode())
        return json.loads(await asyncio.wait_for(far.stdout.readline(), 20))
    same(await outside(), "ready")
    inside = ["nsenter", "-t", str(far.pid), "-n"]
    for command in ("ip link add far0 type veth peer name far1", f"ip link set far1 netns {far.pid}", "ip addr add 93.184.1.1/24 dev far0", "ip link set far0 up"):
        subprocess.run(command.split(), check=True)
    for command in ("ip link set lo up", "ip addr add 93.184.1.2/24 dev far1", "ip link set far1 up"):
        subprocess.run([*inside, *command.split()], check=True)
    program = Program("public_mode", world, LISTEN="0.0.0.0")
    code, out = await by_hand(program.folder)
    same((code, "needs PUBLIC=yes" in out), (2, True), out)
    settings = dict(PUBLIC="yes", LISTEN="0.0.0.0", LOGIN_KEY="open-sesame", ADDRESS_CONNECTIONS=20, MIN_FREE_DISK_MB=1)
    program.write(**settings)
    await program.start()
    about = {"phone_number": "+" + a.phone}
    for key in ({}, {"key": "wrong"}, {"key": ""}):
        has(await program.ask("/login", False, data={**about, **key}), {"error_code": 403, "description": "Forbidden: logins on this server need the right key."})
    same(world.calls["auth.sendCode"], 0, "codes sent")

    async def enter(person, good=True):
        state = await program.ask("/login", data={"phone_number": "+" + person.phone, "key": "open-sesame"})
        state = await program.ask("/login", good, data={"login": state["login"], "code": world.codes[person.phone][0]})
        return User(program, state["token"], person) if good else state
    me = await enter(a)
    has((await me("getLimits"))["limits"], {"max_updates": 10000, "messages_per_minute": 60, "max_upload_mb": 50, "requests_per_second": 30})
    await me("sendMessage", chat_id="@ben_b", text="start")

    has(await me("sendDocument", False, chat_id=1002, document="file:///etc/hostname"), {"error_code": 400, "description": "Bad Request: files of this server cannot be used; upload the file instead."})
    has(await me("sendMediaGroup", False, chat_id=1002, media=[{"type": "document", "media": "FILE:///etc/hostname"}] * 2), {"error_code": 400})
    reached = []

    async def pages(path, headers, body):
        reached.append(path)
        return 200, {}, b"secret"
    site = await Site(pages, 8082).start()
    has((await me("sendDocument", chat_id=1002, document="http://93.184.1.2/doc/5000"))["document"], {"file_size": 5000})
    own = telegram.HOMES[2]
    for url in ("http://127.0.0.1:8082/doc", "http://localhost:8082/doc", "http://[::1]:8082/doc", "http://[::ffff:127.0.0.1]:8082/doc", "http://2130706433:8082/doc", "http://0.0.0.0:8082/doc", "http://10.1.2.3/doc", "http://169.254.169.254/latest", "http://[fd00::1]/x",
                "http://93.184.1.1:8090/", f"http://{own}/", "http://93.184.1.2/inside", "http://93.184.1.2/own", "http://93.184.1.2/mapped"):
        answer = await me("sendDocument", False, chat_id=1002, document=url)
        has(answer, {"error_code": 400})
        assert "addresses inside this server or its network are not allowed" in answer["description"], (url, answer)
    for about in ({"url": "http://127.0.0.1:8082/hook"}, {"url": "http://localhost:8082/hook"}, {"url": "http://93.184.1.2/hook", "ip_address": "127.0.0.1"}):
        answer = await me("setWebhook", False, **about)
        assert "not allowed" in answer.get("description", ""), (about, answer)
    same(reached, [], "requests to addresses inside")
    await site.stop()
    await me("setWebhook", url="http://93.184.1.2/hook")
    world.say(b, a, "over the net")
    for _ in range(50):
        if hooks := await outside("hooks"):
            break
        await asyncio.sleep(0.1)
    same(hooks[0]["message"]["text"], "over the net")

    same(await outside("connect 30"), {"404": 20, "503": 10}, "connections from one address")
    same((await program.http.get(API + "/")).status_code, 404, "this server is not counted")
    await program.change(**settings, HTTP_CONNECTIONS=5)
    found = collections.Counter(await outside("connect 10"))
    assert found["503"] >= 5 and found["404"] >= 1, found
    await program.change(**settings)

    long = await program.http.post(API + "/login", data={"phone_number": "1" * 70000})
    same(long.status_code, 413, "a big body without a login")
    await program.change(**settings, MAX_ACCOUNTS=1)
    has(await enter(b, False), {"error_code": 403, "description": "Forbidden: this server is full."})
    same((world.calls["auth.logOut"], sorted(n for n in os.listdir(program.folder + "/accounts") if n.endswith(".db"))), (1, ["1001.db"]), "a refused login leaves nothing")
    same((await enter(a)).token, me.token, "known accounts may log in again")
    await program.change(**settings, NEW_ACCOUNTS="no")
    has(await enter(b, False), {"error_code": 403, "description": "Forbidden: this server takes no new accounts."})
    await program.change(**settings, LOGINS_PER_HOUR=2)
    answers = [await program.ask("/login", False, data={"phone_number": "+" + c.phone, "key": "open-sesame"}) for _ in range(3)]
    same([a["ok"] for a in answers], [True, True, False])
    too_many(answers[2], 1800)
    await program.change(**settings, LOGINS_AT_ONCE=2)
    has(await program.ask("/login", False, data={"phone_number": "+" + c.phone, "key": "open-sesame"}), {"error_code": 429})

    await me("deleteWebhook")
    await program.change(**{**settings, "MIN_FREE_DISK_MB": 900_000_000})
    world.say(b, a, "no room")
    await asyncio.sleep(0.5)
    same(await me("getUpdates"), [], "nothing is stored while the disk is full")
    has(await upload(me, "sendDocument", {"document": ("a.bin", bytes(3 << 20))}, False, chat_id="1002"), {"error_code": 507})
    await upload(me, "sendDocument", {"document": ("a.bin", bytes(1000))}, chat_id="1002")
    await program.change(**settings)
    world.say(b, a, "room again")
    same([u["message"]["text"] for u in await me.updates(1)], ["room again"])
    far.kill()
    return world, program


@test
async def admin():
    a, b = anna(), ben()
    world, program = await world_and_program("admin", a, b)
    me, him = await program.login(a), await program.login(b)
    await me("sendMessage", chat_id="@ben_b", text="start")
    key = "k" * 24
    boss = lambda method, good=True, key=key, **params: program.ask(f"/admin{key}/{method}", good, json=params)
    for wrong in ("", key):
        has(await boss("getStats", False, wrong), {"error_code": 401})
    await program.change(ADMIN_KEY=key)
    for wrong in ("", "x", key + "k", key[1:]):
        has(await boss("getStats", False, wrong), {"error_code": 401})
    stats = await boss("getStats")
    has(stats, {"accounts": 2, "blocked": 0, "refused": 0})
    assert stats["memory_bytes"] > 1 << 20 and stats["disk_bytes"] > 1000 and stats["free_disk_bytes"] > 1000 and stats["http_connections"] >= 1, stats
    got = await boss("getAccounts", offset=1, limit=5)
    same((got["total_count"], [a["id"] for a in got["accounts"]]), (2, [1002]))
    assert me.token not in json.dumps(await boss("getAccounts")), "tokens are not shown"
    has(await boss("nothing", False), {"error_code": 404})
    has(await boss("setLimits", False, user_id=5, max_updates=3), {"error_code": 400})
    has(await boss("setLimits", False, user_id=1001, speed=3), {"error_code": 400})
    has(await boss("setLimits", False, user_id=1001, max_updates=0), {"error_code": 400})
    has((await boss("setLimits", user_id=1001, max_updates="3", max_download_mb=7))["limits"], {"max_updates": 3, "max_download_mb": 7})
    await program.stop()
    await program.start()
    await program.change(ADMIN_KEY=key, MAX_DOWNLOAD_MB=9)
    has((await me("getLimits"))["limits"], {"max_updates": 3, "max_download_mb": 7}, "own limits stay after a restart")
    has((await him("getLimits"))["limits"], {"max_updates": 100000, "max_download_mb": 9})
    for n in range(5):
        world.say(b, a, str(n))
    await asyncio.sleep(0.5)
    same([u["message"]["text"] for u in await me.updates(3)], ["0", "1", "2"])
    has((await boss("setLimits", user_id=1001, max_updates="default", max_download_mb=None))["limits"], {"max_updates": 100000, "max_download_mb": 9})

    waiting = asyncio.create_task(me("getUpdates", False, offset=me.offset, timeout=20))
    await asyncio.sleep(0.3)
    await boss("blockAccount", user_id=1001)
    refusal = {"error_code": 403, "description": "Forbidden: this account was blocked by the administrator of this server."}
    has(await asyncio.wait_for(waiting, 2), refusal)
    has(await me("sendMessage", False, chat_id=1002, text="x"), refusal)
    has(await him("getMe"), {"id": 1002})
    await program.stop()
    await program.start()
    has(await me("getMe", False), refusal, "still blocked after a restart")
    world.say(b, a, "while blocked")
    await asyncio.sleep(0.3)
    same([a["state"] for a in (await boss("getAccounts"))["accounts"]], ["blocked", "ready"])
    await boss("unblockAccount", user_id=1001)
    world.say(b, a, "after")
    same([u["message"]["text"] for u in await me.updates(1)], ["after"])
    calls = world.calls["auth.logOut"]
    await boss("removeAccount", user_id=1001)
    same((world.calls["auth.logOut"] - calls, os.listdir(program.folder + "/accounts").count("1001.db")), (1, 0))
    has(await me("getMe", False), {"error_code": 401})
    next(k for k in world.keys.values() if k.person is b).person = None
    world.refuse["updates.getState"] = [401, "AUTH_KEY_UNREGISTERED", 9]
    world.drop_all()
    await asyncio.sleep(1)
    same([a["state"] for a in (await boss("getAccounts"))["accounts"]], ["refused"])
    await boss("removeAccount", user_id=1002)
    has(await boss("getStats"), {"accounts": 0})
    return world, program


@test
async def log_files():
    a, b = anna(), ben()
    world, program = await world_and_program("log_files", a, b, LOG_MAX_MB=1, LOG_BACKUPS=3)
    me = await program.login(a)
    folder = program.folder + "/many"
    size = lambda: {n: os.path.getsize(f"{folder}/{n}") for n in os.listdir(folder)}
    for kept, lines, wanted in ((3, 60000, 4), (3, 60000, 4), (1, 100, 2), (0, 30000, 1), (5, 25000, 4)):
        os.makedirs(folder, exist_ok=True)
        subprocess.run([os.path.join(HERE, "userbot_api"), "log", "1", str(kept), str(lines)], cwd=folder, check=True, capture_output=True)
        found = size()
        same(len(found), wanted, f"logs with LOG_BACKUPS={kept}: {found}")
        assert max(found.values()) <= 1 << 20, found
    numbers = [int(l.split("line ")[1].rstrip(".\n")) for n in ("userbot_api.log.2", "userbot_api.log.1", "userbot_api.log") for l in open(f"{folder}/{n}") if "line " in l]
    same(numbers, list(range(numbers[0], 25000)), "no line is lost")
    screen = lambda: open(program.folder + "/console.txt").read()
    await program.change(LOG_SCREEN="no")
    program.write(LOG_SCREEN="no", LOG_LEVEL="error")
    await asyncio.sleep(2.5)
    await me("setWebhook", url="http://127.0.0.1:1/x")
    await asyncio.sleep(0.3)
    same(("The updates now go to a webhook" in program.log(), screen().count("changed settings are")), (False, 0), "only errors, not on the screen")
    program.write(LOG_LEVEL="notice")
    await asyncio.sleep(2.5)
    await me("deleteWebhook")
    await asyncio.sleep(0.3)
    assert "The webhook was removed" in program.log() and "The webhook was removed" in screen()
    return world, program


@test
async def whole_log():
    a, b = anna(), ben()
    world, program = await world_and_program("whole_log", a, b, ADMIN_KEY="k" * 20)
    me = await program.login(a)
    said = ["purple elephant", "yellow submarine"]
    await me("sendMessage", chat_id="@ben_b", text=said[0])
    await me("sendMessage", chat_id=1002, text=said[0], parse_mode="HTML")
    world.say(b, a, said[1])
    has((await me.updates())[0], {"message": {"text": said[1]}})
    await me("sendMessage", False, chat_id="@nobody_here", text=said[0])
    await me("sendMessage", False, chat_id=1002)
    world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_7", 1]
    has(await me("sendMessage", False, chat_id=1002, text=said[0]), {"error_code": 429})
    await program.ask("/user1:" + "x" * 35 + "/getMe", False)
    await program.ask("/admin" + "z" * 20 + "/getStats", False)
    await program.ask(f"/user{me.token}/getMe", False, content=b"{", headers={"Content-Type": "application/json"})
    data = os.urandom(3 << 20)
    sent = await upload(me, "sendDocument", {"document": ("secret plan.bin", data)}, chat_id=1002)
    same((await download(me, sent["document"]["file_id"]))[1].content == data, True)
    await me("setWebhook", url="http://127.0.0.1:8081/hidden-path")
    world.say(b, a, said[1])
    await asyncio.sleep(0.5)
    async def hook(path, headers, body):
        return 200, {}, b""
    site = await Site(hook, 8081).start()
    await asyncio.sleep(1)
    await me("deleteWebhook")
    await world.stop()
    world.drop_all()
    await asyncio.sleep(3.5)
    await world.start()
    for _ in range(200):
        if "Connected to Telegram again after" in program.log():
            break
        await asyncio.sleep(0.05)
    await me("sendMessage", chat_id=1002, text=said[0])
    await asyncio.sleep(1.5)
    missing, log, near = [], program.log(), r"127\.0\.0\.1"
    for wanted in (
        r"INFO : Userbot API \S+ starts on linux with process id \d+\. Settings: ADMIN_KEY, API_HASH, API_ID=12345, CONNECTIONS=2, LOG_LEVEL=debug, PORT=8090\.\n",
        r"INFO : \[Login [\w-]{4}\] Begins with a phone number, api_id 12345\. Way to Telegram: direct\.\n",
        r"INFO : \[Login [\w-]{4}\] A new login key was made with data center 2 over IPv4 in \d+ ms\.\n",
        r"INFO : \[Login [\w-]{4}\] Connection 1 to \S+ \(data center 2\) over IPv4 is up after \d+ ms; answers take \d+ ms\.\n",
        r'INFO : \[Login [\w-]{4}\] Waits for the code, sent by "app"\.\n',
        r"DEBUG : \[Login [\w-]{4}\] Telegram answered auth.signIn in \d+ ms\.\n",
        r"NOTICE : \[1001\] Logged in as a user account in data center 2\.\n",
        r"INFO : \[1001\] Connection 2 to \S+ \(data center 2\) over IPv4 is up after \d+ ms; answers take \d+ ms\.\n",
        r"INFO : \[1001\] Connected to Telegram after \d+\.\d s\.\n",
        r"DEBUG : \[1001\] Telegram answered messages.sendMessage in \d+ ms\.\n",
        r"DEBUG : \[1001\] sendMessage\(chat_id=1002, text, parse_mode\) took \d+ ms and gave \d+ bytes\.\n",
        rf"DEBUG : \[HTTP\] {near} POST 1001/sendMessage: 200 in \d+ ms\.\n",
        r"INFO : \[1001\] sendMessage\(chat_id=@nobody_here, text\) failed after \d+ ms: 400 Bad Request: chat not found \(Telegram said 400 \w+\)\.\n",
        r"INFO : \[1001\] sendMessage\(chat_id=1002\) failed after \d+ ms: 400 Bad Request: ",
        r"INFO : \[1001\] Telegram wants a pause of 7 s after messages.sendMessage \(420 FLOOD_WAIT_7\)\.\n",
        rf"INFO : \[HTTP\] {near} POST 1/getMe: 401 Unauthorized in \d+ ms\.\n",
        rf"INFO : \[HTTP\] {near} POST admin/getStats: 401 Unauthorized in \d+ ms\.\n",
        rf"INFO : \[HTTP\] {near} POST 1001/getMe: 400 Bad Request: can't parse the JSON body",
        r"DEBUG : \[1001\] Telegram sent updateNewMessage \d+ of all chats\.\n",
        r"DEBUG : \[1001\] message is update \d+ with \d+ bytes; 1 are waiting\.\n",
        r"DEBUG : \[1001\] Uploaded 3145728 bytes in \d+\.\d+ s \(\d+\.\d MB/s\)\.\n",
        r"DEBUG : \[1001\] Downloaded file \d+: 3145728 bytes in \d+\.\d+ s \(\d+\.\d MB/s\)\.\n",
        r"INFO : \[1001\] The webhook on 127.0.0.1:8081 gets the updates; \d+ are waiting\.\n",
        r"INFO : \[1001\] The webhook did not take an update \(try 1\): ",
        r"DEBUG : \[1001\] The webhook took update \d+ in \d+ ms\.\n",
        r"INFO : \[1001\] Connection 1 to \S+ \(data center 2\) over IPv4 ended after .+: .+\. \d+ requests are waiting\.\n",
        r"INFO : \[1001\] Connection 1 to data center 2 over IPv4 failed after ",
        r"INFO : \[1001\] There is no connection to Telegram at the moment\.\n",
        r"WARNING : \[1001\] There has been no connection to Telegram for \d+ s\. It is tried until it works\.\n",
        r"NOTICE : \[1001\] Connected to Telegram again after \d+ s\.\n",
        r"INFO : \[1001\] \d+ missed updates of all chats came in \d+ ms\.\n|DEBUG : \[1001\] 0 missed updates of all chats came in \d+ ms\.\n",
        r"INFO : \[Program\] Running for \d+ s: 1 accounts \(0 refused, 0 blocked\), \d+ requests, 0 waiting updates, \d+ MB of memory",
    ):
        if not re.search(wanted, log):
            missing.append(wanted)
    same(missing, [], "not in the log")
    same([word for word in (*said, "hidden-path", "secret plan", "k" * 20, "z" * 20) if word in log], [], "words that do not belong into the log")
    await program.change(LOG_LEVEL="info")
    before = len(program.log())
    await me("sendMessage", chat_id=1002, text=said[0])
    await me("sendMessage", False, chat_id=1002)
    await asyncio.sleep(0.2)
    new = program.log()[before:]
    same(("DEBUG" in new, "failed after" in new, "LOG_LEVEL=info" in program.log()), (False, True, True))
    await program.stop()
    assert re.search(r"INFO : \[Program\] Stopping because of the signal SIGTERM\. 0 requests are still running\.\n.*NOTICE : Userbot API stopped after \d+ s\.\n", program.log(), re.S), program.log()[-600:]
    text = subprocess.run([os.path.join(HERE, "userbot_api"), "panic"], cwd=program.folder, input=json.dumps("7001:" + "A" * 35), capture_output=True, text=True, check=True).stdout
    same([line.split(" : ")[1] for line in text.splitlines()][0], "one two 7001:... three.")
    assert re.search(r"ERROR : \[Program\] There was an error inside the program\. Please report it: .*something is broken\.\n", text), text
    same("too low" in text, False)
    await site.stop()
    return world, None


@test
async def many_people():
    a, b = anna(), ben()
    world, program = await world_and_program("many_people", a, b, KNOWN_PEOPLE=100)
    room = world.add(Room(501, "Team", username="team_room"))
    a.rooms.add(501)
    me = await program.login(a)
    people = [world.add(Person(2000 + n, str(n), name=f"P{n}")) for n in range(400)]
    got = []
    for n, person in enumerate(people):
        world.post(room, person, f"from {n}")
        if n % 40 == 39:
            got += await me.updates(40)
    same([(u["message"]["from"]["first_name"], u["message"]["text"]) for u in got], [(f"P{n}", f"from {n}") for n in range(400)])
    world.only_named = True
    await asyncio.sleep(1.5)
    for _ in range(2):
        has(await me("sendMessage", chat_id=2399, text="hi"), {"chat": {"first_name": "P399"}})
        has(await me("sendMessage", chat_id="@team_room", text="hi"), {"text": "hi"})
        has(await me("sendMessage", False, chat_id=2003, text="hi"), {"error_code": 400})
        await program.stop()
        rows = sqlite3.connect(program.folder + "/accounts/1001.db").execute("SELECT count(*) FROM facts").fetchone()[0]
        assert rows < 125, f"{rows} facts are kept"
        await program.start()
    return world, program


@test
async def known_days():
    a, b = anna(), ben()
    world, program = await world_and_program("known_days", a, b)
    room = world.add(Room(501, "Team", username="team_room"))
    a.rooms.add(501)
    me = await program.login(a)
    people = [world.add(Person(2000 + n, str(n), name=f"P{n}")) for n in range(300)]
    world.only_named = True
    for n, person in enumerate(people):
        world.post(room, person, f"from {n}")
    await me.updates(300)
    used = (await me("getLimits"))["used"]
    assert used["known_people"] >= 301 and used["known_chats"] == 1 and used["disk_bytes"] > 20_000, used
    writes = lambda: sqlite3.connect(program.folder + "/accounts/1001.db").execute("SELECT place, data FROM facts").fetchall()

    async def later(days):
        await program.stop()
        await program.start(DAYS_LATER=str(days))
        await asyncio.sleep(2.5)

    await later(0.5)
    before = dict(writes())
    for person in people:
        world.post(room, person, "again")
    await me.updates(300)
    await asyncio.sleep(3)
    changed = [p for p, data in writes() if before.get(p) != data]
    assert len(changed) < 10, f"{len(changed)} rows were written within one day"
    await later(1.5)
    before = dict(writes())
    for person in people[:100]:
        world.post(room, person, "a day later")
    await me.updates(100)
    await asyncio.sleep(3)
    changed = [p for p, data in writes() if before.get(p) != data]
    assert 100 <= len(changed) < 110, f"{len(changed)} rows were written for 100 people"
    before = dict(writes())
    for person in people[:100]:
        world.post(room, person, "and again")
    await me.updates(100)
    await asyncio.sleep(3)
    changed = [p for p, data in writes() if before.get(p) != data]
    assert len(changed) < 10, f"{len(changed)} rows were written a second time on the same day"
    await later(91)
    used = (await me("getLimits"))["used"]
    assert 100 <= used["known_people"] <= 102, used
    has(await me("sendMessage", chat_id=2005, text="still known"), {"chat": {"first_name": "P5"}})
    has(await me("sendMessage", False, chat_id=2205, text="forgotten"), {"error_code": 400, "description": "Bad Request: chat not found"})
    has(await me("sendMessage", chat_id="@ben_b", text="by name"), {"text": "by name"})
    await later(400)
    used = (await me("getLimits"))["used"]
    assert used["known_people"] <= 2, used
    has(await me("getMe"), {"id": 1001})
    has(await me("sendMessage", chat_id=TEAM, text="found in the chat list"), {"chat": {"title": "Team"}})
    await program.change(KNOWN_PEOPLE_DAYS=0)
    world.post(room, people[7], "hello")
    await me.updates(1)
    await later(3000)
    has(await me("sendMessage", chat_id=2007, text="never forgotten"), {"chat": {"first_name": "P7"}})
    await me("logOut")
    return world, program


@test
async def resolving():
    world, program, me, office = await club("resolving")
    world.rooms[501].username = "team_room"
    got = await me("resolvePeer", chat_id="@ben_b")
    has(got, {"chat": {"id": 1002, "first_name": "Ben"}, "access_hash": str(1002 * 7 + 1001), "input_peer": {"_": "inputPeerUser", "user_id": 1002, "access_hash": 1002 * 7 + 1001}})
    has(await me("resolvePeer", chat_id="https://t.me/team_room"), {"chat": {"id": TEAM}, "access_hash": str(501 * 3 + 1001), "input_peer": {"_": "inputPeerChannel", "channel_id": 501}})
    same(await me("resolvePeer", chat_id=TRIO), {"chat": {"id": TRIO, "title": "Trio", "type": "group"}, "input_peer": {"_": "inputPeerChat", "chat_id": 301}})
    has(await me("resolvePeer", chat_id="me"), {"chat": {"id": 1001}, "input_peer": {"_": "inputPeerSelf"}})
    has(await me("resolvePeer", phone_number="+1 (555) 000-1003"), {"chat": {"id": 1003, "first_name": "Cleo"}, "access_hash": str(1003 * 7 + 1001)})
    await me.refused("resolvePeer", 400, "Bad Request: this phone number has no Telegram account, or it cannot be found by number.", phone_number="+99")
    for unknown in (77777, -4242, -BASE - 4242):
        await me.refused("resolvePeer", 400, "Bad Request: chat not found", chat_id=unknown)
    await me.refused("resolvePeer", 400, "Bad Request: chat_id is empty")
    history = await me("raw/messages.getHistory", peer=got["input_peer"], limit=1)
    same(history["messages"][0]["message"], "to ben", "input_peer fits raw methods")
    world.people[1002].more.update(status={"_": "userStatusOnline", "expires": 77}, contact=True, verified=True)
    world.people[1003].more.update(status={"_": "userStatusLastWeek"}, deleted=True)
    all = await me("getUsers", user_ids=["@ben_b", 1003, "me", 55555, TEAM])
    same([u["id"] for u in all], [1002, 1003, 1001])
    has(all[0], {"first_name": "Ben", "status": "online", "next_offline_date": 77, "is_contact": True, "is_verified": True, "phone_number": "15550001002"})
    has(all[1], {"status": "last_week", "is_deleted": True, "first_name": "Deleted Account"})
    has(all[2], {"status": "long_ago"})
    same([u["id"] for u in await me("getUsers", user_id="@ben_b")], [1002])
    same(await me("getUsers", user_ids=[55555]), [])
    await me.refused("getUsers", 400, "Bad Request: 1 to 200 users are needed.", user_ids=list(range(1, 202)))
    room, news = world.rooms[501], world.rooms[502]
    m = await me("sendMessage", chat_id=TEAM, text="find me")
    same(await me("getMessageLink", chat_id=TEAM, message_id=m["message_id"]), f"https://t.me/team_room/{m['message_id']}")
    same(await me("getMessageLink", chat_id=NEWS, message_id=1, in_thread=True), "https://t.me/c/502/1?thread=1")
    await me.refused("getMessageLink", 400, "Bad Request: only messages in channels and supergroups have a link.", chat_id=1002, message_id=1)
    n = m["message_id"]
    for link in (f"https://t.me/team_room/{n}", f"t.me/c/501/{n}", f"http://telegram.me/team_room/7/{n}?single", f"tg://resolve?domain=team_room&post={n}", f"tg://privatepost?channel=501&post={n}&single", f"https://t.me/s/team_room/{n}"):
        has(await me("getMessageByLink", link=link), {"text": "find me", "message_id": n, "chat": {"id": TEAM}})
    await me.refused("getMessageByLink", 400, "Bad Request: message not found", link="https://t.me/team_room/999")
    for link in ("https://t.me/team_room", "https://example.com/team_room/1", "hello", "https://t.me/c/x/1", "https://t.me/team_room/-4", "tg://join?invite=1"):
        await me.refused("getMessageByLink", 400, "Bad Request: this is not a link to a message.", link=link)
    world.discussed = {502: (room, n)}
    has(await me("getDiscussionMessage", chat_id=NEWS, message_id=1), {"message_id": n, "chat": {"id": TEAM}})
    has(await me("getMessageByLink", link=f"https://t.me/c/502/1?comment={n}"), {"text": "find me", "chat": {"id": TEAM}})
    await me.refused("getDiscussionMessage", 400, "Bad Request: message not found", chat_id=TEAM, message_id=1)
    page = await me("getMessageReactions", chat_id=TEAM, message_id=n, limit=2)
    same((page["total_count"], len(page["reactions"])), (3, 2))
    has(page["reactions"][1], {"type": {"type": "emoji", "emoji": "🔥"}, "date": 6, "is_big": True, "user": {"id": 1002, "first_name": "Ben"}})
    last = await me("getMessageReactions", chat_id=TEAM, message_id=n, limit=2, offset=page["next_offset"])
    same((len(last["reactions"]), "next_offset" in last), (1, False))
    same([v["user"]["id"] for v in await me("getMessageViewers", chat_id=TEAM, message_id=n)], [1002, 1003])
    same(await me("translateText", text="<b>hi</b>", parse_mode="HTML", to_language_code="de"), {"text": "de: hi", "entities": [{"type": "bold", "offset": 0, "length": 2}]})
    same(await me("translateText", chat_id=TEAM, message_id=n, to_language_code="fr"), {"text": "fr: find me"})
    same(await me("translateText", chat_id=TEAM, message_ids=[1, n], to_language_code="fr"), [{"text": "fr: room one"}, {"text": "fr: find me"}])
    await me.refused("translateText", 400, "Bad Request: to_language_code is empty", text="hi")
    same([await me("checkUsername", username=name) for name in ("@free_name", "taken_name", "for_sale", "telegram")], [True, False, False, False])
    same(await me("checkUsername", chat_id=TEAM, username="free_name"), True)
    for name in ("abc", "1abcde", "abcde_", "ab__cde", "a" * 33, "abc-de"):
        has(await me("checkUsername", False, username=name), {"error_code": 400})
    await me.refused("getSendAsChats", 400, "Bad Request: there is no choice of senders in this chat.", chat_id=NEWS)
    return world, program


@test
async def chat_list():
    world, program, me, office = await club("chat_list")
    desk = office.desk
    same(await me("archiveChat", chat_id=1002), True)
    same(desk.archived, {1002})
    same(await me("unarchiveChat", chat_id=1002), True)
    same(desk.archived, set())
    same(await me("pinChat", chat_id=TEAM), True)
    has(await me("pinChat", False, chat_id=NEWS), {"error_code": 400, "description": "Bad Request: PINNED_DIALOGS_TOO_MUCH"})
    same(await me("unpinChat", chat_id=TEAM), True)
    same(desk.pinned, [])
    desk.notify[501] = {"_": "peerNotifySettings", "silent": True, "other_sound": {"_": "notificationSoundRingtone", "id": 5}}
    same(await me("muteChat", chat_id=TEAM), True)
    has(desk.notify[501], {"mute_until": 2 ** 31 - 1, "silent": True, "other_sound": {"id": 5}})
    same(await me("muteChat", chat_id=TEAM, duration=3600), True)
    assert abs(desk.notify[501]["mute_until"] - time.time() - 3600) < 5
    same(await me("muteChat", chat_id=TEAM, until_date=1999999999), True)
    has(desk.notify[501], {"mute_until": 1999999999})
    same(await me("unmuteChat", chat_id=TEAM), True)
    has(desk.notify[501], {"mute_until": 0, "silent": True})
    same(await me("markChatUnread", chat_id=1002), True)
    same(desk.unread, {1002})
    same(await me("markChatUnread", chat_id=1002, unread=False), True)
    same(desk.unread, set())
    same(await me("readMentions", chat_id=TEAM), True)
    same(await me("readReactions", chat_id=TEAM, message_thread_id=1), True)
    same((world.calls["messages.readMentions"], world.calls["messages.readReactions"]), (2, 2), "until all are read")
    same(await me("saveDraft", chat_id=1002, text="*soon*", parse_mode="MarkdownV2", reply_parameters={"message_id": 1}), True)
    has(desk.drafts[1002], {"message": "soon", "entities": [{"_": "messageEntityBold", "offset": 0, "length": 4}], "reply_to": {"reply_to_msg_id": 1}})
    same(await me("saveDraft", chat_id=1002), True)
    same(desk.drafts[1002]["message"], "")
    same(await me("deleteChatHistory", chat_id=1002), True)
    same((desk.deleted, world.calls["messages.deleteHistory"]), ([(1002, False, False, 0)] * 3, 3))
    same(await me("deleteChatHistory", chat_id=TEAM, revoke=True, max_id=5), True)
    same(desk.deleted[-1], (501, True, None, 5))
    same(await me("setOnlineStatus"), True)
    same(desk.online, True)
    same(await me("setOnlineStatus", online=False), True)
    same(desk.online, False)
    same(await me("setSlowMode", chat_id=TEAM, slow_mode_delay=30), True)
    same(await me("setSlowMode", chat_id=TEAM, slow_mode_delay=30), True, "the same again")
    has(await me("getChat", chat_id=TEAM), {"slow_mode_delay": 30})
    await me.refused("setSlowMode", 400, "Bad Request: slow_mode_delay must be 0, 5, 10, 30, 60, 300, 900 or 3600.", chat_id=TEAM, slow_mode_delay=7)
    await me.refused("setSlowMode", 400, "Bad Request: a channel or supergroup is needed here.", chat_id=1002, slow_mode_delay=10)
    same(await me("setChatUsername", chat_id=TEAM, username="@crew_room"), True)
    same(await me("setChatUsername", chat_id=TEAM, username="crew_room"), True, "the same again")
    same(world.rooms[501].username, "crew_room")
    same(await me("setChatProtectedContent", chat_id=TEAM), True)
    has(await me("getChat", chat_id=TEAM), {"has_protected_content": True})
    same(await me("setChatProtectedContent", chat_id=TEAM, has_protected_content=False), True)
    same("has_protected_content" in await me("getChat", chat_id=TEAM), False)
    same(await me("setChatMessageAutoDeleteTime", chat_id=TEAM, message_auto_delete_time=86400), True)
    has(await me("getChat", chat_id=TEAM), {"message_auto_delete_time": 86400})
    as_ = await me("getSendAsChats", chat_id=TEAM)
    same([(p.get("user") or p.get("chat"))["id"] for p in as_], [1001, NEWS])
    same([p["needs_premium"] for p in as_], [False, True])
    same(await me("setSendAsChat", chat_id=TEAM, sender_chat_id=NEWS), True)
    same(office.desk.sender, {501: 502})
    await me.refused("deleteChat", 400, "Bad Request: a private chat is deleted with deleteChatHistory.", chat_id=1002)
    same(await me("deleteChat", chat_id=TRIO), True)
    same(world.groups, {})
    same(await me("deleteChat", chat_id=TEAM), True)
    same(501 in world.rooms, False)
    return world, program


async def tried(world, me, method, params, ready, asked, wanted):
    world.heard.clear()
    world.ready = {name: answer if callable(answer) or not isinstance(answer, dict) else {"_": name.split(" ")[-1], **answer} for name, answer in ready.items()}
    found = await me(method, **params)
    if asked is not None:
        has(world.heard[-1] if world.heard else {}, asked, method + " asked")
    if wanted is not None:
        (has if isinstance(wanted, dict) else same)(found, wanted, method)
    world.ready = {}
    return found


def answers(world, me, kind, **more):
    return {"_": kind, **world.all_of(me.person), **more}


def one_story(number, **more):
    return {"_": "storyItem", "id": number, "date": 100, "expire_date": 200, "caption": f"story {number}", "media": {"_": "messageMediaUnsupported"}, **more}


BEN_HERE, FIRE = {"_": "peerUser", "user_id": 1002}, {"_": "reactionEmoji", "emoticon": "\U0001f525"}


@test
async def stories():
    world, program, me, office = await club("stories")
    there = lambda kind, **more: answers(world, me, kind, **more)
    news = {"_": "peerChannel", "channel_id": 502}
    of_ben = {"_": "peerStories", "peer": BEN_HERE, "max_read_id": 4, "stories": [one_story(5), {"_": "storyItemSkipped", "id": 6, "date": 1, "expire_date": 2}, {"_": "storyItemDeleted", "id": 7}]}
    found = await tried(world, me, "getChatStories", {"chat_id": 1002}, {"stories.getPeerStories": there("stories.peerStories", stories=of_ben)}, None, {"total_count": 3, "last_read_story_id": 4, "chat": {"id": 1002, "first_name": "Ben"}})
    has(found["stories"][0], {"story_id": 5, "caption": "story 5", "chat": {"id": 1002}})
    same([(s.get("is_skipped"), s.get("is_deleted")) for s in found["stories"]], [(None, None), (True, None), (None, True)])
    some = there("stories.stories", count=9, stories=[one_story(3, pinned=True, sent_reaction=FIRE, views={"_": "storyViews", "views_count": 8, "forwards_count": 1, "reactions_count": 2})])
    found = await tried(world, me, "getChatStories", {"chat_id": NEWS, "filter": "pinned", "offset_id": 4, "limit": 1}, {"stories.getPinnedStories": some}, {"offset_id": 4, "limit": 1}, {"total_count": 9})
    has(found["stories"][0], {"is_pinned": True, "views": 8, "forwards": 1, "reaction_count": 2, "my_reaction": {"type": "emoji", "emoji": "\U0001f525"}})
    await tried(world, me, "getChatStories", {"filter": "archived"}, {"stories.getStoriesArchive": some}, {"offset_id": 0, "limit": 100}, {"total_count": 9, "chat": {"id": 1001}})
    await me.refused("getChatStories", 400, "Bad Request: filter must be active, pinned or archived.", filter="x")
    same([s["story_id"] for s in await tried(world, me, "getStories", {"chat_id": 1002, "story_ids": 3}, {"stories.getStoriesByID": some}, {"id": [3]}, None)], [3])
    every = there("stories.allStories", count=2, state="abc", has_more=True, peer_stories=[of_ben, {"_": "peerStories", "peer": news, "stories": [one_story(1)]}], stealth_mode={"_": "storiesStealthMode"})
    found = await tried(world, me, "getActiveStories", {}, {"stories.getAllStories": every}, {"next": None, "hidden": None}, {"total_count": 2, "next_offset": "abc"})
    same([(c["chat"]["id"], len(c["stories"])) for c in found["chats"]], [(1002, 3), (NEWS, 1)])
    await tried(world, me, "getActiveStories", {"archived": True, "offset": "abc"}, {"stories.getAllStories": {**every, "has_more": False}}, {"next": True, "state": "abc", "hidden": True}, {"next_offset": None})

    sent = lambda number, **more: lambda person, q: world.wrap(person, [{"_": "updateStoryID", "id": number, "random_id": q.get("random_id", 0)}, {"_": "updateStory", "peer": {"_": "peerUser", "user_id": 1001}, "story": one_story(number, **more)}], [person])
    world.ready = {"stories.sendStory": sent(8)}
    story = await upload(me, "sendStory", {"photo": ("a.jpg", b"p" * 5000)}, caption="*Hi* [Ben](tg://user?id=1002)", parse_mode="MarkdownV2", privacy="contacts", allowed_chat_ids="@cleo_c", forbidden_chat_ids=json.dumps([1002, TEAM, TRIO]), allow_bots="true", active_period="3600")
    has(story, {"story_id": 8, "caption": "story 8", "chat": {"id": 1001}})
    asked = world.heard[-1]
    has(asked, {"caption": "Hi Ben", "period": 3600, "peer": {"_": "inputPeerSelf"}, "media": {"_": "inputMediaUploadedPhoto"}, "pinned": None})
    same([(rule["_"], len(rule.get("users", rule.get("chats", [])))) for rule in asked["privacy_rules"]], [("inputPrivacyValueAllowUsers", 1), ("inputPrivacyValueDisallowUsers", 1), ("inputPrivacyValueDisallowChatParticipants", 2), ("inputPrivacyValueAllowBots", 0), ("inputPrivacyValueAllowContacts", 0)])
    same(asked["privacy_rules"][2]["chats"], [501, 301])
    await me.refused("sendStory", 400, "Bad Request: photo or video is needed.")
    await me.refused("sendStory", 400, "Bad Request: privacy must be one of: everybody, contacts, close_friends, nobody.", photo="https://x.example/a.jpg", privacy="x")
    await tried(world, me, "editStory", {"story_id": 8, "caption": "new", "privacy": "nobody"}, {"stories.editStory": sent(8, edited=True)}, {"id": 8, "caption": "new", "media": None, "privacy_rules": [{"_": "inputPrivacyValueDisallowAll"}]}, {"story_id": 8, "is_edited": True})
    world.refuse["stories.editStory"] = [400, "STORY_NOT_MODIFIED", 1]
    await me.refused("editStory", 400, "Bad Request: the story is not changed.", story_id=8, caption="new")
    for method, params, name, answer, asked in [
        ("deleteStories", {"story_ids": [8]}, "stories.deleteStories", [8], {"id": [8]}),
        ("deleteStory", {"story_id": 8}, "stories.deleteStories", [8], {"id": [8]}),
        ("pinStories", {"story_ids": [8, 9], "chat_id": NEWS}, "stories.togglePinned", [8], {"id": [8, 9], "pinned": True}),
        ("unpinStories", {"story_ids": 8}, "stories.togglePinned", [8], {"id": [8], "pinned": False}),
        ("readStories", {"chat_id": 1002, "story_id": 5}, "stories.readStories", [5], {"max_id": 5}),
        ("setStoryReaction", {"chat_id": 1002, "story_id": 5, "reaction": "\U0001f525"}, "stories.sendReaction", world.wrap(me.person, []), {"story_id": 5, "reaction": FIRE}),
        ("setStoryReaction", {"chat_id": 1002, "story_id": 5}, "stories.sendReaction", world.wrap(me.person, []), {"reaction": {"_": "reactionEmpty"}}),
    ]:
        await tried(world, me, method, params, {name: lambda *_, answer=answer: answer}, asked, True)
    await tried(world, me, "readStories", {"chat_id": 1002}, {"stories.getPeerStories": there("stories.peerStories", stories=of_ben), "stories.readStories": lambda *_: [7]}, {"max_id": 7}, True)
    world.ready = {"stories.deleteStories": lambda *_: []}
    await me.refused("deleteStories", 400, "Bad Request: story not found", story_ids=[77])
    views = there("stories.storyViewsList", count=3, views_count=9, forwards_count=1, reactions_count=2, next_offset="n", views=[
        {"_": "storyView", "user_id": 1002, "date": 50, "reaction": FIRE},
        {"_": "storyViewPublicForward", "message": {"_": "message", "id": 4, "peer_id": news, "date": 60, "message": "", "post": True}},
        {"_": "storyViewPublicRepost", "peer_id": news, "story": one_story(2)}])
    found = await tried(world, me, "getStoryViewers", {"story_id": 8, "query": "b", "limit": 3}, {"stories.getStoryViewsList": views}, {"id": 8, "q": "b", "limit": 3}, {"total_count": 3, "views": 9, "forwards": 1, "reaction_count": 2, "next_offset": "n"})
    same([(v.get("user", v.get("chat"))["id"], v["date"], v.get("forward_message_id"), v.get("repost_story_id")) for v in found["viewers"]], [(1002, 50, None, None), (NEWS, 60, 4, None), (NEWS, 100, None, 2)])
    return world, program


@test
async def own_settings():
    world, program, me, office = await club("own_settings")
    there = lambda kind, **more: answers(world, me, kind, **more)
    rules = there("account.privacyRules", rules=[{"_": "privacyValueAllowUsers", "users": [1002]}, {"_": "privacyValueDisallowChatParticipants", "chats": [501, 301]}, {"_": "privacyValueAllowPremium"}, {"_": "privacyValueAllowContacts"}])
    shown = {"privacy": "contacts", "allow_premium_users": True, "allow_bots": False}
    found = await tried(world, me, "getPrivacy", {"setting": "last_seen"}, {"account.getPrivacy": rules}, {"key": {"_": "inputPrivacyKeyStatusTimestamp"}}, {"setting": "last_seen", **shown})
    same(([c["id"] for c in found["allowed_chats"]], [c["id"] for c in found["forbidden_chats"]]), ([1002], [TEAM, TRIO]))
    await tried(world, me, "setPrivacy", {"setting": "calls", "privacy": "nobody", "allowed_chat_ids": ["@ben_b"]}, {"account.setPrivacy": rules}, {"key": {"_": "inputPrivacyKeyPhoneCall"}}, shown)
    same([r["_"] for r in world.heard[-1]["rules"]], ["inputPrivacyValueAllowUsers", "inputPrivacyValueDisallowAll"])
    await me.refused("setPrivacy", 400, "Bad Request: privacy is empty", setting="calls")
    assert "setting must be one of: last_seen, " in (await me("getPrivacy", False, setting="x"))["description"]
    login = {"_": "authorization", "hash": 2 ** 62, "device_model": "Phone", "platform": "ios", "system_version": "1", "api_id": 5, "app_name": "App", "app_version": "2", "date_created": 10, "date_active": 20, "ip": "1.2.3.4", "country": "XX", "region": ""}
    found = await tried(world, me, "getMySessions", {}, {"account.getAuthorizations": {"_": "account.authorizations", "authorization_ttl_days": 5, "authorizations": [{**login, "hash": 0, "current": True, "official_app": True}, {**login, "unconfirmed": True}]}}, None, None)
    same([(s["session_id"], s["is_current"], s["is_official_app"], s["is_unconfirmed"]) for s in found], [("0", True, True, False), (str(2 ** 62), False, False, True)])
    has(found[1], {"device": "Phone", "ip": "1.2.3.4", "last_active_date": 20})
    ok = lambda *_: True
    await me.refused("terminateSession", 400, "Bad Request: session_id must be one of getMySessions, but not the current session.", session_id="0")
    for method, params, name, asked in [
        ("terminateSession", {"session_id": str(2 ** 62)}, "account.resetAuthorization", {"hash": 2 ** 62}),
        ("terminateOtherSessions", {}, "auth.resetAuthorizations", {}),
        ("confirmSession", {"session_id": str(2 ** 62)}, "account.changeAuthorizationSettings", {"hash": 2 ** 62, "confirmed": True}),
        ("setMyEmojiStatus", {"emoji_status_custom_emoji_id": "77", "emoji_status_expiration_date": 99}, "account.updateEmojiStatus", {"emoji_status": {"_": "emojiStatus", "document_id": 77, "until": 99}}),
        ("setMyEmojiStatus", {}, "account.updateEmojiStatus", {"emoji_status": {"_": "emojiStatusEmpty"}}),
        ("setMyBirthday", {"day": 3, "month": 4, "year": 1990}, "account.updateBirthday", {"birthday": {"_": "birthday", "day": 3, "month": 4, "year": 1990}}),
        ("setMyBirthday", {}, "account.updateBirthday", {"birthday": None}),
        ("setMyPersonalChannel", {"chat_id": NEWS}, "account.updatePersonalChannel", {"channel": {"_": "inputChannel", "channel_id": 502}}),
        ("setMyPersonalChannel", {}, "account.updatePersonalChannel", {"channel": {"_": "inputChannelEmpty"}}),
        ("removeStickerSet", {"name": "https://t.me/addstickers/cats"}, "messages.uninstallStickerSet", {"stickerset": {"_": "inputStickerSetShortName", "short_name": "cats"}}),
    ]:
        await tried(world, me, method, params, {name: ok}, asked, True)
    await tried(world, me, "addStickerSet", {"name": "cats"}, {"messages.installStickerSet": {"_": "messages.stickerSetInstallResultSuccess"}}, {"stickerset": {"short_name": "cats"}}, True)
    await me.refused("setMyBirthday", 400, "Bad Request: day and month are both needed.", day=3)
    blocked = there("contacts.blockedSlice", count=7, blocked=[{"_": "peerBlocked", "peer_id": BEN_HERE, "date": 5}, {"_": "peerBlocked", "peer_id": {"_": "peerChannel", "channel_id": 502}, "date": 6}])
    found = await tried(world, me, "getBlockedUsers", {"offset": 2, "limit": 2}, {"contacts.getBlocked": blocked}, {"offset": 2, "limit": 2}, {"total_count": 7})
    same([(b["date"], b.get("user", b.get("chat"))["id"]) for b in found["blocked"]], [(5, 1002), (6, NEWS)])
    imported = {"_": "contacts.importedContacts", "imported": [{"_": "importedContact", "user_id": 1002, "client_id": 0}], "popular_invites": [], "retry_contacts": [2], "users": [world.people[1002].user(me.person)]}
    contacts = [{"phone_number": "+1555", "first_name": "Ben"}, {"phone_number": 1666, "first_name": "No"}, {"phone_number": "1777", "first_name": "Later", "last_name": "L"}]
    found = await tried(world, me, "importContacts", {"contacts": contacts}, {"contacts.importContacts": imported}, None, {"not_found": ["1666"], "try_later": ["1777"]})
    same(([u["id"] for u in found["users"]], [(c["client_id"], c["phone"], c["last_name"]) for c in world.heard[-1]["contacts"]]), ([1002], [(0, "+1555", ""), (1, "1666", ""), (2, "1777", "L")]))
    await me.refused("importContacts", 400, "Bad Request: every contact needs phone_number and first_name.", contacts=[{"first_name": "x"}])
    top = there("contacts.topPeers", categories=[{"_": "topPeerCategoryPeers", "category": {"_": "topPeerCategoryGroups"}, "count": 1, "peers": [{"_": "topPeer", "peer": {"_": "peerChannel", "channel_id": 501}, "rating": 1.5}]}])
    same([c["id"] for c in await tried(world, me, "getTopChats", {"filter": "groups", "limit": 5}, {"contacts.getTopPeers": top}, {"groups": True, "correspondents": None, "limit": 5}, None)], [TEAM])
    stars = there("payments.starsStatus", balance={"_": "starsAmount", "amount": 50, "nanos": 7})
    same(await tried(world, me, "getMyStarBalance", {}, {"payments.getStarsStatus": stars}, {"peer": {"_": "inputPeerSelf"}}, None), {"amount": 50, "nanostar_amount": 7})
    empty = {"_": "documentEmpty", "id": 1}
    pictures = {name: empty for name in ("static_icon", "appear_animation", "select_animation", "activate_animation", "effect_animation")}
    known = {"_": "messages.availableReactions", "hash": 1, "reactions": [{"_": "availableReaction", "reaction": "\U0001f525", "title": "Fire", **pictures}, {"_": "availableReaction", "reaction": "x", "title": "Old", "inactive": True, **pictures}, {"_": "availableReaction", "reaction": "\U0001f973", "title": "Party", "premium": True, **pictures}]}
    same(await tried(world, me, "getAvailableReactions", {}, {"messages.getAvailableReactions": known}, None, None), [{"emoji": "\U0001f525", "title": "Fire", "is_premium": False}, {"emoji": "\U0001f973", "title": "Party", "is_premium": True}])
    sets = {"_": "messages.allStickers", "hash": 1, "sets": [{"_": "stickerSet", "id": 1, "access_hash": 2, "title": "Cats", "short_name": "cats", "count": 9, "hash": 3}]}
    same(await tried(world, me, "getMyStickerSets", {}, {"messages.getAllStickers": sets}, None, None), [{"name": "cats", "title": "Cats", "sticker_type": "regular", "sticker_count": 9}])
    folder = {"_": "dialogFilter", "id": 2, "title": {"_": "textWithEntities", "text": "Work", "entities": []}, "groups": True, "emoticon": "\U0001f4bc", "pinned_peers": [{"_": "inputPeerUser", "user_id": 1002, "access_hash": 1}], "include_peers": [{"_": "inputPeerChannel", "channel_id": 501, "access_hash": 1}, {"_": "inputPeerSelf"}], "exclude_peers": [{"_": "inputPeerChat", "chat_id": 301}]}
    world.folders = [{"_": "dialogFilterDefault"}, folder]
    ready = {"messages.getDialogFilters": lambda *_: {"_": "messages.dialogFilters", "filters": world.folders}, "messages.updateDialogFilter": ok}
    ids = lambda found: [[c["id"] for c in found[name]] for name in ("pinned_chats", "included_chats", "excluded_chats")]
    found = await tried(world, me, "getChatFolders", {}, ready, None, None)
    has(found[0], {"folder_id": 2, "name": "Work", "icon_emoji": "\U0001f4bc", "include_groups": True, "include_bots": False, "is_shared": False})
    same((len(found), ids(found[0])), (1, [[1002], [TEAM, 1001], [TRIO]]))
    made = await tried(world, me, "createChatFolder", {"name": "New", "included_chat_ids": ["@cleo_c", NEWS], "exclude_muted": True}, ready, {"id": 3, "filter": {"id": 3, "exclude_muted": True, "title": {"text": "New"}}}, {"folder_id": 3, "exclude_muted": True})
    same((ids(made), [p["_"] for p in world.heard[-1]["filter"]["include_peers"]]), ([[], [1003, NEWS], []], ["inputPeerUser", "inputPeerChannel"]))
    same(ids(await tried(world, me, "editChatFolder", {"folder_id": 2, "name": "Job", "pinned_chat_ids": []}, ready, {"filter": {"title": {"text": "Job"}, "groups": True}}, {"name": "Job"})), [[], [TEAM, 1001], [TRIO]])
    same(ids(await tried(world, me, "addChatsToFolder", {"folder_id": 2, "chat_ids": [TRIO, 1002, NEWS]}, ready, None, {"folder_id": 2})), [[1002], [TEAM, 1001, TRIO, NEWS], []])
    same(ids(await tried(world, me, "removeChatsFromFolder", {"folder_id": 2, "chat_ids": [1002, "me"]}, ready, None, {"folder_id": 2})), [[], [TEAM], [TRIO]])
    await tried(world, me, "deleteChatFolder", {"folder_id": 2}, ready, {"id": 2, "filter": None}, True)
    await tried(world, me, "setChatFolderOrder", {"folder_ids": [3, 2]}, {"messages.updateDialogFiltersOrder": ok}, {"order": [3, 2]}, True)
    world.ready = ready
    await me.refused("editChatFolder", 400, "Bad Request: folder not found", folder_id=9, name="x")
    world.refuse["messages.updateDialogFilter"] = [400, "FILTER_INCLUDE_EMPTY", 1]
    await me.refused("createChatFolder", 400, "Bad Request: a folder needs at least one chat or one include_\u2026 option.", name="x")
    return world, program


@test
async def running_chats():
    world, program, me, office = await club("running_chats")
    there = lambda kind, **more: answers(world, me, kind, **more)
    nothing = lambda *_: world.wrap(me.person, [])
    channel = {"_": "peerChannel", "channel_id": 502}
    found = await tried(world, me, "searchChats", {"query": "te", "limit": 5}, {"contacts.search": there("contacts.found", my_results=[{"_": "peerChannel", "channel_id": 501}], results=[BEN_HERE, channel])}, {"q": "te", "limit": 5}, None)
    same(([c["id"] for c in found["my_chats"]], [c["id"] for c in found["chats"]]), ([TEAM], [1002, NEWS]))
    alike = {"_": "messages.chatsSlice", "count": 40, "chats": [{**world.rooms[502].chat(me.person), "participants_count": 900}]}
    found = await tried(world, me, "getSimilarChats", {"chat_id": NEWS}, {"channels.getChannelRecommendations": alike}, {"channel": {"channel_id": 502}}, {"total_count": 40})
    same([(c["id"], c["member_count"]) for c in found["chats"]], [(NEWS, 900)])
    for params, method, asked in [
        ({"bot": "@ben_b", "url": "https://a.example"}, "messages.requestWebView", {"url": "https://a.example", "platform": "android", "peer": {"user_id": 1002}}),
        ({"bot": "@ben_b", "name": "shop", "chat_id": TEAM, "start_parameter": "s"}, "messages.requestAppWebView", {"start_param": "s", "peer": {"channel_id": 501}, "app": {"_": "inputBotAppShortName", "short_name": "shop", "bot_id": {"user_id": 1002}}}),
        ({"bot": "@ben_b", "platform": "ios"}, "messages.requestMainWebView", {"platform": "ios", "bot": {"user_id": 1002}}),
    ]:
        await tried(world, me, "getWebAppUrl", params, {method: {"_": "webViewResultUrl", "url": "https://b.example#x"}}, asked, {"url": "https://b.example#x"})
    options = {"is_forum": True, "has_topic_tabs": True, "join_by_request": True, "join_to_send_messages": False, "has_visible_history": True, "has_hidden_members": True, "has_aggressive_anti_spam_enabled": False, "show_profiles": True}
    names = ("toggleForum", "toggleJoinRequest", "toggleJoinToSend", "togglePreHistoryHidden", "toggleParticipantsHidden", "toggleAntiSpam", "toggleSignatures")
    await tried(world, me, "setChatOptions", {"chat_id": TEAM, **options}, {f"channels.{name}": nothing for name in names}, None, True)
    same([(q["_"].split(".")[1], q.get("enabled", q.get("signatures_enabled"))) for q in world.heard], [("toggleForum", True), ("toggleJoinRequest", True), ("toggleJoinToSend", False), ("togglePreHistoryHidden", False), ("toggleParticipantsHidden", True), ("toggleAntiSpam", False), ("toggleSignatures", True)])
    same((world.heard[0]["tabs"], world.heard[-1]["profiles_enabled"]), (True, True))
    await me.refused("setChatOptions", 400, "Bad Request: no option was given.", chat_id=TEAM)
    for given, asked in [({"available_reactions": "all", "allow_custom_emoji": True}, {"_": "chatReactionsAll", "allow_custom": True}), ({"available_reactions": []}, {"_": "chatReactionsNone"}), ({"available_reactions": ["\U0001f525", {"type": "custom_emoji", "custom_emoji_id": "7"}]}, {"_": "chatReactionsSome", "reactions": [FIRE, {"_": "reactionCustomEmoji", "document_id": 7}]})]:
        await tried(world, me, "setChatAvailableReactions", {"chat_id": TEAM, "max_reaction_count": 3, **given}, {"messages.setChatAvailableReactions": nothing}, {"available_reactions": asked, "reactions_limit": 3}, True)
    await tried(world, me, "setChatDiscussionGroup", {"chat_id": NEWS, "linked_chat_id": TEAM}, {"channels.setDiscussionGroup": lambda *_: True}, {"broadcast": {"channel_id": 502}, "group": {"channel_id": 501}}, True)
    await tried(world, me, "setChatDiscussionGroup", {"chat_id": NEWS}, {"channels.setDiscussionGroup": lambda *_: True}, {"group": {"_": "inputChannelEmpty"}}, True)
    same(await tried(world, me, "getChatOnlineCount", {"chat_id": TEAM}, {"messages.getOnlines": {"_": "chatOnlines", "onlines": 12}}, None, None), 12)
    rounds = iter([5, 0])
    await tried(world, me, "deleteUserHistory", {"chat_id": TEAM, "user_id": 1002}, {"channels.deleteParticipantHistory": lambda *_: {"_": "messages.affectedHistory", "pts": 1, "pts_count": 0, "offset": next(rounds)}}, {"participant": {"user_id": 1002}}, True)
    same(len(world.heard), 2)
    said = lambda text: {"_": "message", "id": 3, "peer_id": {"_": "peerChannel", "channel_id": 501}, "from_id": BEN_HERE, "date": 5, "message": text}
    member = {"_": "channelParticipant", "user_id": 1003, "date": 1}
    log = [("ChangeTitle", {"prev_value": "Old", "new_value": "New"}), ("EditMessage", {"prev_message": said("a"), "new_message": said("b")}), ("DeleteMessage", {"message": said("gone")}), ("ParticipantJoin", {}), ("ToggleSlowMode", {"prev_value": 0, "new_value": 10}),
           ("ParticipantToggleBan", {"prev_participant": member, "new_participant": {"_": "channelParticipantBanned", "peer": {"_": "peerUser", "user_id": 1003}, "kicked_by": 1002, "date": 2, "left": True, "banned_rights": {"_": "chatBannedRights", "view_messages": True, "until_date": 0}}}),
           ("ToggleInvites", {"new_value": True}), ("ChangeLinkedChat", {"prev_value": 0, "new_value": 502})]
    events = there("channels.adminLogResults", events=[{"_": "channelAdminLogEvent", "id": 2 ** 60 + i, "date": 5, "user_id": 1002, "action": {"_": "channelAdminLogEventAction" + name, **more}} for i, (name, more) in enumerate(log)])
    found = await tried(world, me, "getChatEventLog", {"chat_id": TEAM, "event_types": ["ban", "edit"], "user_ids": ["@ben_b"], "query": "x", "offset": str(2 ** 61)}, {"channels.getAdminLog": events}, {"q": "x", "max_id": 2 ** 61, "events_filter": {"ban": True, "edit": True, "join": None}}, {"next_offset": str(2 ** 60 + 7)})
    has(found["events"][0], {"type": "change_title", "old_value": "Old", "new_value": "New", "user": {"id": 1002}, "event_id": str(2 ** 60)})
    has(found["events"][1], {"type": "edit_message", "old_message": {"text": "a"}, "new_message": {"text": "b"}})
    has(found["events"][2], {"type": "delete_message", "message": {"text": "gone", "from": {"id": 1002}}})
    has(found["events"][4], {"type": "toggle_slow_mode", "old_value": 0, "new_value": 10})
    has(found["events"][5], {"old_member": {"status": "member", "user": {"id": 1003}}, "new_member": {"status": "kicked"}})
    has(found["events"][6], {"type": "toggle_invites", "new_value": True})
    has(found["events"][7], {"old_linked_chat_id": None, "new_linked_chat_id": NEWS})
    assert "every one of event_types must be one of: join, " in (await me("getChatEventLog", False, chat_id=TEAM, event_types=["x"]))["description"]
    rounds = iter([True, False])
    heard = lambda *_: {"_": "messages.transcribedAudio", "transcription_id": 5, "text": "hello", "pending": next(rounds)}
    same(await tried(world, me, "transcribeAudio", {"chat_id": 1002, "message_id": 4}, {"messages.transcribeAudio": heard}, {"msg_id": 4}, None), {"text": "hello", "is_final": True})
    world.refuse["messages.transcribeAudio"] = [400, "PREMIUM_ACCOUNT_REQUIRED", 1]
    await me.refused("transcribeAudio", 400, "Bad Request: only accounts with Telegram Premium can use this method.", chat_id=1002, message_id=4)
    await tried(world, me, "addChecklistTasks", {"chat_id": 1002, "message_id": 4, "tasks": ["one", {"id": 7, "text": "<b>two</b>", "parse_mode": "HTML"}]}, {"messages.appendTodoList": nothing}, {"msg_id": 4}, True)
    same([(t["id"], t["title"]["text"], len(t["title"]["entities"])) for t in world.heard[-1]["list"]], [(1, "one", 0), (7, "two", 1)])
    await tried(world, me, "markChecklistTasks", {"chat_id": 1002, "message_id": 4, "done_task_ids": [1], "open_task_ids": 7}, {"messages.toggleTodoCompleted": nothing}, {"completed": [1], "incompleted": [7]}, True)
    asking = there("messages.chatInviteImporters", count=2, importers=[{"_": "chatInviteImporter", "user_id": 1002, "date": 5, "requested": True, "about": "me!"}, {"_": "chatInviteImporter", "user_id": 1003, "date": 6, "requested": True}])
    joined = there("messages.chatInviteImporters", count=2, importers=[{"_": "chatInviteImporter", "user_id": 1002, "date": 5}, {"_": "chatInviteImporter", "user_id": 1003, "date": 6, "approved_by": 1001}])
    asking.pop("chats"), joined.pop("chats")
    found = await tried(world, me, "getChatJoinRequests", {"chat_id": TEAM, "query": "b"}, {"messages.getChatInviteImporters": asking}, {"requested": True, "q": "b", "link": None}, {"total_count": 2})
    same([r["user"]["id"] for r in found["requests"]], [1002, 1003])
    found = await tried(world, me, "getChatInviteLinkMembers", {"chat_id": TEAM, "invite_link": "https://t.me/+abc"}, {"messages.getChatInviteImporters": joined}, {"requested": None, "link": "https://t.me/+abc"}, {"total_count": 2})
    has(found["members"][1], {"user": {"id": 1003}, "approved_by": {"id": 1001}})
    for method, params, name, asked in [
        ("approveAllChatJoinRequests", {}, "messages.hideAllChatJoinRequests", {"approved": True, "link": None}),
        ("declineAllChatJoinRequests", {"invite_link": "https://t.me/+abc"}, "messages.hideAllChatJoinRequests", {"approved": None, "link": "https://t.me/+abc"}),
        ("deleteChatInviteLink", {"invite_link": "https://t.me/+abc"}, "messages.deleteExportedChatInvite", {"link": "https://t.me/+abc"}),
    ]:
        await tried(world, me, method, {"chat_id": TEAM, **params}, {name: (lambda *_: True) if "delete" in name else nothing}, asked, True)
    call = {"_": "inputGroupCall", "id": 2 ** 55, "access_hash": 9}
    going = {"_": "updateGroupCall", "peer": {"_": "peerChannel", "channel_id": 501}, "call": {"_": "groupCall", "id": 2 ** 55, "access_hash": 9, "participants_count": 0, "unmuted_video_limit": 1, "version": 1}}
    same(await tried(world, me, "startVideoChat", {"chat_id": TEAM, "title": "Talk", "schedule_date": 99}, {"phone.createGroupCall": lambda person, q: world.wrap(person, [going])}, {"title": "Talk", "schedule_date": 99}, None), {"video_chat_id": str(2 ** 55)})
    await me.refused("endVideoChat", 400, "Bad Request: the chat has no video chat.", chat_id=TEAM)
    office.look["full", 501] = {"call": call}
    for method, params, name, asked in [("setVideoChatTitle", {"title": "New"}, "phone.editGroupCallTitle", {"title": "New"}), ("inviteToVideoChat", {"user_ids": ["@ben_b", 1003]}, "phone.inviteToGroupCall", {}), ("endVideoChat", {}, "phone.discardGroupCall", {})]:
        await tried(world, me, method, {"chat_id": TEAM, **params}, {name: nothing}, {"call": call, **asked}, True)
    await me.refused("declineCall", 400, "Bad Request: call not found; it has ended, or updates of the kind call are not requested.", call_id="5")
    ids = [world.post(world.rooms[501], world.people[1002], f"part {i}", quiet=True, grouped_id=77)[0] for i in range(3)]
    world.post(world.rooms[501], world.people[1002], "other", quiet=True)
    same([m["text"] for m in await me("getMediaGroup", chat_id=TEAM, message_id=ids[1])], ["part 0", "part 1", "part 2"])
    same(len(await me("copyMediaGroup", chat_id=1002, from_chat_id=TEAM, message_id=ids[2])), 3)
    same(len(await me("forwardMediaGroup", chat_id=1002, from_chat_id=TEAM, message_id=ids[0])), 3)
    await me.refused("getMediaGroup", 400, "Bad Request: message not found", chat_id=TEAM, message_id=999)
    return world, program


@test
async def scheduled():
    world, program, me, office = await club("scheduled")
    when = int(time.time()) + 3600
    m = await me("sendMessage", chat_id=1002, text="<b>later</b>", parse_mode="HTML", schedule_date=when)
    has(m, {"text": "later", "is_scheduled": True, "date": when, "chat": {"id": 1002}, "from": {"id": 1001}})
    now = await me("sendMessage", chat_id=1002, text="now")
    same("is_scheduled" in now, False)
    data = os.urandom(5000)
    p = await upload(me, "sendDocument", {"document": ("a.bin", data)}, chat_id=TEAM, caption="file later", schedule_date=str(when))
    has(p, {"caption": "file later", "is_scheduled": True, "chat": {"id": TEAM}})
    same(await whole(me, p["document"]["file_id"]), data, "a file of a scheduled message")
    f = await me("forwardMessage", chat_id=TEAM, from_chat_id=1002, message_id=now["message_id"], schedule_date=when)
    has(f, {"text": "now", "is_scheduled": True})
    same([m["text"] for m in (await me("getChatHistory", chat_id=1002, limit=1))["messages"]], ["now"])
    all = await me("getScheduledMessages", chat_id=TEAM)
    same([(m.get("text") or m.get("caption"), m["message_id"]) for m in all], [("file later", p["message_id"]), ("now", f["message_id"])])
    same([m["message_id"] for m in await me("getScheduledMessages", chat_id=TEAM, message_id=f["message_id"])], [f["message_id"]])
    same(await me("getScheduledMessages", chat_id=TEAM, message_ids=[999]), [])
    sent = await me("sendScheduledMessages", chat_id=TEAM, message_ids=[p["message_id"]])
    has(sent[0], {"caption": "file later", "chat": {"id": TEAM}})
    same("is_scheduled" in sent[0], False)
    same(await me("deleteScheduledMessages", chat_id=TEAM, message_id=f["message_id"]), True)
    same(await me("getScheduledMessages", chat_id=TEAM), [])
    await me.refused("deleteScheduledMessages", 400, "Bad Request: message to delete not found", chat_id=TEAM, message_id=f["message_id"])
    same(await me("getScheduledMessages", chat_id=1002), [m])
    album = await me("sendMediaGroup", chat_id=1002, schedule_date=when, media=[{"type": "document", "media": p["document"]["file_id"]}] * 2)
    same([(m["is_scheduled"], m["date"]) for m in album], [(True, when)] * 2)
    has(await me("sendLocation", chat_id=1002, latitude=1, longitude=2, schedule_date=when), {"is_scheduled": True, "location": {"latitude": 1.0}})
    same(await me.updates(1, 1), [], "nothing is reported")
    return world, program


@test
async def bot_buttons():
    world, program, me, office = await club("bot_buttons")
    desk = office.desk
    bot = world.add(Person(1500, name="Shop", username="shop_bot"))
    bot.more.update(bot=True, bot_info_version=1)
    begun = await me("startBot", chat_id="@shop_bot", start_parameter="ref7")
    has(begun, {"text": "/start", "chat": {"id": 1500}, "outgoing": True})
    has(await me("startBot", chat_id="@shop_bot"), {"text": "/start"})
    same(desk.started, ["ref7"])
    await me.refused("startBot", 400, "Bad Request: this is not a bot.", chat_id=1002)
    inline = lambda text, kind, **more: {"_": "keyboardInlineButton", "text": text, "type": {"_": "inlineButtonType" + kind, **more}}
    rows = [[inline("Yes", "Callback", data=telegram.b64(b"yes:1")), inline("Raw", "Callback", data=telegram.b64(b"\xff\x00"))],
            [inline("Site", "Url", url="https://x.example"), inline("Copy", "Copy", copy_text="code"), inline("Find", "SwitchInline", query="cats", same_peer=True)],
            [inline("Play", "Game"), inline("Slow", "Callback", data=telegram.b64(b"sleep")), inline("Secret", "Callback", data=telegram.b64(b"x"), requires_password=True), inline("Me", "UserProfile", user_id=5)]]
    rows[0][0]["style"] = {"_": "keyboardButtonStyle", "bg_success": True, "icon": 99}
    markup = {"_": "replyInlineMarkup", "rows": [{"_": "keyboardInlineButtonRow", "buttons": row} for row in rows]}
    n = world.say(bot, me.person, "Choose", reply_markup=markup)
    got = (await me.updates(1))[0]["message"]
    n = got["message_id"]
    keys = got["reply_markup"]["inline_keyboard"]
    same(keys[0], [{"text": "Yes", "callback_data": "yes:1", "style": "success", "icon_custom_emoji_id": "99"}, {"text": "Raw", "callback_data_base64": telegram.b64(b"\xff\x00")}])
    same(keys[1], [{"text": "Site", "url": "https://x.example"}, {"text": "Copy", "copy_text": {"text": "code"}}, {"text": "Find", "switch_inline_query_current_chat": "cats"}])
    same(keys[2], [{"text": "Play", "callback_game": {}}, {"text": "Slow", "callback_data": "sleep"}, {"text": "Secret", "callback_data": "x"}, {"text": "Me", "url": "tg://user?id=5"}])
    click = lambda **more: me("clickButton", chat_id=1500, message_id=n, **more)
    same(await click(text="Yes"), {"type": "callback", "text": "Thanks", "show_alert": True, "button": keys[0][0]})
    has(await click(row=0, column=1), {"type": "callback"})
    has(await click(callback_data="yes:1"), {"type": "callback", "text": "Thanks"})
    has(await click(callback_data_base64=telegram.b64(b"\xff\x00")), {"type": "callback"})
    same(desk.pressed, [b"yes:1", b"\xff\x00", b"yes:1", b"\xff\x00"])
    same(await click(row=1), {"type": "url", "button": keys[1][0]})
    has(await click(text="Copy"), {"type": "copy_text"})
    has(await click(text="Find"), {"type": "switch_inline_query"})
    has(await click(text="Play"), {"type": "callback", "url": "https://game.example"})
    has(await me("clickButton", False, chat_id=1500, message_id=n, text="Slow"), {"error_code": 504})
    for what, wrong in [(dict(text="Secret"), "this button wants the password of the account; press it in a Telegram app."), (dict(text="No"), "the message has no such button."), (dict(row=9), "the message has no such button."), ({}, "text, callback_data or row and column of the button is needed.")]:
        await me.refused("clickButton", 400, "Bad Request: " + wrong, chat_id=1500, message_id=n, **what)
    await me.refused("clickButton", 400, "Bad Request: message not found", chat_id=1500, message_id=999, text="Yes")
    await me.refused("clickButton", 400, "Bad Request: the message has no such button.", chat_id=1500, message_id=begun["message_id"], text="Yes")
    plain = {"_": "replyKeyboardMarkup", "rows": [{"_": "keyboardButtonRow", "buttons": [{"_": "keyboardButton", "text": "Help", "type": {"_": "buttonTypeDefault"}}, {"_": "keyboardButton", "text": "Phone", "type": {"_": "buttonTypeRequestPhone"}}]}]}
    world.say(bot, me.person, "Menu", reply_markup=plain)
    got = (await me.updates(1))[0]["message"]
    same(got["reply_keyboard"], {"keyboard": [[{"text": "Help"}, {"text": "Phone", "request_contact": True}]]})
    has(await me("clickButton", chat_id=1500, message_id=got["message_id"], text="Help"), {"type": "message", "message": {"text": "Help", "chat": {"id": 1500}}, "button": {"text": "Help"}})
    await me.refused("clickButton", 400, "Bad Request: this button only works in a Telegram app.", chat_id=1500, message_id=got["message_id"], text="Phone")
    found = await me("getInlineBotResults", bot="@shop_bot", query="cat")
    same(found, {"query_id": str(2 ** 60 + 1), "next_offset": "2", "results": [{"id": f"r{i}", "type": "article", "title": f"cat {i}", "url": "https://x.example", "message_text": f"text {i}"} for i in range(2)]})
    same("next_offset" in await me("getInlineBotResults", bot=1500, query="cat", offset="2", chat_id=TEAM), False)
    await me.refused("getInlineBotResults", 400, "Bad Request: this bot has no inline mode.", bot=1002)
    m = await me("sendInlineBotResult", chat_id=TEAM, query_id=found["query_id"], result_id="r1", disable_notification=True, hide_via_bot=True)
    has(m, {"text": "text of r1", "chat": {"id": TEAM}, "via_bot": {"id": 1500}})
    has(desk.said[-1], {"silent": True, "hide_via": True})
    has(await me("sendInlineBotResult", chat_id=1002, query_id=found["query_id"], result_id="r0", schedule_date=int(time.time()) + 900), {"is_scheduled": True})
    await program.change(MESSAGES_PER_MINUTE=1)
    await me("startBot", chat_id=1500)
    too_many(await me("startBot", False, chat_id=1500), 60)
    return world, program


@test
async def reply_to_nothing():
    world, program, me, office = await club("reply_to_nothing")
    nothing = "Bad Request: message to be replied not found"
    for chat in (1002, TEAM, TRIO):
        before = len(world.sent)
        await me.refused("sendMessage", 400, nothing, chat_id=chat, text="x", reply_parameters={"message_id": 321})
        await me.refused("sendMessage", 400, nothing, chat_id=chat, text="x", reply_to_message_id=321)
        await me.refused("sendDice", 400, nothing, chat_id=chat, reply_parameters={"message_id": 321})
        same(len(world.sent), before, "nothing is sent")
        has(await me("sendMessage", chat_id=chat, text="anyway", reply_parameters={"message_id": 321, "allow_sending_without_reply": True}), {"text": "anyway"})
    await me.refused("forwardMessage", 400, nothing, chat_id=TEAM, from_chat_id=1002, message_id=1, reply_parameters={"message_id": 321})
    await me.refused("sendMessage", 400, nothing, chat_id=1002, text="x", reply_parameters={"message_id": 321, "chat_id": TEAM})
    world.post(world.rooms[501], world.people[1002], "old one", quiet=True)
    old = world.rooms[501].next_id - 1
    asked = world.calls["channels.getMessages"]
    m = await me("sendMessage", chat_id=TEAM, text="to the old one", reply_parameters={"message_id": old})
    m = await me("sendMessage", chat_id=TEAM, text="to the old one", reply_parameters={"message_id": old})
    same(world.calls["channels.getMessages"] - asked, 1, "a known message is not looked up")
    has(await me("sendMessage", chat_id=TEAM, text="in a topic", message_thread_id=77), {"text": "in a topic"})
    m = await me("sendLocation", chat_id=1002, latitude=1, longitude=2, live_period=300, heading=90, proximity_alert_radius=500)
    has(m["location"], {"live_period": 300, "heading": 90, "proximity_alert_radius": 500})
    return world, program


ADVANCED = {"Python": (PYTHON, "python/advanced.py"), "JavaScript": ("node", "javascript/advanced.mjs")}


async def advanced(world, me, a, b, name, command):
    out = open(os.path.join(HERE, "out", "advanced.log"), "w+")
    process = subprocess.Popen(command, cwd=EXAMPLES, stdout=out, stderr=out, env={**os.environ, "TOKEN": me.token, "PYTHONUNBUFFERED": "1", "PYTHONDONTWRITEBYTECODE": "1"}, start_new_session=True)
    said = lambda: open(out.name).read()

    async def until(true, what):
        end = time.time() + 20
        while not (found := true()):
            if time.time() > end or process.poll() is not None:
                raise Wrong(f"{name}: {what}: {said()[-1500:]}")
            await asyncio.sleep(0.02)
        return found

    async def result(words, start, **more):
        n = world.say(a, b, words, **more) and a.next_id - 1
        latest = lambda: next((u["message"]["message"] for u in reversed(a.log) if u.get("message", {}).get("id") == n), "")
        await until(lambda: latest().startswith(start), f"{words} gives {latest()!r}")
        return latest()

    try:
        await until(lambda: "in any chat" in said(), "does not start")
        assert "Logged in as Anna" in said(), said()
        world.say(b, a, ".ping")
        world.say(a, b, "something .id")
        world.say(b, a, "bonjour")
        reply = {"reply_to": {"_": "messageReplyHeader", "reply_to_msg_id": a.next_id - 1}}
        await result(".ping", "pong, ")
        same(await result(".id", "id: "), f"id: 1002\naccess hash: {1002 * 7 + 1001}", name)
        assert (await result(".who @ben_b", "Ben")).startswith("Ben (1002)\nlong_ago"), name
        same(await result(".translate en", "en: ", **reply), "en: bonjour", name)
        world.office.desk.later.clear()
        await result(".remind 20m drink some water", "in 20m in Saved Messages: drink some water")
        [m] = world.office.desk.later[1001, 1001]
        assert m["message"] == "drink some water" and abs(m["date"] - time.time() - 1200) < 5, m
        await result(".remind soon", "like this: ")
        if name == "Python":
            same(await result(".count bonjour", "3"), "3 messages found", name)
            await result(".mute", "muted")
            assert world.office.desk.notify[1002]["mute_until"] > time.time() + 3000
            world.say(a, b, ".save", **reply)
            await until(lambda: any(u.get("message", {}).get("message") == "bonjour" and u["message"]["peer_id"].get("user_id") == 1001 for u in a.log), ".save does not forward")
            world.say(a, b, ".clean 3")
            mine = a.next_id - 1
            await until(lambda: (id(a), mine) in world.office.gone and (id(a), mine - 3) in world.office.gone, ".clean does not delete")
        else:
            same(await result(".last 2", "Anna: "), "Anna: like this: .remind 20m drink some water\nAnna: .last 2", name)
        assert "Problem" not in said(), said()
        world.say(a, b, ".translate en")
        await until(lambda: "Problem: reply to a message with this command" in said(), "a mistake is not told")
        same(await result(".id me", "id: 1001"), f"id: 1001\naccess hash: {1001 * 7 + 1001}", "it goes on after a mistake")
        assert me.token not in said(), f"{name} prints the token"
        os.killpg(process.pid, signal.SIGINT)
        await asyncio.sleep(0.2)
        if rest := await me("getUpdates", timeout=0):
            await me("getUpdates", offset=rest[-1]["update_id"] + 1, timeout=0)
        print(f"      advanced {name}: good")
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        out.close()


@test
async def advanced_examples():
    a, b = anna(), ben()
    world, program = await world_and_program("advanced_examples", a, b)
    me = await program.login(a)
    await me("sendMessage", chat_id="@ben_b", text="to ben")
    for name, command in ADVANCED.items():
        if runs_here(name, command):
            await advanced(world, me, a, b, name, command)
        else:
            print("      not installed here:", name)
    return world, program


@test
async def raw_example():
    a, b = anna(), ben()
    world, program = await world_and_program("raw_example", a, b)
    me = await program.login(a)
    old = (await me("sendMessage", chat_id="me", text="old"))["message_id"]
    if not runs_here("raw", (PYTHON, "python/raw.py")):
        print("      not installed here: raw")
        return world, program
    process = await asyncio.create_subprocess_exec(PYTHON, "python/raw.py", cwd=EXAMPLES, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT, env={**os.environ, "TOKEN": me.token})
    said = (await asyncio.wait_for(process.communicate(), 40))[0].decode()
    same(said, f"Logged in as Anna\nLast messages: [{old}]\nSent: {old + 1}\nChanged\nDeleted: 1\n")
    same([q["message"] for _, q in world.sent][-1], "Hello from a raw method")
    same((id(a), old + 1) in world.office.gone, True, "the message is deleted")
    return world, program


class Piped:
    def __init__(self, name, account=None, folder="data"):
        self.home = os.path.join(RUNS, name)
        self.folder, self.account, self.number, self.answers, self.updates, self.odd, self.told = folder, account, 0, {}, [], [], []
        self.progress = collections.defaultdict(list)

    async def start(self, **more):
        os.makedirs(self.home, exist_ok=True)
        about = {"API_ID": "12345", "API_HASH": "0123456789abcdef" * 2, "TRUST_KEY": telegram.TRUST}
        pipes = dict(stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE, limit=1 << 26)
        self.process = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), "pipe", self.folder, cwd=self.home, env={**os.environ, **about, **more}, **pipes)
        self.reader = asyncio.create_task(self.read())
        return self

    async def read(self):
        async for line in self.process.stdout:
            line = json.loads(line)
            if "update" in line:
                self.updates.append((line["account"], line["update"]))
                shapes.update(line["update"])
                self.told.append(line.get("for"))
            elif "progress" in line:
                self.progress[line["id"]].append(list(line["progress"].values()))
            elif isinstance(line.get("id"), int) and line["id"] in self.answers:
                self.answers.pop(line["id"]).set_result(line)
            else:
                self.odd.append(line)

    def write(self, text):
        self.process.stdin.write(text.encode() + b"\n")

    async def ask(self, method, good=True, /, account=None, dc=None, progress=None, **params):
        self.number += 1
        self.answers[self.number] = answer = asyncio.get_running_loop().create_future()
        self.write(json.dumps({"id": self.number, "account": account or self.account, "method": method, "params": params, **({} if dc is None else {"dc": dc}), **({} if progress is None else {"progress": progress})}))
        answer = await asyncio.wait_for(answer, 60)
        if good and not answer["ok"]:
            raise Wrong(f"{method} {params}: {answer}")
        if answer["ok"]:
            shapes.answer(method, answer["result"])
        return answer["result"] if good else answer

    async def login(self, world, person):
        state = await self.ask("login", phone_number="+" + person.phone)
        state = await self.ask("login", login=state["login"], code=world.codes[person.phone][0])
        has(state, {"state": "ready", "user": {"id": person.id}}, "login")

    async def until(self, true, what):
        for _ in range(400):
            if true():
                return
            await asyncio.sleep(0.02)
        raise Wrong(what)

    async def end(self, limit=3):
        began = time.time()
        self.process.stdin.close()
        code = await asyncio.wait_for(self.process.wait(), 10)
        said = (await self.process.stderr.read()).decode()
        same((code, "panicked" in said), (0, False), said[-800:])
        await self.reader
        assert time.time() - began < limit, f"the end took {time.time() - began:.1f}s"


async def piped(name):
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    world = World(1)
    [world.add(p) for p in (a, b, c)]
    room, news = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    a.rooms |= {501, 502}
    b.rooms |= {501}
    await world.start()
    program = Program(name, world)
    os.rename(program.folder + "/.env", program.folder + "/console.txt")
    solo = await Piped(name).start()
    await solo.login(world, a)
    await solo.ask("sendMessage", chat_id="@ben_b", text="start")
    world.sent.clear()
    return world, program, solo, a, b, room, news


async def wakes(process, seconds=4):
    def count():
        with open(f"/proc/{process.pid}/status") as status:
            return int(re.search(r"^voluntary_ctxt_switches:\s*(\d+)", status.read(), re.M)[1])
    before = count()
    await asyncio.sleep(seconds)
    return (count() - before) / seconds


@test
async def rests_when_quiet():
    world, program, solo, a, b, room, news = await piped("rests_when_quiet")
    links = lambda: len(world.conns)
    await solo.until(lambda: links() == 2, "the connections of the account")
    with open(f"{solo.home}/a.bin", "wb") as file:
        file.write(os.urandom(2 << 20))
    await solo.ask("sendDocument", chat_id=1002, document=f"file://{solo.home}/a.bin")
    same(links(), 6, "connections after a file")
    with_files = await wakes(solo.process)
    began = time.time()
    while links() > 2 and time.time() - began < 12:
        await asyncio.sleep(0.1)
    same(links(), 2, "connections after a pause")
    quiet = await wakes(solo.process)
    print(f"      wakes up {with_files:.0f} times per second with file connections and {quiet:.0f} times without")
    data = os.urandom(3 << 20)
    world.say(b, a, "", media=telegram.Shown(world.keep("document", data, 3, "", [])))
    await asyncio.sleep(0.3)
    file = (await solo.ask("getChatHistory", chat_id=1002, limit=1))["messages"][0]["document"]["file_id"]
    world.late_answers["auth.exportAuthorization"] = 1.5
    load = asyncio.create_task(solo.ask("downloadFile", False, file_id=file, path="b.bin", progress=True))
    await solo.until(lambda: links() > 2, "the file connections begin")
    await asyncio.sleep(0.2)
    same(await solo.ask("cancelTransfer", id=solo.number), True)
    has(await load, {"ok": False})
    began = time.time()
    while links() > 2 and time.time() - began < 10:
        await asyncio.sleep(0.1)
    same(links(), 2, "connections after a cancelled transfer")
    world.late_answers.clear()
    await solo.ask("downloadFile", file_id=file, path="b.bin")
    with open(f"{solo.home}/b.bin", "rb") as loaded:
        same(loaded.read() == data, True, "the same file afterwards")
    assert with_files < 30 and quiet < 12, (with_files, quiet)
    return world, None


@test
async def skipped_when_it_says_so():
    world, program, solo, a, b, room, news = await piped("skipped_when_it_says_so")
    texts = lambda: [u["message"]["text"] for _, u in solo.updates]
    world.say(b, a, "old")
    await asyncio.sleep(0.3)
    for tries in (0, 3):
        solo.updates.clear()
        before = world.calls["updates.getState"]
        world.refuse["updates.getState"] = [500, "RPC_CALL_FAIL", tries]
        same(await solo.ask("receiveUpdates", allowed_updates=["message"], skip_waiting=True), True)
        same(world.calls["updates.getState"] - before, tries + 1, "questions for the position")
        world.say(b, a, f"new {tries}")
        world.post(room, b, f"room {tries}")
        await solo.until(lambda: len(solo.updates) >= 2, "the new messages are missing")
        await asyncio.sleep(0.3)
        same(sorted(texts()), [f"new {tries}", f"room {tries}"])
    return world, None


@test
async def skipped_on_the_way():
    world, counter, folder, a, b, c, (bot,), room, news = robots("skipped_on_the_way")
    await world.start()
    solo = await Piped("skipped_on_the_way").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    world.rtt = 0.3
    for number in range(3):
        asked = world.calls["updates.getDifference"]
        world.drop_all()
        await until(lambda: world.calls["updates.getDifference"] > asked, "no question for missed updates", 10)
        solo.updates.clear()
        same(await solo.ask("receiveUpdates", allowed_updates=["message", "my_chat_member"], skip_waiting=True), True)
        fresh = world.add(Room(600 + number, "New room"))
        counter.seat(fresh, bot, a, "channelParticipantAdmin")
        world.say(b, bot, f"hello {number}")
        await until(lambda: {kind for _, u in solo.updates for kind in u} >= {"message", "my_chat_member"}, "an update is missing", 6)
    same(world.calls["empty date"], 0, "questions without a date")
    asked = world.calls["updates.getState"]
    world.refuse["updates.getDifference"] = [400, "DATE_EMPTY", 1]
    world.drop_all()
    await until(lambda: world.calls["updates.getState"] > asked, "the program does not begin anew", 6)
    await asyncio.sleep(2 * world.rtt)
    world.say(b, bot, "the end")
    await until(lambda: any(u.get("message", {}).get("text") == "the end" for _, u in solo.updates), "the last message is missing", 6)
    return world, None


@test
async def bot_far_behind():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bot_far_behind")
    world.is_strict = True
    await world.start()
    solo = await Piped("bot_far_behind").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    await solo.login(world, b)
    world.post(room, a, "known")
    for person in (bot, b):
        same(await solo.ask("receiveUpdates", account=person.id, allowed_updates=["message"]), True)
    texts = lambda person: [u["message"]["text"] for to, u in solo.updates if to == person.id]
    await until(lambda: "known" in texts(bot) and "known" in texts(b), "the first message is missing")
    await solo.end()
    said = [f"command {n}" for n in range(250)]
    for text in said:
        world.post(room, a, text)
    solo = await Piped("bot_far_behind").start()
    solo.updates.clear()
    for person in (bot, b):
        same(await solo.ask("receiveUpdates", account=person.id, allowed_updates=["message"]), True)
    await until(lambda: len(texts(bot)) >= len(said), "the bot has skipped messages")
    same(texts(bot), said)
    same(world.limits, {(True, 100_000), (False, 100)})
    return world, None


def in_order(solo, person, *kinds):
    out = []
    for to, update in solo.updates:
        for kind in kinds:
            if to == person.id and kind in update:
                out.append((kind, update[kind].get("text", update[kind].get("media_type"))))
    return out


@test
async def edited_at_once():
    world, counter, folder, a, b, c, (bot,), room, news = robots("edited_at_once")
    d, e = (world.add(Person(1004 + n, f"1555000100{4 + n}", name=name)) for n, name in enumerate(("Dan", "Eve")))
    world.gives_current, world.hidden = True, lambda person, update: person.token and update.get("message", {}).get("message", "").startswith("talk")
    await world.start()
    solo = await Piped("edited_at_once").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    same(await solo.ask("receiveUpdates", allowed_updates=["message", "edited_message"]), True)
    world.post(room, b, "known")
    await until(lambda: in_order(solo, bot, "message"), "the first message is missing")
    seen = lambda: in_order(solo, bot, "message", "edited_message")
    world.rtt, waits = 0.1, []
    for n in range(4):
        solo.updates.clear()
        [world.post(room, b, f"talk {i}") for i in range(2)]
        number, _ = world.post(room, b, f"/start {n}")
        began = time.time()
        while time.time() < began + 0.15:
            await asyncio.sleep(0.01)
            waits += [time.time() - began] * (len(waits) == n and bool(seen()))
        world.edit(room, number, f"changed {n}")
        waits += [9] * (len(waits) == n)
        await until(lambda: len(seen()) >= 2, f"only {seen()}", 5)
        await asyncio.sleep(1)
        same(seen(), [("message", f"/start {n}"), ("edited_message", f"changed {n}")])
    assert max(waits[1:]) < 0.15, f"a command waits although nothing is missing: {waits}"
    solo.updates.clear()
    world.post(room, b, "/lost", quiet=True)
    world.post(room, b, "/next")
    await until(lambda: len(seen()) >= 2, "a lost message is not fetched", 5)
    world.post(room, b, "/lost too", quiet=True)
    world.post(room, b, "/last")
    await until(lambda: len(seen()) >= 4, "the second lost message is not fetched", 5)
    same((sorted(seen()[:2]), seen()[2:]), ([("message", "/lost"), ("message", "/next")], [("message", "/lost too"), ("message", "/last")]))
    world.only_named = True
    for person, short in ((d, True), (e, False)):
        solo.updates.clear()
        if short:
            number = world.say(person, bot, "/start me", short=True)
        else:
            [(_, m, update)] = [one for one in world.private(person, bot, "/start me") if one[0] is bot]
            number = m["id"]
            world.push(bot, {**world.wrap(bot, [update]), "users": []})
        m = {"_": "message", "id": number, "peer_id": {"_": "peerUser", "user_id": person.id}, "from_id": {"_": "peerUser", "user_id": person.id}, "date": int(world.time()), "edit_date": int(world.time()), "message": "changed"}
        world.push(bot, world.wrap(bot, [world.record(bot, {"_": "updateEditMessage", "message": m})], [person, bot]))
        await until(lambda: len(seen()) >= 2, f"only {seen()}", 5)
        await asyncio.sleep(0.5)
        same(seen(), [("message", "/start me"), ("edited_message", "changed")])
    return world, None


@test
async def unreadable_objects():
    world, counter, folder, a, b, c, (bot,), room, news = robots("unreadable_objects")
    await world.start()
    solo = await Piped("unreadable_objects").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    await solo.login(world, a)
    listen = lambda: asyncio.gather(*(solo.ask("receiveUpdates", account=person.id, allowed_updates=["message"]) for person in (a, bot)))
    await listen()
    new = lambda: {"_": "unknown object", "data": struct.pack("<iq", 5, 77) + b"\x05words\0\0"}
    ends = {"media": {"media": new()}, "last": {"media": new(), "views": 5, "forwards": 1}, "entity": {"entities": [{"_": "messageEntityBold", "offset": 0, "length": 2}, new(), {"_": "messageEntityItalic", "offset": 2, "length": 1}]}, "sender": {"fwd_from": new()}}
    for n, (name, more) in enumerate(ends.items()):
        for place in ("group", "private"):
            solo.updates.clear()
            send = (lambda text, **more: world.post(room, b, text, **more)) if place == "group" else (lambda text, **more: [world.say(b, person, text, **more) for person in (a, bot)])
            send(f"{name} odd", **more)
            [send(f"{name} {i}") for i in range(3)]
            wanted = [f"{name} {i}" for i in range(3)]
            for person in (a, bot):
                await until(lambda: [text for _, text in in_order(solo, person, "message") if text != "unsupported" and text != f"{name} odd"] == wanted, f"{place}, {name}, {person.name}: {in_order(solo, person, 'message')}", 10)
                odd = [u["message"] for to, u in solo.updates if to == person.id and u["message"].get("media_type") == "unsupported" or to == person.id and u["message"].get("text") == f"{name} odd"]
                if name != "sender":
                    same(len(odd), 1, f"{place}, {name}, {person.name}")
                    same(odd[0].get("caption", odd[0].get("text")), f"{name} odd")
                if name == "entity":
                    same([e["type"] for e in odd[0]["entities"]], ["bold", "italic"])
    for number, (trouble, wanted) in enumerate((({}, ["first odd", *(f"first {n}" for n in range(3))]), ({"channels.getFullChannel": [420, "FLOOD_WAIT_4", 2]}, [f"first {n}" for n in range(3)]))):
        solo.updates.clear()
        fresh = world.add(Room(510 + number, f"Fresh {number}"))
        a.rooms.add(fresh.id), bot.rooms.add(fresh.id)
        world.refuse.update(trouble)
        world.late_answers = {"channels.getFullChannel": 0.4}
        world.post(fresh, b, "first odd", media=new())
        for n in range(3):
            await asyncio.sleep(0.05)
            world.post(fresh, b, f"first {n}")
        for person in (a, bot):
            texts = lambda: [u["message"].get("text", u["message"].get("caption")) for to, u in solo.updates if to == person.id]
            await until(lambda: len(texts()) >= len(wanted), f"new group, {person.name}: {texts()}", 5)
            await asyncio.sleep(0.6 if not trouble or person is a else 5)
            same(texts(), wanted, f"new group {number}, {person.name}")
    world.late_answers = {}
    await solo.end()
    solo = await Piped("unreadable_objects").start()
    await listen()
    for n in range(3):
        world.post(room, b, f"after {n}")
    for person in (a, bot):
        await until(lambda: [text for _, text in in_order(solo, person, "message")][-3:] == [f"after {n}" for n in range(3)], f"after a restart {in_order(solo, person, 'message')}", 10)
    history = (await solo.ask("getChatHistory", account=a.id, chat_id=-1000000000501, limit=50))["messages"]
    kinds = [m.get("text", m.get("media_type")) for m in history]
    same((kinds.count("unsupported"), sum(str(k).startswith("after") for k in kinds)), (2, 3), kinds)
    return world, None


@test
async def many_replies():
    world, counter, folder, a, b, c, (bot,), room, news = robots("many_replies")
    await world.start()
    old = [world.post(room, b, f"old {n}")[0] for n in range(60)]
    solo = await Piped("many_replies").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    world.rtt = 0.16
    answer = lambda n, text: world.post(room, b, text, reply_to={"_": "messageReplyHeader", "reply_to_msg_id": n})
    took = []
    asked = lambda: world.calls["channels.getMessages"]
    ping, about = ["command", ["ping"], ["/"]], ["there", "reply_to_message.text"]
    for number, (rule, wanted) in enumerate(((ping, 0), (["and", ping, about], 0), (["or", ping, ["in", "reply_to_message.text", "old 7"]], 60))):
        solo.updates.clear()
        before = asked()
        await solo.ask("receiveUpdates", handlers=[{"id": 1, "kinds": ["message"], "filter": rule}])
        [answer(n, f"talk {n}") for n in old]
        answer(old[5], "/ping")
        began = time.time()
        await until(lambda: any(text == "/ping" for _, text in in_order(solo, bot, "message")), "no answer", 15)
        took.append((time.time() - began, asked() - before))
        found = [u["message"] for _, u in solo.updates]
        same([m["text"] for m in found], [f"talk {old[7]}", "/ping"] if wanted else ["/ping"])
        if number:
            same(found[-1]["reply_to_message"]["text"], "old 5")
    print("      /ping after " + ", ".join(f"{seconds:.2f} s with {count} requests" for seconds, count in took))
    assert max(seconds for seconds, _ in took) < 1.5 and max(count for _, count in took) <= 3 and took[0][1] <= 1, took
    solo.updates.clear()
    before = asked()
    same(await solo.ask("receiveUpdates", allowed_updates=["message"]), True)
    [answer(n, f"again {n}") for n in old]
    await until(lambda: len(in_order(solo, bot, "message")) == 60, "answers are missing", 10)
    same([(u["message"]["text"], u["message"]["reply_to_message"]["text"]) for _, u in solo.updates], [(f"again {n}", f"old {i}") for i, n in enumerate(old)])
    assert asked() - before <= 3, asked() - before
    return world, None


@test
async def too_long_is_told():
    world, counter, folder, a, b, c, (bot,), room, news = robots("too_long_is_told")
    world.newest = 20
    await world.start()
    solo = await Piped("too_long_is_told").start()
    has(await solo.ask("login", bot_token=bot.token), {"state": "ready"})
    await solo.login(world, a)
    listen = lambda: asyncio.gather(*(solo.ask("receiveUpdates", account=person.id, allowed_updates=["message", "updates_missed"]) for person in (a, bot)))
    await listen()
    first, _ = world.post(room, b, "known")
    for person in (a, bot):
        await until(lambda: in_order(solo, person, "message"), "the first message is missing")
    for way in ("running", "restarted"):
        for person in (a, bot):
            if way == "restarted":
                await asyncio.sleep(1.1)
                await solo.end()
                await asyncio.sleep(1.1)
            solo.updates.clear()
            ids = [world.post(room, b, f"{way} {n}", quiet=True)[0] for n in range(150)]
            world.room_too_long = True
            if way == "restarted":
                solo = await Piped("too_long_is_told").start()
                await listen()
            else:
                world.push(person, world.wrap(person, [{"_": "updateChannelTooLong", "channel_id": 501, "pts": room.pts}]))
            await until(lambda: len(in_order(solo, person, "message")) >= 20 or way == "restarted" and in_order(solo, bot, "message"), f"{way}, {person.name}: {in_order(solo, person, 'message', 'updates_missed')}", 10)
            await asyncio.sleep(0.5)
            told = [(to, u["updates_missed"]) for to, u in solo.updates if "updates_missed" in u]
            same(len(told), 1, way)
            to, told = told[0]
            same([u["message"]["message_id"] for who, u in solo.updates if who == to and "message" in u], ids[-20:], f"{way}, {person.name}")
            same((told["chat"]["id"], told["before_message_id"]), (-1000000000501, ids[-20]))
            same(told["after_message_id"], ids[0] - 1, f"{way}: the last message before the gap")
            for other in (a, bot):
                world.push(other, world.wrap(other, [{"_": "updateChannelTooLong", "channel_id": 501, "pts": room.pts}]))
            await asyncio.sleep(0.8)
    return world, None


@test
async def unusual_counting():
    world, counter, folder, a, b, c, (bot,), room, news = robots("unusual_counting")
    await world.start()
    for n in range(5):
        world.post(room, b, f"long ago {n}")
    await asyncio.sleep(1.1)
    solo = await Piped("unusual_counting").start()
    await solo.login(world, a)
    same(await solo.ask("receiveUpdates", allowed_updates=["message", "user_status"]), True)
    await asyncio.sleep(1.1)
    texts = lambda: [text for _, text in in_order(solo, a, "message")]
    for n in range(3):
        world.post(room, b, f"waiting {n}", quiet=True)
    world.push(a, world.wrap(a, [{"_": "updateChannelTooLong", "channel_id": 501}], [], [room]))
    await until(lambda: texts() == [f"waiting {n}" for n in range(3)], f"a group not seen yet: {texts()}", 5)
    world.post(room, b, "then")
    await until(lambda: texts()[3:] == ["then"], texts(), 5)
    solo.updates.clear()
    asked = world.calls["updates.getState"]
    a.pts, a.log = 5000, []
    world.push(a, {"_": "updateShort", "update": {"_": "updatePtsChanged"}, "date": int(world.time())})
    world.say(b, a, "counted anew")
    await until(lambda: texts() == ["counted anew"] and world.calls["updates.getState"] > asked, f"after updatePtsChanged {texts()}", 5)
    world.say(b, a, "and on")
    await until(lambda: texts() == ["counted anew", "and on"], texts(), 5)
    online = {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOffline", "was_online": 5}}
    count = lambda number: world.push(a, {**world.wrap(a, [online]), "seq": number})
    await asyncio.sleep(0.5)
    solo.updates.clear()
    [count(n) for n in (1, 2, 3)]
    await asyncio.sleep(0.6)
    asked = world.calls["updates.getDifference"]
    count(5), count(4)
    await asyncio.sleep(0.6)
    same(world.calls["updates.getDifference"], asked, "nothing is missing, only the order was wrong")
    world.private(b, a, "never pushed")
    count(7)
    await until(lambda: texts() == ["never pushed"], "a gap in seq is not noticed", 3)
    asked = world.calls["updates.getDifference"]
    for n in range(9, 29, 2):
        count(n)
        await asyncio.sleep(0.2)
    assert world.calls["updates.getDifference"] - asked <= 1, "too many questions"
    return world, None


@test
async def watched_chats():
    world, counter, folder, a, b, c, (bot,), room, news = robots("watched_chats")
    world.look_again = 1
    rooms = [world.add(Room(610 + n, f"Room {n}")) for n in range(11)]
    a.rooms |= {one.id for one in rooms}
    await world.start()
    [world.post(room, b, f"before {n}", quiet=True) for n in range(3)]
    [world.post(one, b, "old", quiet=True) for one in rooms]
    await asyncio.sleep(1.1)
    solo = await Piped("watched_chats").start()
    await solo.login(world, a)
    same(await solo.ask("receiveUpdates", allowed_updates=["message"]), True)
    texts = lambda: [text for _, text in in_order(solo, a, "message")]
    same(await solo.ask("watchChat", chat_id=-1000000000501, seconds=6), True)
    began = time.time()
    await asyncio.sleep(1)
    for n in range(3):
        world.post(room, b, f"silent {n}", quiet=True)
        await until(lambda: f"silent {n}" in texts(), f"not found: {texts()}", 4)
    same(texts(), [f"silent {n}" for n in range(3)])
    await asyncio.sleep(max(0, began + 7 - time.time()))
    asked = world.calls["updates.getChannelDifference"]
    await asyncio.sleep(2)
    same(world.calls["updates.getChannelDifference"], asked, "it is over")
    for one in rooms[:10]:
        same(await solo.ask("watchChat", chat_id=-1000000000000 - one.id), True)
    has(await solo.ask("watchChat", False, chat_id=-1000000000000 - rooms[10].id), {"error_code": 400})
    same(await solo.ask("watchChat", chat_id=-1000000000000 - rooms[0].id, seconds=0), True)
    same(await solo.ask("watchChat", chat_id=-1000000000000 - rooms[10].id), True)
    for more in ({"chat_id": 1002}, {"chat_id": -1000000000501, "seconds": -1}, {"chat_id": -1000000000501, "seconds": 90000}):
        has(await solo.ask("watchChat", False, **more), {"error_code": 400})
    return world, None


def video_chat(number=55, **more):
    return {"_": "groupCall", "id": 2 ** number, "access_hash": 9, "participants_count": 2, "unmuted_video_limit": 1, "version": 1, **more}


def call_of(number=55):
    return {"_": "inputGroupCall", "id": 2 ** number, "access_hash": 9}


def present(user=1002, **more):
    return {"_": "groupCallParticipant", "peer": {"_": "peerUser", "user_id": user}, "date": 100, "source": user, **more}


def came(*who, number=55):
    return {"_": "updateGroupCallParticipants", "call": call_of(number), "participants": list(who), "version": 2}


def spoken(id, words, by=BEN_HERE, number=55, entities=(), **more):
    return {"_": "updateGroupCallMessage", "call": call_of(number), "message": {"_": "groupCallMessage", "id": id, "from_id": by, "date": 100 + id, "message": {"_": "textWithEntities", "text": words, "entities": list(entities)}, **more}}


@test
async def video_chat_messages():
    world, program, solo, a, b, room, news = await piped("video_chat_messages")
    here = {"_": "peerChannel", "channel_id": 501}
    same(await solo.ask("receiveUpdates", allowed_updates=["video_chat", "video_chat_message", "deleted_video_chat_messages"]), True)
    seen = lambda kind: [u[kind] for _, u in solo.updates if kind in u]
    said = lambda: seen("video_chat_message")
    world.tell(a, spoken(1, "who is this?"))
    await until(lambda: said(), "no message")
    has(said()[0], {"message_id": 1, "video_chat_id": str(2 ** 55), "chat": None, "from": {"id": 1002, "first_name": "Ben"}, "date": 101, "text": "who is this?", "entities": None, "is_from_admin": False, "outgoing": False, "paid_star_count": None})
    world.tell(a, {"_": "updateGroupCall", "peer": here, "call": video_chat(messages_enabled=True, send_paid_messages_stars=3)})
    await until(lambda: seen("video_chat"), "no video chat")
    has(seen("video_chat")[0], {"are_messages_allowed": True, "paid_message_star_count": 3})
    bold = {"_": "messageEntityBold", "offset": 0, "length": 3}
    world.tell(a, spoken(2, "now here", {"_": "peerChannel", "channel_id": 502}, entities=[bold], from_admin=True, paid_message_stars=50))
    world.tell(a, spoken(3, "", {"_": "peerUser", "user_id": 1001}, paid_message_stars=7))
    await until(lambda: len(said()) >= 3, "no second message")
    await asyncio.sleep(0.2)
    same(len(said()), 3, "each once")
    has(said()[1], {"chat": {"id": TEAM, "title": "Team"}, "from": None, "sender_chat": {"id": NEWS}, "entities": [{"type": "bold", "offset": 0, "length": 3}], "is_from_admin": True, "paid_star_count": 50})
    has(said()[2], {"text": "", "outgoing": True, "paid_star_count": 7})
    world.tell(a, {"_": "updateDeleteGroupCallMessages", "call": call_of(), "messages": [1, 2]})
    await until(lambda: seen("deleted_video_chat_messages"), "nothing was deleted")
    has(seen("deleted_video_chat_messages")[0], {"message_ids": [1, 2], "video_chat_id": str(2 ** 55), "chat": {"id": TEAM}})

    asked, answers = [], []

    def ready(person, q):
        asked.append(q)
        now = answers.pop(0) if answers else []
        if isinstance(now, str):
            raise telegram.Refusal(400, now)
        return world.wrap(person, now(q) if callable(now) else now, chats=[room])
    names = ["phone.sendGroupCallMessage", "phone.deleteGroupCallMessages", "phone.deleteGroupCallParticipantMessages", "phone.toggleGroupCallSettings"]
    world.ready = {name: ready for name in names}
    looked = lambda: world.calls["channels.getFullChannel"]
    before = looked()
    told = lambda q: [{"_": "updateMessageID", "id": 9, "random_id": q["random_id"]}]
    answers.append(told)
    has(await solo.ask("sendVideoChatMessage", chat_id=TEAM, text="<b>hi</b> all", parse_mode="HTML"), {"message_id": 9, "chat": {"id": TEAM}, "video_chat_id": str(2 ** 55), "from": {"id": 1001}, "text": "hi all", "entities": [{"type": "bold", "offset": 0, "length": 2}], "outgoing": True})
    has(asked[-1], {"call": call_of(), "message": {"text": "hi all"}, "allow_paid_stars": None, "send_as": None})
    answers.append(lambda q: [spoken(10, "as the channel", {"_": "peerChannel", "channel_id": 502}, from_admin=True)])
    has(await solo.ask("sendVideoChatMessage", chat_id="@team_room", text="as the channel", sender_chat_id=NEWS), {"message_id": 10, "sender_chat": {"id": NEWS}, "is_from_admin": True, "date": 110})
    has(asked[-1]["send_as"], {"channel_id": 502})
    same(await solo.ask("deleteVideoChatMessages", chat_id=TEAM, message_ids=[9, 10], report_spam=True), True)
    has(asked[-1], {"call": call_of(), "messages": [9, 10], "report_spam": True})
    same(await solo.ask("deleteAllVideoChatMessages", chat_id=TEAM, user_id="@ben_b"), True)
    has(asked[-1], {"participant": {"user_id": 1002}, "report_spam": None})
    same(await solo.ask("deleteAllVideoChatMessages", chat_id=TEAM, user_id=NEWS), True)
    has(asked[-1], {"participant": {"channel_id": 502}})
    answers.append("GROUPCALL_NOT_MODIFIED")
    same(await solo.ask("setVideoChatSettings", chat_id=TEAM, allow_messages=False, mute_new_members=True), True)
    has(asked[-1], {"messages_enabled": False, "send_paid_messages_stars": None, "join_muted": True, "reset_invite_hash": None})
    has(await solo.ask("setVideoChatSettings", False, chat_id=TEAM), {"error_code": 400, "description": "Bad Request: no setting was given."})
    same(looked(), before, "the video chat is known, so it is not asked for")
    count = len(asked)
    world.office.look["full", 501] = {"call": call_of(56)}
    answers.extend(["GROUPCALL_INVALID", told])
    has(await solo.ask("sendVideoChatMessage", chat_id=TEAM, text="the next one"), {"message_id": 9, "video_chat_id": str(2 ** 56), "chat": {"id": TEAM}})
    same(([q["call"]["id"] for q in asked[count:]], looked() - before), ([2 ** 55, 2 ** 56], 1))
    answers.append("GROUPCALL_JOIN_MISSING")
    before = looked()
    has(await solo.ask("sendVideoChatMessage", False, chat_id=TEAM, text="from outside"), {"error_code": 400, "description": "Bad Request: this account has to be in the video chat to do that."})
    same(looked(), before, "nothing is looked up for that")
    answers.append("GROUPCALL_FORBIDDEN")
    has(await solo.ask("sendVideoChatMessage", False, chat_id=TEAM, text="no"), {"error_code": 400, "description": "Bad Request: GROUPCALL_FORBIDDEN"})
    world.tell(a, {"_": "updateGroupCall", "peer": here, "call": {"_": "groupCallDiscarded", "id": 2 ** 56, "access_hash": 9, "duration": 60}})
    await until(lambda: len(seen("video_chat")) >= 2, "not over")
    world.office.look["full", 501] = {}
    has(await solo.ask("sendVideoChatMessage", False, chat_id=TEAM, text="too late"), {"error_code": 400, "description": "Bad Request: the chat has no video chat."})
    world.tell(a, {"_": "updateGroupCall", "live_story": True, "peer": here, "call": video_chat(57)}, spoken(4, "on the story", number=57))
    await until(lambda: len(said()) >= 4, "no message on a story")
    has(said()[3], {"chat": {"id": TEAM}, "video_chat_id": str(2 ** 57)})
    has(await solo.ask("sendVideoChatMessage", False, chat_id=TEAM, text="not there"), {"error_code": 400, "description": "Bad Request: the chat has no video chat."})
    await solo.end()
    return world, program


@test
async def unknown_video_chats():
    world, program, solo, a, b, room, news = await piped("unknown_video_chats")
    rooms = [world.add(Room(620 + n, f"Room {n}")) for n in range(5)]
    a.rooms |= {one.id for one in rooms}
    [world.post(one, b, "old", quiet=True) for one in rooms]
    for n, more in {1: {}, 2: {}, 3: {}, 4: {"call_not_empty": None}}.items():
        rooms[n].more = {"call_active": True, "call_not_empty": True, **more}
        world.office.look["full", 620 + n] = {"call": call_of(40 + n)}
    kinds = ["video_chat", "video_chat_message", "deleted_video_chat_messages"]
    same(await solo.ask("receiveUpdates", allowed_updates=kinds), True)
    seen = lambda: [(kind, u[kind]) for _, u in solo.updates for kind in kinds if kind in u]
    asked = lambda: (world.calls["messages.getDialogs"], world.calls["channels.getFullChannel"])
    place = lambda n: {"chat": {"id": -BASE - 620 - n, "title": f"Room {n}"}, "video_chat_id": str(2 ** (40 + n))}
    before = asked()
    world.tell(a, spoken(1, "first", number=42), spoken(2, "second", number=42))
    world.tell(a, {"_": "updateDeleteGroupCallMessages", "call": call_of(42), "messages": [1]}, spoken(3, "third", number=42))
    await until(lambda: len(seen()) >= 4, "no messages")
    same([(kind, body.get("text")) for kind, body in seen()], [("video_chat_message", "first"), ("video_chat_message", "second"), ("deleted_video_chat_messages", None), ("video_chat_message", "third")])
    [has(body, place(2)) for _, body in seen()]
    same(asked()[0] - before[0], 1, "one look at the list of chats")
    assert asked()[1] - before[1] <= 3, "only chats with a video chat are asked"
    world.ready = {"phone.sendGroupCallMessage": lambda person, q: world.wrap(person, [{"_": "updateMessageID", "id": 9, "random_id": q["random_id"]}])}
    has(await solo.ask("sendVideoChatMessage", chat_id=-BASE - 622, text="an answer"), {"message_id": 9, **place(2)})

    before = asked()
    world.tell(a, spoken(4, "fourth", number=42))
    await until(lambda: len(seen()) >= 5, "no fourth message")
    has(seen()[4][1], {"text": "fourth", **place(2)})
    same(asked(), before, "it is known now")
    world.tell(a, spoken(5, "quiet room", number=44), spoken(6, "other room", number=43))
    await until(lambda: len(seen()) >= 7, "no message of the other rooms")
    [has(next(body for _, body in seen() if body.get("text") == text), place(n)) for text, n in (("quiet room", 4), ("other room", 3))]

    world.tell(a, spoken(7, "from nowhere", number=50))
    await until(lambda: len(seen()) >= 8, "a message without a chat is lost")
    has(seen()[7][1], {"text": "from nowhere", "chat": None, "video_chat_id": str(2 ** 50)})
    before, began = asked(), time.time()
    [world.tell(a, spoken(8, f"again {n}", number=50 + n)) for n in range(3)]
    await until(lambda: len(seen()) >= 11, "no more messages")
    assert time.time() - began < 0.5, "it is not sought again at once"
    same(asked(), before)
    await asyncio.sleep(3.2)
    rooms[0].more = {"call_active": True, "call_not_empty": True}
    world.office.look["full", 620] = {"call": call_of(50)}
    world.tell(a, spoken(9, "found later", number=50))
    await until(lambda: len(seen()) >= 12, "not found later")
    has(seen()[11][1], {"chat": {"id": -BASE - 620}})

    await asyncio.sleep(2.2)
    world.office.look["full", 621] = {"call": call_of(45)}
    kinds.append("video_chat_member")
    same(await solo.ask("receiveUpdates", allowed_updates=kinds), True)
    before = asked()
    world.tell(a, came(present(just_joined=True, muted=True), present(1003, muted=True, can_self_unmute=True), number=45))
    world.tell(a, came({**present(left=True), "peer": {"_": "peerChannel", "channel_id": 502}}, number=45), spoken(20, "after them", number=45))
    await until(lambda: len(seen()) >= 16, "nobody came")
    same([(kind, body.get("status")) for kind, body in seen()[12:]], [("video_chat_member", "joined"), ("video_chat_member", "changed"), ("video_chat_member", "left"), ("video_chat_message", None)])
    [has(body, {"chat": {"id": -BASE - 621, "title": "Room 1"}, "video_chat_id": str(2 ** 45)}) for _, body in seen()[12:]]
    has(seen()[12][1], {"user": {"id": 1002, "first_name": "Ben"}, "sender_chat": None, "is_muted": True, "is_just_joined": True, "is_left": False, "date": 100})
    has(seen()[13][1], {"can_self_unmute": True, "is_me": False})
    has(seen()[14][1], {"user": None, "sender_chat": {"id": NEWS}, "is_left": True})
    assert asked()[0] - before[0] <= 2 and asked()[1] - before[1] <= 5, "one search for all of them, and no chat twice"

    await asyncio.sleep(2.2)
    world.late_answers, began = {"messages.getDialogs": 4}, time.time()
    world.tell(a, spoken(10, "Telegram is slow", number=51))
    await asyncio.sleep(0.3)
    world.tell(a, {"_": "updateGroupCall", "peer": {"_": "peerChannel", "channel_id": 501}, "call": video_chat(51)}, spoken(11, "started now", number=51))
    await until(lambda: len(seen()) >= 19, "messages wait for ever")
    assert 1.5 < time.time() - began < 3.5, "at most 2 seconds"
    same([(kind, body["chat"]["id"], body.get("text")) for kind, body in seen()[16:]], [("video_chat_message", TEAM, "Telegram is slow"), ("video_chat", TEAM, None), ("video_chat_message", TEAM, "started now")])
    same(len(seen()), 19, "each once")

    world.late_answers = {}
    world.tell(a, {"_": "updateGroupCall", "peer": {"_": "peerChannel", "channel_id": 501}, "call": {"_": "groupCallDiscarded", "id": 2 ** 51, "access_hash": 9, "duration": 60}})
    await until(lambda: len(seen()) >= 20, "it is not over")
    await solo.end()
    solo = await Piped("unknown_video_chats", account=a.id).start()
    same(await solo.ask("receiveUpdates", allowed_updates=kinds), True)
    await asyncio.sleep(1.5)
    before = asked()
    world.tell(a, spoken(12, "after the restart", number=42), came(present(just_joined=True), number=45))
    await until(lambda: len(seen()) >= 2, "nothing after the restart")
    [has(body, wanted) for (_, body), wanted in zip(seen(), (place(2), {"chat": {"id": -BASE - 621}, "status": "joined"}))]
    same(asked(), before, "the video chats are still known")
    await solo.end()
    return world, program


@test
async def own_changes():
    world, program, me, office = await club("own_changes")
    await program.change(CACHE_SECONDS=600)
    count = lambda name: world.calls[name]
    full, sets = "channels.getFullChannel", "messages.getStickerSet"
    title = lambda: me("getStickerSet", name="frogs")
    office.sets["frogs"] = {"id": 60, "name": "frogs", "title": "Frogs", "files": []}
    has(await title(), {"title": "Frogs"})
    office.lag = 0.5
    same(await me("setStickerSetTitle", name="frogs", title="New"), True)
    has(await title(), {"title": "Frogs"}, "Telegram still gives the old one")
    await asyncio.sleep(0.6)
    has(await title(), {"title": "New"}, "the old one is not kept")
    await asyncio.sleep(0.6)
    before = count(sets)
    [has(await title(), {"title": "New"}) for _ in range(5)]
    same(count(sets) - before, 1, "kept again")

    world.late_answers = {full: 0.5}
    before = count(full)
    early = asyncio.create_task(me("getChat", chat_id=TEAM))
    await until(lambda: count(full) > before, "not asked")
    same(await me("setChatDescription", chat_id=TEAM, description="fresh"), True)
    late = await me("getChat", chat_id=TEAM)
    same(["description" in await early, late.get("description"), count(full) - before], [False, "fresh", 2], "a question from before the change is not shared")
    world.late_answers = {}
    await asyncio.sleep(1.1)

    usual, until_when = office.answer, time.time() + 0.5
    office.about[501] = "theirs"

    def lagging(session, person, q):
        found = usual(session, person, q)
        if q["_"] == full and time.time() < until_when:
            found["full_chat"]["about"] = "old"
        return found
    office.answer = lagging
    world.tell(world.people[1001], {"_": "updateChannel", "channel_id": 501})
    await asyncio.sleep(0.2)
    before = count(full)
    same([(await me("getChat", chat_id=TEAM))["description"] for _ in range(4)], ["old"] * 4, "somebody else has changed it, and Telegram still gives the old one")
    same(count(full) - before, 1, "and is not asked every time")
    await asyncio.sleep(0.5)
    same([(await me("getChat", chat_id=TEAM))["description"] for _ in range(4)], ["theirs"] * 4, "the old one is soon forgotten")
    same(count(full) - before, 2)
    office.answer = usual
    await asyncio.sleep(2)
    [await me("getChat", chat_id=TEAM) for _ in range(2)]
    await asyncio.sleep(0.6)
    await me("getChat", chat_id=TEAM)
    same(count(full) - before, 3, "kept as long as usual again")

    m = await me("sendMessage", chat_id=TEAM, text="one")
    before = count(full)
    await me("editMessageText", chat_id=TEAM, message_id=m["message_id"], text="two")
    await me("raw/messages.setTyping", peer=TEAM, action={"_": "sendMessageTypingAction"})
    [await me("getChat", chat_id=TEAM) for _ in range(5)]
    same(count(full) - before, 1, "messages do not change what is kept about a chat")
    await me("raw/channels.editTitle", channel=TEAM, title="Crew")
    [await me("getChat", chat_id=TEAM) for _ in range(3)]
    same(count(full) - before, 4, "a raw request may have changed something")
    return world, program


@test
async def kept_answers():
    world, program, me, office = await club("kept_answers")
    a = world.people[1001]
    await program.change(CACHE_SECONDS=3)
    count = lambda name: world.calls[name]
    full, seat, names, topics = "channels.getFullChannel", "channels.getParticipant", "contacts.resolveUsername", "messages.getForumTopics"
    before = count(full)
    found = await asyncio.gather(*[me("getChat", chat_id=TEAM) for _ in range(30)])
    assert all(one == found[0] for one in found) and found[0]["title"] == "Team"
    [same(await me("getChat", chat_id=TEAM), found[0]) for _ in range(5)]
    same(count(full) - before, 1, "one question for all of them")
    await me("getChat", chat_id=NEWS)
    same(count(full) - before, 2)
    await me("setChatDescription", chat_id=TEAM, description="new")
    await asyncio.sleep(1.1)
    [await me("getChat", chat_id=chat) for chat in (TEAM, NEWS, TEAM)]
    same(count(full) - before, 3, "only the chat this account has changed is asked for again")
    world.tell(a, {"_": "updateChannel", "channel_id": 501})
    await asyncio.sleep(0.2)
    [await me("getChat", chat_id=chat) for chat in (NEWS, TEAM, TEAM)]
    same(count(full) - before, 4, "Telegram has told of a change")
    await asyncio.sleep(2.1)
    await me("getChat", chat_id=TEAM)
    before += 1
    await me("raw/channels.getFullChannel", channel=TEAM)
    await me("getChat", chat_id=TEAM)
    same(count(full) - before, 5, "raw requests always go to Telegram")
    [await me("raw/channels.editTitle", channel=TEAM, title=title) for title in ("Other", "Team")]
    await asyncio.sleep(1.1)
    await me("getChat", chat_id=TEAM)
    same(count(full) - before, 6, "a raw request may have changed something")
    await asyncio.sleep(3.1)
    await me("getChat", chat_id=TEAM)
    same(count(full) - before, 7, "3 seconds are over")

    before = count(seat)
    [has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "member"}) for _ in range(4)]
    same(count(seat) - before, 1)
    [has(await me("getChatMember", chat_id=NEWS, user_id=1003), {"status": "left"}) for _ in range(3)]
    same(count(seat) - before, 4, "whoever is not there may come at any moment")
    await me("banChatMember", chat_id=TEAM, user_id=1002)
    has(await me("getChatMember", chat_id=TEAM, user_id=1002), {"status": "kicked"})

    await asyncio.sleep(3.1)
    before = count(full)
    world.refuse[full] = [400, "CHANNEL_PRIVATE", 1]
    await me("getChat", False, chat_id=TEAM)
    has(await me("getChat", chat_id=TEAM), {"title": "Team"})
    same(count(full) - before, 2, "an error is not kept")
    await asyncio.sleep(3.1)
    before = count(full)
    world.refuse[full] = [420, "FLOOD_WAIT_2", 1]
    for _ in range(4):
        await me.refused("getChat", 429, "Too Many Requests: retry after 2", chat_id=TEAM)
    same(count(full) - before, 1, "Telegram is not asked while it wants a pause")
    has(await me("getChat", chat_id=NEWS), {"title": "News"})
    same((await me("raw/channels.getFullChannel", channel=TEAM))["full_chat"]["id"], 501, "a raw request goes to Telegram all the same")
    same(count(full) - before, 3)
    await asyncio.sleep(2.1)
    has(await me("getChat", chat_id=TEAM), {"title": "Team"})
    world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_9", 1]
    await me.refused("sendMessage", 429, "Too Many Requests: retry after 9", chat_id=1002, text="x")
    has(await me("sendMessage", chat_id=1002, text="now"), {"text": "now"})

    before = count(names)
    [await me.refused("getChat", 400, "Bad Request: chat not found", chat_id="@nobody_here") for _ in range(5)]
    same(count(names) - before, 1, "a name that does not exist is not asked for again at once")
    await asyncio.sleep(1.1)
    await me.refused("getChat", 400, "Bad Request: chat not found", chat_id="@Nobody_Here")
    same(count(names) - before, 2)

    await program.change(CACHE_SECONDS=0)
    before = count(full)
    [await me("getChat", chat_id=TEAM) for _ in range(3)]
    same(count(full) - before, 3, "with 0 Telegram is asked every time")
    return world, program


@test
async def limited_memories():
    world, program, solo, a, b, room, news = await piped("limited_memories")
    same(await solo.ask("receiveUpdates", allowed_updates=["video_chat", "video_chat_message"]), True)
    call = lambda n: {"id": 10 ** 9 + n, "access_hash": n}
    for start in range(0, 1200, 100):
        world.tell(a, *[{"_": "updateGroupCall", "peer": {"_": "peerChannel", "channel_id": 5000 + n}, "call": {**video_chat(), **call(n)}} for n in range(start, start + 100)])
    heard = lambda: [u["video_chat_message"] for _, u in solo.updates if "video_chat_message" in u]
    await until(lambda: len(solo.updates) >= 1200, "not all video chats")
    await asyncio.sleep(1.5)
    talk = lambda n: {**spoken(n, f"room {n}"), "call": {"_": "inputGroupCall", **call(n)}}
    for restarted in (False, True):
        if restarted:
            await solo.end()
            solo = await Piped("limited_memories", account=a.id).start()
            same(await solo.ask("receiveUpdates", allowed_updates=["video_chat_message"]), True)
            await asyncio.sleep(1.5)
        world.tell(a, *[talk(n) for n in (1, 1150)])
        await until(lambda: len(heard()) >= 2, "no messages")
        chats = {m["text"]: m.get("chat", {}).get("id") for m in heard()}
        same(chats, {"room 1": None, "room 1150": -BASE - 6150}, "1000 are kept, the oldest are forgotten")
    await solo.end()
    return world, program


@test
async def video_chat_programs():
    ways = {"package": ["video_chat_check.py", "telegram_userbot_api"], "layer": ["video_chat_check.py", "telegram_userbot_api.compat"], **({"JavaScript": ["video_chat_check.mjs"]} if shutil.which(NODE) else {})}
    for way, (script, *more) in ways.items():
        world, counter, folder, a, b, c, (bot,), room, news = robots(f"video_chat_programs_{way}")
        asked = []

        def ready(person, q):
            asked.append(q)
            return world.wrap(person, [{"_": "updateMessageID", "id": 9, "random_id": q["random_id"]}] if "random_id" in q else [])
        world.ready = {name: ready for name in ("phone.sendGroupCallMessage", "phone.deleteGroupCallMessages", "phone.deleteGroupCallParticipantMessages", "phone.toggleGroupCallSettings")}
        await world.start()
        talk = Talk(folder, script, *more, logged_in(world, a)[1], API_ID="12345", API_HASH="0123456789abcdef" * 2)
        if way == "JavaScript":
            os.makedirs(folder + "/node_modules")
            os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, script), folder)]
        await talk.start()
        await talk.until("up")
        await asyncio.sleep(0.3)
        world.tell(a, {"_": "updateGroupCall", "peer": {"_": "peerChannel", "channel_id": 501}, "call": video_chat(messages_enabled=True)})
        world.tell(a, spoken(1, "/hello"))
        same(await talk.until("answered"), [9, "hi there", TEAM, 1001], way)
        has(asked[-1], {"call": call_of(), "message": {"text": "hi there"}}, way)
        same(await talk.until("message"), [1, "/hello", "Team", "Ben", False, 0, []], way)
        world.tell(a, spoken(2, "now here", {"_": "peerChannel", "channel_id": 502}, entities=[{"_": "messageEntityBold", "offset": 0, "length": 3}], from_admin=True, paid_message_stars=50))
        same(await talk.until("message", 2), [2, "now here", "Team", "News", True, 50, ["bold"]], way)
        world.tell(a, spoken(3, "bad"))
        same(await talk.until("removed"), [True, True, True], way)
        for q, wanted in zip(asked[-3:], [{"messages": [3]}, {"participant": {"user_id": 1002}, "report_spam": True}, {"messages_enabled": False}]):
            has(q, {"call": call_of(), **wanted}, way)
        world.tell(a, {"_": "updateDeleteGroupCallMessages", "call": call_of(), "messages": [3]})
        same(await talk.until("gone"), [TEAM, [3]], way)
        world.tell(a, came(present(just_joined=True, muted=True)), came(present(left=True)))
        same([await talk.until("came"), await talk.until("came", 2)], [["joined", "Ben", "Team", True], ["left", "Ben", "Team", False]], way)
        same(await talk.end(), 0, way)
        if way != "JavaScript":
            await world.stop()
    return world, None


@test
async def killed_without_server():
    world, program, solo, a, b, room, news = await piped("killed_without_server")
    said, seen, count = [], [], 0
    text = lambda update: next(body["text"] for kind, body in update.items() if kind != "update_id")

    async def talk():
        for n in range(900):
            said.append(f"message {n}")
            world.say(b, a, said[-1]) if n % 3 else world.post(room, b, said[-1])
            await asyncio.sleep(world.rng.random() * 0.012)
    talking = asyncio.create_task(talk())
    await solo.ask("receiveUpdates", allowed_updates=["message"])
    while not talking.done():
        await asyncio.sleep(0.3 + world.rng.random() * 0.7)
        solo.process.kill()
        await solo.process.wait()
        await solo.reader
        seen.append([update for _, update in solo.updates])
        solo = await Piped("killed_without_server", account=a.id).start()
        await solo.ask("receiveUpdates", allowed_updates=["message"])
        count += 1
    await talking
    all_there = lambda: {text(update) for some in [*seen, [u for _, u in solo.updates]] for update in some} >= set(said)
    try:
        await solo.until(all_there, "not all are there")
    except Wrong:
        found = {text(update) for some in [*seen, [u for _, u in solo.updates]] for update in some}
        raise Wrong(f"{len(set(said) - found)} of {len(said)} messages are missing: {sorted(set(said) - found)[:10]}")
    seen.append([update for _, update in solo.updates])
    whole = [update for some in seen for update in some]
    twice = [update for n, update in enumerate(whole) if update in whole[max(n - 300, 0):n]]
    again = len(whole) - len(said) - len(twice)
    print(f"      killed {count} times, {len(said)} messages, {len(twice)} came twice with the same number, {again} with another one")
    for some in seen:
        numbers = [update["update_id"] for update in some]
        same(numbers, sorted(set(numbers)), "the numbers of the updates")
        for private in (True, False):
            order = [int(text(update).split()[1]) for update in some if (update["message"]["chat"]["type"] == "private") == private]
            same(order, sorted(order), "the order")
    assert count >= 4 and again <= 5 * count, f"{again} came twice"
    await solo.end()
    return world, program


@test
async def update_kinds():
    world, program, solo, a, b, room, news = await piped("update_kinds")
    team, channel, now = {"_": "peerChannel", "channel_id": 501}, {"_": "peerChannel", "channel_id": 502}, int(time.time())
    fire = lambda who, date, **more: {"_": "messagePeerReaction", "peer_id": {"_": "peerUser", "user_id": who}, "date": date, "reaction": FIRE, "unread": True, **more}
    reactions = lambda *recent: {"_": "updateMessageReactions", "peer": team, "msg_id": 4, "reactions": {"_": "messageReactions", "results": [{"_": "reactionCount", "reaction": FIRE, "count": len(recent)}], "recent_reactions": list(recent)}}
    phone = {"id": 2 ** 60, "access_hash": 55, "date": 7, "admin_id": 1002, "participant_id": 1001, "g_a_hash": telegram.b64(b"x"), "protocol": {"_": "phoneCallProtocol", "min_layer": 1, "max_layer": 2, "library_versions": []}}
    talk = {"id": 2 ** 55, "access_hash": 9}
    typing = lambda name, **more: {"_": "updateChannelUserTyping", "channel_id": 501, "from_id": BEN_HERE, "action": {"_": name, **more}}
    ben_, team_ = {"id": 1002, "first_name": "Ben"}, {"id": TEAM, "title": "Team"}
    table = [
        ("message_reaction_count", reactions(fire(1002, now)), {"chat": team_, "message_id": 4, "reactions": [{"type": {"type": "emoji", "emoji": "\U0001f525"}, "total_count": 1}]}),
        ("message_reaction", reactions(fire(1002, now), fire(1003, now + 1)), {"user": {"id": 1003}, "message_id": 4, "old_reaction": [], "new_reaction": [{"type": "emoji", "emoji": "\U0001f525"}]}),
        ("user_status", {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOffline", "was_online": 9}}, {"user": ben_, "status": "offline", "last_online_date": 9}),
        ("chat_action", typing("sendMessageTypingAction"), {"chat": team_, "from": ben_, "action": "typing"}),
        ("chat_action", typing("sendMessageUploadPhotoAction", progress=40), {"action": "upload_photo", "progress": 40}),
        ("chat_action", {"_": "updateUserTyping", "user_id": 1002, "action": {"_": "sendMessageCancelAction"}}, {"chat": {"id": 1002, "type": "private"}, "from": ben_, "action": "cancel"}),
        ("messages_read", lambda: world.record(a, {"_": "updateReadHistoryOutbox", "peer": BEN_HERE, "max_id": 5}), {"chat": {"id": 1002}, "message_id": 5, "outgoing": True}),
        ("messages_read", {"_": "updateReadChannelInbox", "channel_id": 501, "max_id": 6, "still_unread_count": 2, "pts": 1}, {"chat": team_, "message_id": 6, "outgoing": False, "unread_count": 2}),
        ("messages_read", {"_": "updateReadChannelDiscussionInbox", "channel_id": 501, "top_msg_id": 3, "read_max_id": 6}, {"message_thread_id": 3, "message_id": 6}),
        ("chat_join_request", {"_": "updatePendingJoinRequests", "peer": team, "requests_pending": 3, "recent_requesters": [1002]}, {"chat": team_, "from": ben_, "user_chat_id": 1002, "pending_count": 3}),
        ("chat_join_request", {"_": "updatePendingJoinRequests", "peer": team, "requests_pending": 4, "recent_requesters": [1003, 1002]}, {"from": {"id": 1003}, "pending_count": 4}),
        ("chat_updated", {"_": "updateChannel", "channel_id": 501}, {"chat": team_, "status": "member"}),
        ("story", {"_": "updateStory", "peer": BEN_HERE, "story": one_story(3)}, {"story_id": 3, "chat": {"id": 1002}, "caption": "story 3"}),
        ("user_updated", {"_": "updateUserName", "user_id": 1002, "first_name": "Benny", "last_name": "B", "usernames": [{"_": "username", "active": True, "username": "benny"}]}, {"user": {"id": 1002, "first_name": "Benny", "username": "benny"}, "changed": "name"}),
        ("user_updated", {"_": "updateUserPhone", "user_id": 1002, "phone": "1999"}, {"changed": "phone_number", "phone_number": "1999"}),
        ("user_updated", {"_": "updateUserEmojiStatus", "user_id": 1002, "emoji_status": {"_": "emojiStatus", "document_id": 5, "until": 6}}, {"changed": "emoji_status", "emoji_status_custom_emoji_id": "5", "emoji_status_expiration_date": 6}),
        ("draft_message", {"_": "updateDraftMessage", "peer": BEN_HERE, "draft": {"_": "draftMessage", "message": "soon", "date": 8, "entities": [{"_": "messageEntityBold", "offset": 0, "length": 4}]}}, {"text": "soon", "date": 8, "entities": [{"type": "bold", "offset": 0, "length": 4}]}),
        ("call", {"_": "updatePhoneCall", "phone_call": {"_": "phoneCallRequested", "video": True, **phone}}, {"call_id": str(2 ** 60), "state": "ringing", "user": ben_, "outgoing": False, "is_video": True}),
        ("call", {"_": "updatePhoneCall", "phone_call": {"_": "phoneCallDiscarded", "id": 2 ** 60, "reason": {"_": "phoneCallDiscardReasonMissed"}, "duration": 3}}, {"state": "ended", "reason": "missed", "duration": 3, "user": ben_}),
        ("video_chat", {"_": "updateGroupCall", "peer": team, "call": {"_": "groupCall", "participants_count": 2, "unmuted_video_limit": 1, "version": 1, "title": "Talk", **talk}}, {"chat": team_, "video_chat_id": str(2 ** 55), "is_active": True, "member_count": 2, "title": "Talk"}),
        ("video_chat", {"_": "updateGroupCall", "peer": team, "call": {"_": "groupCallDiscarded", "duration": 60, **talk}}, {"is_active": False, "duration": 60}),
        ("message_views", {"_": "updateChannelMessageViews", "channel_id": 502, "id": 3, "views": 70}, {"chat": {"id": NEWS}, "message_id": 3, "views": 70}),
        ("message_views", {"_": "updateChannelMessageForwards", "channel_id": 502, "id": 3, "forwards": 7}, {"forwards": 7}),
        ("new_login", {"_": "updateNewAuthorization", "unconfirmed": True, "hash": 2 ** 61, "date": 4, "device": "Phone", "location": "Here"}, {"session_id": str(2 ** 61), "device": "Phone", "is_unconfirmed": True}),
        ("user_blocked", {"_": "updatePeerBlocked", "blocked": True, "peer_id": BEN_HERE}, {"user": ben_, "is_blocked": True, "is_blocked_for_stories": False}),
        ("raw", {"_": "updateConfig"}, {"_": "updateConfig"}),
    ]
    kinds = sorted({row[0] for row in table} | {"pinned_messages", "album", "connection"})
    same(await solo.ask("receiveUpdates", handlers=[{"id": n + 1, "kinds": [kind], "group": n} for n, kind in enumerate(kinds)]), True)
    await solo.until(lambda: solo.updates, "no connection")
    same((solo.updates[0][1]["connection"]["is_connected"], solo.told[0]), (True, [kinds.index("connection") + 1]))
    seen = lambda kind: [u[kind] for _, u in solo.updates if kind in u]
    for kind, update, wanted in table:
        before = len(seen(kind))
        world.tell(a, update() if callable(update) else update)
        await solo.until(lambda: len(seen(kind)) > before, f"no {kind}: {wanted}")
        await asyncio.sleep(0)
        has(seen(kind)[-1], wanted, kind)
    same([r["user"]["id"] for r in seen("message_reaction")], [1002, 1003], "every reaction once")
    same([r["from"]["id"] for r in seen("chat_join_request")], [1002, 1003], "every request once")
    world.tell(a, world.record(room, {"_": "updatePinnedChannelMessages", "pinned": True, "channel_id": 501, "messages": [4]}))
    await solo.until(lambda: seen("pinned_messages"), "no pinned_messages")
    has(seen("pinned_messages")[0], {"chat": team_, "message_ids": [4], "is_pinned": True})
    for n in range(3):
        world.post(room, b, "the words" if n == 1 else "", grouped_id=700)
        world.say(b, a, f"alone {n}", grouped_id=800 + n)
    world.post(room, b, "no album")
    await solo.until(lambda: len(seen("album")) >= 4, "no albums")
    whole = next(one for one in seen("album") if one["media_group_id"] == "700")
    has(whole, {"chat": team_, "from": ben_, "caption": None, "message_id": whole["messages"][0]["message_id"]})
    same((len(whole["messages"]), whole["message_ids"], sorted(len(one["messages"]) for one in seen("album"))), (3, [m["message_id"] for m in whole["messages"]], [1, 1, 1, 3]))
    began = time.time()
    for n in range(10):
        world.post(room, b, "", grouped_id=900)
    await solo.until(lambda: len(seen("album")) >= 5, "no full album")
    assert time.time() - began < 0.2, "a full album does not wait"
    await world.stop()
    await solo.until(lambda: len(seen("connection")) >= 2, "no lost connection")
    await world.start()
    await solo.until(lambda: len(seen("connection")) >= 3, "no changed connection")
    same([one["is_connected"] for one in seen("connection")][:3], [True, False, True])

    world.tell(a, {"_": "updatePhoneCall", "phone_call": {"_": "phoneCallRequested", **phone}})
    await solo.until(lambda: len(seen("call")) >= 3, "no second call")
    world.ready = {"phone.discardCall": lambda person, q: world.wrap(person, [])}
    same(await solo.ask("declineCall", call_id=seen("call")[-1]["call_id"]), True)
    has(world.heard[-1], {"peer": {"id": 2 ** 60, "access_hash": 55}, "reason": {"_": "phoneCallDiscardReasonBusy"}})
    await solo.end()
    return world, program


@test
async def rules():
    world, program, solo, a, b, room, news = await piped("rules")
    group = lambda n, number, filter=None, actions=(), kinds=("message", "channel_post"): {"id": number, "group": n, "kinds": list(kinds), "filter": filter, "actions": [{"method": m, "params": p} for m, p in actions]}
    listen = lambda *all, **more: solo.ask("receiveUpdates", handlers=list(all), **more)

    async def told(text, wanted, sender=b, **more):
        solo.told.clear(), solo.updates.clear()
        world.say(sender, a, text, **more)
        world.say(b, a, "END")
        await solo.until(lambda: any(u["message"]["text"] == "END" for _, u in solo.updates), "the updates stopped")
        same([t for t, (_, u) in zip(solo.told, solo.updates) if u["message"]["text"] == text], [wanted] if wanted else [], text)

    async def sent(count):
        await solo.until(lambda: len(world.sent) >= count, f"{len(world.sent)} of {count} messages were sent")
        await asyncio.sleep(0.05)
        out = [(to.id, q["message"], q.get("reply_to", {}).get("reply_to_msg_id")) for to, q in world.sent]
        world.sent.clear()
        return out

    end = group(99, 99, ["in", "text", "END"])
    same(await listen(group(5, 1, ["there", "text"]), group(0, 2, ["command", ["go"], ["/", "."]]), group(0, 3, ["regex", "^/G", "i"]), group(-1, 4, ["and", ["who", "from", ["@BEN_B"]], ["in", "chat.type", "private"], ["not", ["mine"]]]), group(7, 5, ["ask"]), group(8, 6, ["or"]), group(9, 7, ["contains", ["\u00c4PFEL"]]), end), True)
    await told("hello", [4, 1, -5])
    await told("/go now", [4, -2, -3, 1, -5])
    await told("/great", [4, -3, 1, -5])
    await told("zwei \u00e4pfel", [4, 1, -5, 7])

    hello = ("sendMessage", {"chat_id": "{chat.id}", "text": "<b>{from.first_name}</b> said {text}{nothing.there}", "parse_mode": "HTML", "reply_to_message_id": "{message_id}"})
    same(await listen(group(0, 1, ["contains", ["act"]], [hello, ("setMessageReaction", {"chat_id": "{chat.id}", "message_id": "{message_id}", "reaction": "\U0001f525"}), ("sendMessage", {"chat_id": "@cleo_c", "text": "{text}"})]), group(1, 2, ["there", "text"]), end), True)
    await told("act <now> & here", [2])
    same(await sent(2), [(1002, "Ben said act <now> & here", a.next_id - 4), (1003, "act <now> & here", None)])
    same((world.calls["messages.sendReaction"], len(solo.odd)), (1, 0))

    broken = group(0, 1, ["contains", ["act"]], [("sendMessage", {"chat_id": "@nobody_there", "text": "x"}), ("sendMessage", {"chat_id": "{chat.id}", "text": "never"})])
    await listen(broken, end)
    await told("act", None)
    await solo.until(lambda: solo.odd, "no word about the failed action")
    has(solo.odd[0], {"ok": False, "account": 1001, "error_code": 400, "description": "sendMessage of a handler failed: Bad Request: chat not found"})
    same(world.sent, [], "the actions after a failed one")
    solo.odd.clear()
    reply = [("sendMessage", {"chat_id": "{chat.id}", "text": "{text}!"})]
    await listen(group(0, 1, ["contains", ["act"]], reply), end, patience=5)
    world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_1", 1]
    began = time.time()
    await told("act later", None)
    same((await sent(1), time.time() - began > 0.9, solo.odd), ([(1002, "act later!", None)], True, []))
    await listen(group(0, 1, ["contains", ["act"]], reply), end)
    world.refuse["messages.sendMessage"] = [420, "FLOOD_WAIT_1", 1]
    await told("act once", None)
    await solo.until(lambda: solo.odd, "no word about the wait")
    has(solo.odd[0], {"error_code": 429, "parameters": {"retry_after": 1}})

    act = group(0, 1, ["contains", ["act"]], reply)
    await listen(act, group(0, 2), end)
    await told("act first", None)
    same(await sent(1), [(1002, "act first!", None)])
    await told("other", [2])
    await listen(group(0, 2, ["there", "text"]), act, group(3, 3, ["there", "text"], reply), end)
    await told("act second", [2, 1, 3])
    same(world.sent, [], "an earlier function decides first")
    last = next(u["message"] for _, u in solo.updates if "message" in u and u["message"]["text"] == "act second")
    same(await solo.ask("runHandler", handler=1, update=last), True)
    same(await sent(1), [(1002, "act second!", None)])
    has(await solo.ask("runHandler", False, handler=77, update=last), {"error_code": 400, "description": "Bad Request: handler not found"})
    await listen(group(0, 1, ["regex", "(?=act)"], reply), end)
    await told("act", [-1])
    same(world.sent, [], "a filter that Rust cannot check")

    copy = ("copyMessages", {"chat_id": "@cleo_c", "from_chat_id": "{chat.id}", "message_ids": ["{message_ids}"]})
    await listen(group(0, 1, None, [copy], ["album"]), end)
    for n in range(4):
        world.post(room, b, f"part {n}", grouped_id=70)
    there = lambda: [u["message"]["message"] for u in world.people[1003].log if u["message"]["message"].startswith("part")]
    await solo.until(lambda: len(there()) >= 4, "the album was not copied")
    same(there(), ["part 0", "part 1", "part 2", "part 3"])

    for given, what in [
        ({}, "handlers must be a list."),
        ([{"kinds": ["message"]}], "a handler needs an id above 0."),
        ([{"id": 1}], "handler 1 has no kinds of updates."),
        ([{"id": 1, "kinds": ["message"], "filter": ["nice"]}], "there is no filter nice."),
        ([{"id": 1, "kinds": ["message"], "filter": "text"}], "a filter must be a list with its name in front."),
        ([{"id": 1, "kinds": ["message"], "actions": [{"method": "x"}]}], "an action of handler 1 needs method and params."),
    ]:
        has(await solo.ask("receiveUpdates", False, handlers=given), {"error_code": 400, "description": "Bad Request: " + what})
    deep = ["mine"]
    for _ in range(80):
        deep = ["not", deep]
    has(await solo.ask("receiveUpdates", False, handlers=[group(0, 1, deep)]), {"error_code": 400})
    same(await listen(), True)
    solo.updates.clear()
    world.say(b, a, "for nobody")
    await asyncio.sleep(0.2)
    same(solo.updates, [])
    await listen(group(0, 1, ["contains", ["last"]], reply), group(0, 2, None, [copy], ["album"]), end)
    await told("x", None)
    world.rtt = 0.1
    for n in range(20):
        world.say(b, a, f"last {n}")
    world.post(room, b, "part end", grouped_id=71)
    world.say(b, a, "END")
    await solo.until(lambda: len(solo.updates) >= 2 and solo.updates[-1][1]["message"]["text"] == "END", "no end")
    await solo.end()
    same(sorted(q["message"] for _, q in world.sent), sorted(f"last {n}!" for n in range(20)), "actions finish before the end")
    same(there()[-1], "part end")

    world.say(b, a, "while away: act")
    world.sent.clear()
    solo = await Piped("rules").start()
    solo.account = 1001
    same(await listen(act, end), True)
    same(await sent(1), [(1002, "while away: act!", None)])
    await solo.end()
    return world, program


PATTERNS = [
    "^hello$", "hello", "HELLO", "(?:hello|bye) world", "\\bword\\b", "\\Bor", "^\\d{2,4}$", "[a-c]+x", "[^a-c]", "a.c", "^.$", "^..$", "a|", "(a)(b)?c", "(?=l)l+o", "(?!x)hello", "(a+)\\1", "x{0}", "\\s", "\\S+\\s\\S+", "\\w+",
    "^\\W+$", "[\\w-]+@[\\w.]+", "\\.", "[.]", "[\\]a]", "\\/go", "\u00e4", "\u00c4", "[\u00e0-\u00ff]", "\\u00e4", "\\x41", "\\t", "\\n", "^b", "a$", "^$", "$", "", "\\d+\\s*(?:%|percent)", "[0-9]{3}", "a{2}", "a{2,}", "a{,2}", "a*?b", "(?:ab)+", "\u0130", "i",
    "\u017f", "k", "\u03c3", "\u00df", "\U0001f525", "^\U0001f525$", "[\U0001f525]", "\\$\\d", "\\(x\\)", "[\\s\\S]", "[^\\d]", "[\\D]", "^[^\\n]*$", "word$", "^two", "(?:^|x)two", "a.b", "\\\\", "[a\\-z]", "[-a]", "[a-]", "\\f", "\\v", "(?<name>h)e", "[&~|]", "\\x7e",
]
TEXTS = [
    "hello", "Hello", "HELLO world", "bye world", "a word here", "sword", "12", "1234", "12345", "abcx", "xyz", "abc", "a\nc", "a\u2028c", "a\rc", "aaaa", "", "me@example.com", "a.b", "/go now", "/GO", "\u00e4pfel", "\u00c4PFEL", "A", "tab\there", "line\nbreak", "one\ntwo", "a\n",
    "5 percent", "7%", "7\u00a0%", "\u0130stanbul", "\u0131", "I", "i", "\u017f", "S", "\u212a", "K", "\u03a3", "\u03c2", "\u00df", "\u1e9e", "\U0001f525", "\U0001f525\U0001f525", "\U0001f600", "$5", "(x)", "back\\slash", "\x1c", "a\x1cb", "a\u0085b", "a\ufeffb", "\u0663\u0664", "\u4e2d\u6587", "\u00aa", "\u00b2", "_", "-", "a-z", "&", "~", "\x0b", "\x0c",
    "/ping", "/ping a b", ".Ping@me x", "! ping", "!ping", "/ping\u00a0x", "/ping\ufeffx", "/ping\x1fx", "/pingx", "ping", "/", "/ ", "/\u0130x", "/start@bot", "\u00fc",
]
CASES = [
    ["all"], ["not", ["all"]], ["text"], ["caption"], ["photo"], ["document"], ["media"], ["mediaGroup"], ["mediaSpoiler"], ["reply"], ["forwarded"], ["mentioned"], ["service"], ["newChatMembers"], ["newChatTitle"], ["me"], ["outgoing"], ["incoming"], ["privateChat"], ["group"], ["channel"], ["bot"],
    ["user", "@BEN_b"], ["user", [1002, "me"]], ["user", ["me"]], ["user", ["https://t.me/Cleo_C", "77"]], ["user", []], ["chat", TEAM], ["chat", "team_room"], ["chat", [str(NEWS), 1003]], ["chat", "me"], ["field", "from.id", 1002, 1003], ["field", "from.is_bot", False], ["field", "chat.type", "private", "channel"], ["field", "nothing.there"],
    ["command", "ping"], ["command", ["PING", "start", "\u0130x"], "/!"], ["command", ["ping", "a"], ""], ["contains", "WORLD"], ["contains", ["\u00c4", "%", "\u0130"]],
    ["every", ["text"], ["not", ["command", "ping"]], ["any", ["privateChat"], ["user", 1003]]], ["any", ["photo"], ["regex", "^A", "i"], ["regex", "(?=b)b", ""]], ["not", ["every", ["incoming"], ["regex", "l", ""]]],
]


async def looked_at(kind, given, world_folder):
    copy = os.path.join(world_folder, "packages")
    if not os.path.exists(copy):
        generated(world_folder)
    command = [PYTHON, os.path.join(HERE, "filter_check.py")] if kind == "Python" else [os.environ.get("EXAMPLES_NODE", "node"), os.path.join(HERE, "filter_check.mjs"), copy + "/javascript"]
    process = await asyncio.create_subprocess_exec(*command, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE, env={**os.environ, "PYTHONPATH": copy + "/python", "PYTHONDONTWRITEBYTECODE": "1"})
    out, wrong = await process.communicate(json.dumps(given).encode())
    same(process.returncode, 0, wrong.decode()[-1500:])
    return json.loads(out)


@test
async def filters_agree():
    world, program, solo, a, b, room, news = await piped("filters_agree")
    group, cleo = world.add(Group(301, "Trio", [a, b, world.people[1003]])), world.people[1003]
    flags = {"Python": ("", "i", "m", "s", "im"), "JavaScript": ("", "i", "m", "s", "u", "iu")}
    kinds = [kind for kind in flags if kind == "Python" or shutil.which(os.environ.get("EXAMPLES_NODE", "node"))]

    def fits_here(kind, pattern, flag):
        if kind == "Python":
            import re
            try:
                re.compile(pattern)
            except re.error:
                return False
            return "?<name>" not in pattern
        return not ("u" in flag and any(odd in pattern for odd in ("a{,2}", "\\-", "\\/")))

    cases = {kind: CASES + [["regex", pattern, flag] for pattern in PATTERNS for flag in flags[kind] if fits_here(kind, pattern, flag)] for kind in kinds}
    rules = {kind: (await looked_at(kind, {"cases": cases[kind], "messages": []}, program.folder))["rules"] for kind in kinds}
    if len(kinds) == 2:
        same(json.loads(json.dumps(rules["Python"][:len(CASES) - 3])), rules["JavaScript"][:len(CASES) - 3], "the same filters in both languages")
    everything = [(kind, n, rule) for kind in kinds for n, rule in enumerate(rules[kind])]

    def talk():
        for text in TEXTS:
            world.say(b, a, text)
        world.say(a, b, "hello from here")
        world.say(cleo, a, "b world", fwd_from={"_": "messageFwdHeader", "date": 1, "from_name": "x"})
        world.post(room, b, "team world", mentioned=True), world.post(news, None, "news ping"), world.in_group(group, cleo, "/ping in a group")
        world.post(room, b, "", service={"_": "messageActionChatEditTitle", "title": "x"})
        world.say(b, a, "look %", media=telegram.Shown(world.keep("photo", b"x" * 500, 2)), grouped_id=5)

    listening = [{"id": i + 1, "group": i, "kinds": ["message", "channel_post"], "filter": rule} for i, (_, _, rule) in enumerate(everything)]
    await solo.ask("receiveUpdates", handlers=listening)
    talk()
    count = len(TEXTS) + 7
    await solo.until(lambda: len(solo.updates) >= count, "messages are missing")
    bodies = lambda: [next(v for k, v in u.items() if k != "update_id") for _, u in solo.updates]
    messages = bodies()
    right = {kind: (await looked_at(kind, {"cases": cases[kind], "messages": messages}, program.folder))["fits"] for kind in kinds}
    asked, needless = 0, collections.Counter()
    for place, (message, told) in enumerate(zip(messages, solo.told)):
        for i, (kind, n, rule) in enumerate(everything):
            wanted, words = right[kind][place][n], (kind, cases[kind][n], message.get("text", message.get("caption")))
            if i + 1 in told:
                same(True, wanted, f"told without asking: {words}")
            elif -i - 1 in told:
                asked += not wanted
                needless[kind, str(cases[kind][n])] += not wanted
            else:
                same(False, wanted, f"not told: {words}")
    most = len(messages) * len(everything)
    assert asked < most / 25, f"asked for nothing {asked} times of {most}: {needless.most_common(10)}"

    needs_us = set()
    for _ in range(2):
        solo.updates.clear(), solo.told.clear(), solo.odd.clear()
        late = lambda i: i + (10 ** 6 if i + 1 in needs_us else 0)
        await solo.ask("receiveUpdates", handlers=[{**one, "group": late(i), "actions": [{"method": f"none_{i + 1}", "params": {}}]} for i, one in enumerate(listening)] + [{"id": 10 ** 6, "group": 10 ** 7, "kinds": ["message"], "filter": ["in", "text", "END"]}])
        talk()
        world.say(b, a, "END")
        await solo.until(lambda: solo.updates and solo.updates[-1][1].get("message", {}).get("text") == "END", "no end")
        before = -1
        while before < len(solo.odd):
            before = len(solo.odd)
            await asyncio.sleep(0.5)
        needs_us |= {-n for told in solo.told for n in told if n < 0}
    acted = collections.Counter(int(line["description"].split()[0][5:]) for line in solo.odd)
    asked_us = bodies()
    ours = {kind: (await looked_at(kind, {"cases": cases[kind], "messages": asked_us}, program.folder))["fits"] for kind in kinds}
    right = {kind: (await looked_at(kind, {"cases": cases[kind], "messages": [*messages, asked_us[-1]]}, program.folder))["fits"] for kind in kinds}
    known = collections.Counter()
    for place, told in enumerate(solo.told):
        for number in told[:-1] if place == len(solo.told) - 1 else told:
            kind, n, _ = everything[abs(number) - 1]
            known[abs(number)] += number > 0 or ours[kind][place][n]
    for i, (kind, n, rule) in enumerate(everything):
        same(acted[i + 1] + known[i + 1], sum(row[n] for row in right[kind]), f"actions of {kind} {cases[kind][n]}")
    print(f"      {most} answers of {len(everything)} filters agree, {asked} needless questions, {sum(acted.values())} of {sum(acted.values()) + sum(known.values())} actions ran in Rust")
    await solo.end()
    return world, program


@test
async def without_server():
    a, b = anna(), ben()
    world = World(1)
    world.add(a), world.add(b)
    await world.start()
    program = Program("without_server", world)
    os.remove(program.folder + "/.env")
    solo = await Piped("without_server").start()
    has(await solo.ask("getMe", False), {"ok": False, "error_code": 401, "description": "Unauthorized: the account is not logged in; use the method login."})
    await solo.login(world, a)
    same((await solo.ask("getMe"))["first_name"], "Anna")
    has(await solo.ask("sendMessage", chat_id="@ben_b", text="<b>hi</b>", parse_mode="HTML"), {"text": "hi", "chat": {"id": 1002}})
    same((await solo.ask("raw/users.getUsers", id=["me"]))[0]["first_name"], "Anna")
    same((await solo.ask("nothing", False))["error_code"], 404)

    for text, what in [
        ("{", "Bad Request: can't parse the JSON of the request: EOF while parsing an object at line 2 column 0."),
        ("[]", "Bad Request: a request must be a JSON object."),
        ("{}", "Bad Request: method not specified"),
        ('{"method":"getMe","params":1}', "Bad Request: params must be a JSON object."),
        ('{"method":"sendMessage","text":"x"}', "Bad Request: a request has no field text; parameters of the method belong in params."),
        ('{"method":"getMe","account":7}', "Unauthorized: the account is not logged in; use the method login."),
    ]:
        solo.odd.clear()
        solo.write(text)
        await solo.until(lambda: solo.odd, "no answer to " + text)
        same((solo.odd[0]["id"], solo.odd[0]["ok"], solo.odd[0]["description"]), (None, False, what))
    solo.odd.clear()
    solo.write("\n  \n" + '{"id":{"own":"name"},"method":"getMe"}')
    await solo.until(lambda: solo.odd, "no answer to a request with its own id")
    same((solo.odd[0]["id"], solo.odd[0]["ok"]), ({"own": "name"}, True))

    answers = await asyncio.gather(*[solo.ask("getLimits") for _ in range(3000)])
    same(len(answers), 3000)

    world.say(b, a, "early")
    await asyncio.sleep(0.5)
    same(solo.updates, [], "updates come only when they are asked for")
    same(await solo.ask("receiveUpdates", allowed_updates=["message"]), True)
    for n in range(50):
        world.say(b, a, f"text {n}")
    await solo.until(lambda: len(solo.updates) >= 51, "updates are missing")
    same([(account, u["message"]["text"]) for account, u in solo.updates], [(1001, "early")] + [(1001, f"text {n}") for n in range(50)])

    data = os.urandom(3_300_000)
    open(solo.home + "/big.bin", "wb").write(data)
    sent = await solo.ask("sendDocument", chat_id="me", document="file://" + solo.home + "/big.bin")
    got = await solo.ask("downloadFile", file_id=sent["document"]["file_id"], path="copy.bin")
    same(got, {"path": solo.home + "/copy.bin", "file_size": len(data)})
    same(open(solo.home + "/copy.bin", "rb").read() == data, True, "the downloaded file")
    has(await solo.ask("downloadFile", False, file_id=sent["document"]["file_id"], path="nowhere/copy.bin"), {"error_code": 400})
    has(await solo.ask("downloadFile", False, file_id="nothing", path="x"), {"error_code": 400})
    same(sorted(n for n in os.listdir(solo.home) if n.endswith(".part")), [])

    await solo.login(world, b)
    has(await solo.ask("getMe", False), {"error_code": 400, "description": "Bad Request: account not specified; several are logged in."})
    same([(await solo.ask("getMe", account=p.id))["id"] for p in (a, b)], [a.id, b.id])
    same((await solo.ask("admin/getAccounts"))["total_count"], 2)
    solo.account = a.id

    solo.updates.clear()
    await solo.login(world, a)
    world.say(b, a, "after a new login")
    await solo.until(lambda: solo.updates, "no updates after a new login")
    same(solo.updates[0][1]["message"]["text"], "after a new login")

    second = await Piped("without_server").start()
    server = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), cwd=solo.home + "/data", stderr=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.DEVNULL, env=os.environ)
    code, said = await asyncio.wait_for(second.process.wait(), 10), (await second.process.stderr.read()).decode()
    same((code, said), (1, f"The folder {solo.home}/data is already used by another Userbot API.\n"))
    same(await server.wait(), 2, "a server without settings")
    program.folder = solo.home + "/data"
    program.write()
    server = await asyncio.create_subprocess_exec(os.path.join(HERE, "userbot_api"), cwd=solo.home + "/data", stderr=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.DEVNULL, env=os.environ)
    same((await asyncio.wait_for(server.wait(), 10), (await server.stderr.read()).decode()), (1, said), "a server in the same folder")
    same((await solo.ask("getMe"))["id"], a.id, "the first program goes on")

    solo.process.send_signal(signal.SIGINT)
    await asyncio.sleep(0.2)
    same((await solo.ask("getMe"))["id"], a.id, "Ctrl+C is for the program that uses this one")
    waiting = await solo.ask("getUpdates", account=b.id, allowed_updates=["poll"])
    waiting = waiting[-1]["update_id"] + 1 if waiting else 0
    late = [asyncio.create_task(solo.ask("sendMessage", chat_id="@ben_b", text=f"last {n}")) for n in range(20)]
    reading = asyncio.create_task(solo.ask("getUpdates", False, account=b.id, offset=waiting, timeout=50))
    await asyncio.sleep(0)
    await solo.end()
    same([(await t)["text"] for t in late], [f"last {n}" for n in range(20)], "everything is answered before the end")
    same((await reading)["error_code"], 409)

    once = await Piped("without_server", a.id).start()
    one = asyncio.create_task(once.ask("sendMessage", chat_id="me", text="only one line"))
    await asyncio.sleep(0)
    await once.end()
    same((await one)["text"], "only one line", "one request and the end of the input")

    world.say(b, a, "while it was off")
    solo = await Piped("without_server", a.id).start()
    await solo.ask("receiveUpdates")
    await solo.until(lambda: solo.updates, "no updates after a restart")
    same([u["message"]["text"] for _, u in solo.updates], ["while it was off"], "nothing comes twice")

    dead = subprocess.Popen(["bash", "-c", f'exec 3> >(exec "{HERE}/userbot_api" pipe gone > >(sleep 0.5)); echo \'{{"method":"login","params":{{"phone_number":"+{b.phone}"}}}}\' >&3; sleep 0.3'], cwd=solo.home, env={**os.environ, "API_ID": "1", "API_HASH": "0" * 32, "TRUST_KEY": telegram.TRUST})
    dead.wait()
    began = time.time()
    while subprocess.run(["pgrep", "-f", "userbot_api pipe gone"], stdout=subprocess.DEVNULL).returncode == 0:
        assert time.time() - began < 6, "the program goes on without the one that started it"
        await asyncio.sleep(0.05)

    reading = asyncio.create_task(solo.ask("getUpdates", False, offset=solo.updates[-1][1]["update_id"] + 1, timeout=50))
    await asyncio.sleep(0.2)
    solo.process.send_signal(signal.SIGTERM)
    same(await asyncio.wait_for(solo.process.wait(), 2), 0, "exit code")
    same((await reading)["error_code"], 409)
    text = open(solo.home + "/data/console.txt", "w")
    text.write((await solo.process.stderr.read()).decode())
    text.close()
    same("without a server" in open(solo.home + "/data/userbot_api.log").read(), True)
    return world, program


def install(kind, folder):
    out = os.path.join(folder, "packages")
    quiet = dict(check=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    copy = os.path.join(folder, "source")
    copied(copy)
    shutil.copy(os.path.join(EXAMPLES, "../source/Cargo.toml"), copy + "/source")
    for name in ("LICENSE", ".env.example"):
        shutil.copy(os.path.join(EXAMPLES, "..", name), copy)
    build = [sys.executable, copy + "/packages/build.py"]
    subprocess.run(["strip", "-o", folder + "/program", os.path.join(HERE, "userbot_api")], **quiet)
    subprocess.run([*build, "program", folder + "/program", "linux-x64", out], **quiet)
    if kind == "Python":
        wheel = next(n for n in os.listdir(out) if n.endswith(".whl"))
        subprocess.run([sys.executable, "-m", "pip", "install", "-q", "--no-index", "--no-deps", "--target", folder + "/site", os.path.join(out, wheel)], **quiet)
        return
    subprocess.run([*build, "npm", out], **quiet)
    for name in (n for n in os.listdir(out) if n.endswith(".tgz")):
        place = os.path.join(folder, "node_modules", name.rsplit("-", 1)[0])
        os.makedirs(place)
        subprocess.run(["tar", "xzf", os.path.join(out, name), "-C", place, "--strip-components=1"], **quiet)


async def package(kind, command, check, easy):
    a, b = anna(), ben()
    name = kind.lower() + "_package"
    world, program = await world_and_program(name, a, b)
    await program.stop()
    room = world.add(Room(501, "Team", username="team_room"))
    a.rooms.add(501), b.rooms.add(501)
    for n in range(150):
        world.post(room, b, f"line {n}")
    if not shutil.which(command):
        print("      not installed here:", kind)
        return world, program
    folder = os.path.join(program.folder, "work")
    os.makedirs(folder)
    install(kind, folder)
    more = easy.replace("easy", "handlers")
    for source in (os.path.join(HERE, check), *[os.path.join(EXAMPLES, name) for name in (easy, more)]):
        shutil.copy(source, folder)
    said, process = b"", None

    async def begin(file, **more):
        nonlocal process, said
        said = b""
        about = {"TRUST_KEY": telegram.TRUST, "PYTHONPATH": folder + "/site", "PYTHONUNBUFFERED": "1", **more}
        process = await asyncio.create_subprocess_exec(command, file, cwd=folder, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT, env={**os.environ, **about}, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))

    async def until(text):
        nonlocal said
        while text not in said.decode():
            more = await asyncio.wait_for(process.stdout.read(1000), 25)
            if not more:
                raise Wrong(f"{kind}: no {text!r} in {said.decode()[-2500:]}")
            said += more

    def write(text):
        process.stdin.write(text.encode() + b"\n")

    async def sent(count, before):
        await asyncio.sleep(0 if count else 0.3)
        for _ in range(500):
            if len(world.sent) >= before + count:
                break
            await asyncio.sleep(0.02)
        return [(to.id, q["message"], q.get("reply_to", {}).get("reply_to_msg_id")) for to, q in world.sent[before:]]

    async def log_in():
        await until("or the token of a bot: ")
        write("what?")
        write(f"+{a.phone}")
        await until("Telegram has sent you a code")
        await until("Code: ")
        write("99999")
        await until("the code is wrong.")
        write(world.codes[a.phone][0])
        await until("Logged in as Anna")

    async def exchange(text, count, sender=b, receiver=a, **more):
        before = len(world.sent)
        world.say(sender, receiver, text, **more)
        return await sent(count, before)

    def there(place):
        return [m for number, m in {u["message"]["id"]: u["message"] for u in place.log if "message" in u}.items() if (id(place), number) not in world.office.gone]

    async def seen(check):
        for _ in range(500):
            if check():
                return
            await asyncio.sleep(0.02)
        raise Wrong(f"{kind}: did not happen, {said.decode()[-1500:]}")

    try:
        await begin(check)
        await log_in()
        for seconds in (2, 9):
            await until(f"WAIT {seconds}")
            world.refuse["messages.sendMessage"] = [420, f"FLOOD_WAIT_{seconds}", 1]
            write("")
        await until("READY")
        same(sorted(n for n in os.listdir(folder + "/my_account") if n.startswith(".")), [".gitignore"])
        await asyncio.sleep(0.5)
        same([row[:2] for row in await exchange("/ping a b", 1)], [(1002, "pong a b")])
        same([row[:2] for row in await exchange("!LATE", 2)], [(1002, "one"), (1002, "two")])
        same(await exchange("number 41", 1), [(1002, "42", None)])
        same(await exchange("ping", 0), [])
        await exchange("/nothing", 0)
        world.delete(room, [7])
        await until("DELETED [7] Team")
        await exchange("/break", 0)
        await until("Error: broken on purpose")
        child = int(subprocess.run(["pgrep", "-P", str(process.pid), "userbot_api"], capture_output=True, text=True, check=True).stdout.split()[0])
        os.kill(child, signal.SIGKILL)
        await until("Starting it again")
        same([row[:2] for row in await exchange("number 1", 1)], [(1002, "2")])
        same(await exchange("ping", 0), [])
        same([row[:2] for row in await exchange("/end", 1)], [(1002, "bye")])
        await until("END")
        same(await asyncio.wait_for(process.wait(), 10), 0, said.decode()[-1500:])
        same(said.decode().count("Error: broken on purpose"), 1, said.decode())

        shutil.rmtree(folder + "/my_account")
        easy = os.path.basename(easy)
        await begin(easy)
        await until("api_id: ")
        write("12345")
        await until("api_hash: ")
        write("0123456789abcdef" * 2)
        await log_in()
        same(oct(os.stat(folder + "/my_account/.env").st_mode & 0o777), "0o600")
        await asyncio.sleep(0.5)
        same([row[:2] for row in await exchange(".ping", 1, a, b)], [(1002, "pong")])
        same(await exchange(".ping", 0), [])
        world.post(room, a, ".who")
        await seen(lambda: any(m["message"] == "Team, 2 members" for m in there(room)))
        number = world.say(b, a, "worth keeping")
        world.say(a, b, ".save", reply_to={"_": "messageReplyHeader", "reply_to_msg_id": number})
        await seen(lambda: any(m["message"] == "worth keeping" and m.get("fwd_from") for m in there(a)))
        await seen(lambda: not any(m["message"] == ".save" for m in there(a)))
        picture = os.urandom(5000)
        world.say(b, a, "look", media=telegram.Shown(world.keep("photo", picture, 2)))
        await until("Saved ")
        await until(".jpg")
        with open(said.decode().rsplit("Saved ", 1)[1].split("\n")[0], "rb") as file:
            same(file.read(), picture)
        process.send_signal(signal.SIGINT)
        same(await asyncio.wait_for(process.wait(), 10), 0, said.decode()[-1500:])
        await begin(easy)
        await until("ends the program\n")
        await asyncio.sleep(1)
        same([row[:2] for row in await exchange(".ping", 1, a, b)], [(1002, "pong")])
        os.killpg(process.pid, signal.SIGINT)
        rest = await asyncio.wait_for(process.stdout.read(), 10)
        same((await process.wait(), rest), (0, b""), "Ctrl+C")

        await begin(os.path.basename(more))
        await until("Anna is ready.")
        await until("ends the program\n")
        same([row[:2] for row in await exchange(".ping", 1, a, b)], [(1002, "pong")])
        number = world.say(b, a, "keep this")
        world.say(a, b, ".save", reply_to={"_": "messageReplyHeader", "reply_to_msg_id": number})
        await seen(lambda: any(m["message"] == "keep this" and m.get("fwd_from") for m in there(a)))
        await seen(lambda: not any(m["message"] == ".save" for m in there(a)))
        world.post(room, a, ".watch")
        await seen(lambda: any(m["message"].startswith("New messages of this chat") for m in there(room)))
        await asyncio.sleep(0.3)
        world.post(room, b, "watched")
        await seen(lambda: any(m["message"] == "watched" and m.get("fwd_from") for m in there(a)))
        same([row[:2] for row in await exchange("/order", 1)], [(1002, "What do you want?")])
        same([row[:2] for row in await exchange("tea", 1)], [(1002, "How many times tea?")])
        same([row[:2] for row in await exchange("many", 0)], [])
        same([row[:2] for row in await exchange("3", 1)], [(1002, "3 times tea, thank you!")])
        world.delete(room, [9, 10])
        await until("2 messages were deleted in Team")
        os.killpg(process.pid, signal.SIGINT)
        same(await asyncio.wait_for(process.wait(), 10), 0, said.decode()[-1500:])
        print(f"      {kind} package: good")
    except Exception:
        if process and process.returncode is None:
            os.killpg(process.pid, signal.SIGKILL)
        print((said + await process.stdout.read()).decode()[-3000:])
        raise
    finally:
        if process and process.returncode is None:
            os.killpg(process.pid, signal.SIGKILL)
    return world, program


@test
async def python_package():
    return await package("Python", PYTHON, "easy_check.py", "python/easy.py")


@test
async def javascript_package():
    return await package("JavaScript", os.environ.get("EXAMPLES_NODE", "node"), "easy_check.mjs", "javascript/easy.mjs")


class Talk:
    def __init__(self, folder, script, *more, **env):
        self.folder, self.notes, self.said, self.seen, self.log = folder, collections.defaultdict(list), [], 0, []
        self.command = [PYTHON, *os.environ.get("BOT_RUNNER", "").split(), os.path.join(HERE, script), *more]
        self.env = {**os.environ, "TRUST_KEY": telegram.TRUST, "PYTHONPATH": os.path.join(EXAMPLES, "../packages/python"), "PYTHONUNBUFFERED": "1", "PYTHONDONTWRITEBYTECODE": "1", "USERBOT_API_PROGRAM": os.path.join(HERE, "userbot_api"), "USERBOT_API_FOLDER": folder + "/engine", **env}

    async def start(self):
        self.process = await asyncio.create_subprocess_exec(*self.command, cwd=self.folder, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT, env=self.env, start_new_session=True, limit=1 << 24)
        self.reader = asyncio.create_task(self.read())
        return self

    async def read(self):
        async for line in self.process.stdout:
            line = line.decode().rstrip()
            self.said.append(line)
            if line.startswith("NOTE "):
                name, value = json.loads(line[5:])
                self.notes[name].append(value)
                self.log.append([name, value])

    async def until(self, name, count=1, seconds=20):
        for _ in range(int(seconds * 50)):
            if len(self.notes[name]) >= count:
                return self.notes[name][count - 1]
            if self.process.returncode is not None:
                await self.reader
                if len(self.notes[name]) >= count:
                    return self.notes[name][count - 1]
                break
            await asyncio.sleep(0.02)
        raise Wrong(f"no {name!r} number {count}, only {[n for n, _ in self.log]}, exit code {self.process.returncode}\n" + "\n".join(l for l in self.said if not l.startswith("NOTE "))[-3000:])

    async def end(self):
        if self.process.returncode is None:
            self.process.stdin.write(b"\n")
            try:
                await asyncio.wait_for(self.process.wait(), 20)
            except TimeoutError:
                raise Wrong("the program does not end\n" + "\n".join(self.said[-20:])) from None
        await self.reader
        return self.process.returncode


def robots(name, count=1):
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    bots = [Person(7001 + n, name="Balance", username=f"balance{n or ''}_bot", token=f"{7001 + n}:AAbbccddeeffgghhiijjkkllmmnnooppqqr") for n in range(count)]
    world = World(1)
    world.places = [{"dc": 2, "ip": "149.154.167.41"}]
    [world.add(p) for p in (a, b, c, *bots)]
    counter = Counter(world)
    room, news = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    for one in (a, b, c, *bots):
        one.rooms |= {501, 502}
    everything = {n: True for n in ("change_info", "delete_messages", "ban_users", "invite_users", "pin_messages", "add_admins", "manage_call", "other")}
    world.office.staff[501, 1001] = {"_": "channelParticipantCreator", "user_id": 1001, "admin_rights": {"_": "chatAdminRights", **everything}}
    for bot in bots:
        world.office.staff[501, bot.id] = {"_": "channelParticipantAdmin", "user_id": bot.id, "promoted_by": 1001, "date": 5, "admin_rights": {"_": "chatAdminRights", **everything}}
    folder = os.path.join(RUNS, name)
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)
    for file, data in (("photo.jpg", b"\xff\xd8\xff\xe0" + bytes(500) + b"\xff\xd9"), ("video.mp4", b"\0\0\0\x18ftypmp42" + bytes(900))):
        with open(os.path.join(folder, file), "wb") as out:
            out.write(data)
    return world, counter, folder, a, b, c, bots, room, news


@test
async def bot_like_kurigram():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bot_like_kurigram")
    await world.start()
    talk = await Talk(folder, "bot_check.py", BOT_TOKEN=bot.token).start()
    same(await talk.until("up"), [7001, "balance_bot", True])
    world.say(a, bot, "/start")
    sent = await talk.until("sent")
    number = sent["id"]
    counter.press(a, bot, number, b"add_5")
    await talk.until("same")
    query = counter.press(a, bot, number, b"other")
    await talk.until("press", 2)
    table = "**b** __i__ `c` [Ben](tg://user?id=1002) table"
    entities = [{"_": "messageEntityBold", "offset": 0, "length": 1}, {"_": "messageEntityItalic", "offset": 2, "length": 1}, {"_": "messageEntityCode", "offset": 4, "length": 1}, {"_": "messageEntityMentionName", "offset": 6, "length": 3, "user_id": 1002}]
    first, _ = world.post(room, a, "before it")
    world.post(room, a, "b i c Ben table", entities=entities, reply_to={"_": "messageReplyHeader", "reply_to_msg_id": first})
    await talk.until("repeat")
    question = counter.ask(b, bot, "500")
    await talk.until("results")
    where = counter.choose(question, "one", room)
    counter.press(b, bot, where, b"inline1")
    await talk.until("query edit")
    world.say(a, bot, "/calls")
    await talk.until("calls done", seconds=60)
    pay = max(n for who, n in counter.invoices)
    counter.pay(a, bot, pay)
    await talk.until("paid")
    counter.invoices[bot.id, 0] = {**counter.invoices[bot.id, pay], "payload": telegram.b64(b"bad")}
    refused = counter.pay(a, bot, 0)
    await talk.until("agreed", 2)
    for stopped in (True, False):
        counter.count(bot, _="updateBotStopped", user_id=1002, stopped=stopped)
    other = world.add(Room(503, "Fresh"))
    a.rooms.add(503)
    counter.seat(other, bot, a, "channelParticipantAdmin")
    await talk.until("admins")
    counter.seat(other, bot, a, "channelParticipantBanned")
    await talk.until("member", 2)
    counter.service(a, bot, {"_": "messageActionWebViewDataSentMe", "text": "App", "data": '{"sum": 5}'})
    await talk.until("all", len(talk.notes["all"]) + 1)
    same(await talk.end(), 0)
    with open(folder + "/notes.json", "w") as out:
        json.dump(talk.log, out, ensure_ascii=False, indent=1)
    same(talk.notes["down"], [False])
    as_in_kurigram(talk.notes)
    return world, None


def as_in_kurigram(notes):
    rows = notes["sent"][0]["reply_markup"]["inline_keyboard"]
    same([[b["text"], b["style"], b["callback_data"]] for b in rows[0]], [["Add", "ButtonStyle.SUCCESS", "add_5"], ["Drop", "ButtonStyle.DANGER", "drop_5"], ["Look", "ButtonStyle.PRIMARY", "look"]])
    same([rows[1][0]["url"], rows[2][0]["web_app"]["url"], rows[3][0]["switch_inline_query_current_chat"]], ["https://example.com/?a=1", "https://app.example.com", "500"])
    same(notes["command"], [["start"]])
    same(notes["matches"], [["5"]])
    same([notes["answered"], notes["results"], notes["agreed"]], [[True], [True], [True, True]])
    same([notes["changed"][0]["text"], len(notes["changed"][0]["reply_markup"]["inline_keyboard"])], ["Now add_5 by Anna", 1])
    same("reply_markup" in notes["unmarked"][0], False)
    same(notes["same"][0]["kinds"], ["MessageNotModified", "BadRequest", "RPCError"])
    same(notes["group 0"], ["before it", "b i c Ben table", "Pay 500"])
    word, markdown, html, answered, number = notes["group 22"][0]
    same([len(notes["group 22"]), word, markdown], [1, "table", "**b** __i__ `c` [Ben](tg://user?id=1002) table"])
    same(html, '<b>b</b> <i>i</i> <code>c</code> <a href="tg://user?id=1002">Ben</a> table')
    same([answered["text"], answered["from_user"]["id"], number], ["before it", 1001, 1])
    same([notes["people"], notes["repeat"]], [[[1002]], [markdown]])
    same([q["query"] for q in notes["question"]], ["500"])
    same([notes[n] for n in ("where", "inline text", "inline markup", "query edit")], [[True]] * 4)
    same([[q["invoice_payload"], q["currency"], q["total_amount"], q["from_user"]["id"]] for q in notes["checkout"]], [["pack-100", "XTR", 50, 1001], ["bad", "XTR", 50, 1001]])
    same([[p["invoice_payload"], p["telegram_payment_charge_id"], p["total_amount"]] for p in notes["paid"]], [["pack-100", "charge-1", 50]])
    same([one["chat"]["id"] for one in notes["member"] if one["_"] == "ChatMemberUpdated"], [-BASE - 503] * 2, "a user who blocks the bot is no change of a member")
    joined, left = notes["member"][-2:]
    same([joined["chat"]["id"], joined["new_chat_member"]["status"], joined["new_chat_member"]["user"]["id"], left["new_chat_member"]["status"]], [-1000000000503, "ChatMemberStatus.ADMINISTRATOR", 7001, "ChatMemberStatus.BANNED"])
    same(notes["admins"], [[[7001, "ChatMemberStatus.ADMINISTRATOR"]]])
    same([notes["all"][-1]["web_app_data"]["data"], notes["all"][-1]["service"]], ['{"sum": 5}', "MessageServiceType.WEB_APP_DATA"])
    same([one["command"] for one in notes["commands back"][0]], ["start", "help"])
    formats = notes["send formats"][0]
    same([formats["text"], [e["type"].split(".")[1] for e in formats["entities"]]], ["b i u s sp c\n\nx = 1\n\nl 1.5! - no", ["BOLD", "ITALIC", "UNDERLINE", "STRIKETHROUGH", "SPOILER", "CODE", "PRE", "TEXT_LINK"]])
    failed = {name: found[0]["error"] for name, found in notes.items() if found and isinstance(found[0], dict) and "error" in found[0]}
    same(failed, {"same": "MessageNotModified", "get_user unknown": "PeerIdInvalid", "get_chat unknown": "UsernameNotOccupied", "raw refused": "UsernameNotOccupied", "send empty": "MessageEmpty", "send long": "MessageTooLong", "send unknown": "PeerIdInvalid", "send unknown name": "UsernameNotOccupied", "edits": "MessageNotModified"})
    same(notes["deletes"], [[True, 2, 0]])


@test
async def bots_errors():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bots_errors")
    await world.start()
    world.say(a, bot, "hello")
    talk = await Talk(folder, "bots_check.py", "errors", bot.token).start()
    await talk.until("up")
    usual = ["RPCError"]
    wanted = [
        (400, "MESSAGE_NOT_MODIFIED", "MessageNotModified", "BadRequest"), (400, "MESSAGE_ID_INVALID", "MessageIdInvalid", "BadRequest"), (400, "QUERY_ID_INVALID", "QueryIdInvalid", "BadRequest"),
        (400, "PEER_ID_INVALID", "PeerIdInvalid", "BadRequest"), (400, "USER_ID_INVALID", "UserIdInvalid", "BadRequest"), (400, "USER_IS_BLOCKED", "UserIsBlocked", "BadRequest"),
        (400, "USER_IS_BOT", "UserIsBot", "BadRequest"), (400, "INPUT_USER_DEACTIVATED", "InputUserDeactivated", "BadRequest"), (420, "FLOOD_WAIT_33", "FloodWait", "Flood"),
        (420, "FLOOD_PREMIUM_WAIT_7", "FloodPremiumWait", "Flood"), (420, "FROZEN_METHOD_INVALID", "FrozenMethodInvalid", "Flood"), (403, "CHAT_WRITE_FORBIDDEN", "ChatWriteForbidden403", "ChatWriteForbidden", "BadRequest", "Forbidden"),
        (400, "SOMETHING_NEW_INVALID", "BadRequest"), (500, "SOMETHING_BROKEN", "InternalServerError"), (503, "TIMEOUT_NOW", "ServiceUnavailable"), (406, "AUTH_KEY_DUPLICATED", "AuthKeyDuplicated", "NotAcceptable"),
    ]

    def lost():
        world.sessions.clear()
        world.drop_all()

    def killed():
        [pid] = engines(folder)
        os.kill(pid, signal.SIGKILL)
    for number, (trouble, name) in enumerate(((lost, "InternalServerError"), (killed, "ServiceUnavailable")), 1):
        world.rtt = 2.0
        talk.process.stdin.write(b"link\n")
        await until(lambda: world.calls["messages.exportChatInvite"] == number, "the request has not arrived", 10)
        world.rtt = 0.002
        trouble()
        same(await talk.until("error", number), [name, None, [name, *usual], [True, False]])
    for number, (code, text, name, *above) in enumerate(wanted, 3):
        world.refuse["messages.sendMessage"] = [code, text, 1]
        talk.process.stdin.write(b"go\n")
        found = await talk.until("error", number)
        same(found, [name, int(re.sub(r"\D", "", text)) if name in ("FloodWait", "FloodPremiumWait") else None, [name, *above, *usual], [False, False]])
    same(world.calls["messages.sendMessage"], len(wanted))
    talk.process.stdin.write(b"end\n")
    same(await talk.end(), 0)
    return world, None


@test
async def bots_logged_out():
    world, counter, folder, a, b, c, bots, room, news = robots("bots_logged_out", 3)
    await world.start()
    for bot, text, name in zip(bots, ("SESSION_REVOKED", "USER_DEACTIVATED_BAN", "AUTH_KEY_UNREGISTERED"), ("SessionRevoked", "UserDeactivatedBan", "AuthKeyUnregistered")):
        world.say(a, bot, "hello")
        talk = await Talk(folder, "bots_check.py", "errors", bot.token).start()
        await talk.until("up")
        world.refuse["messages.sendMessage"] = [401, text, 1]
        talk.process.stdin.write(b"go\n")
        same((await talk.until("error"))[2], [name, "Unauthorized", "RPCError"])
        talk.process.kill()
        await talk.process.wait()
    return world, None


async def with_buttons(name, *command):
    world, counter, folder, a, b, c, (bot,), room, news = robots(name)
    await world.start()
    packages = os.path.join(EXAMPLES, "../packages")
    os.makedirs(folder + "/node_modules")
    os.symlink(os.path.join(packages, "javascript"), folder + "/node_modules/telegram-userbot-api")
    env = {**os.environ, "TRUST_KEY": telegram.TRUST, "PYTHONPATH": packages + "/python", "PYTHONDONTWRITEBYTECODE": "1", "USERBOT_API_PROGRAM": os.path.join(HERE, "userbot_api"), "USERBOT_API_FOLDER": folder + "/engine", "API_ID": "12345", "API_HASH": "0123456789abcdef" * 2, "BOT_TOKEN": bot.token}
    shutil.copy(os.path.join(EXAMPLES, command[-1]), folder)
    said = open(os.path.join(folder, "said.txt"), "w")
    program = await asyncio.create_subprocess_exec(*command[:-1], os.path.basename(command[-1]), cwd=folder, env=env, stdin=asyncio.subprocess.DEVNULL, stdout=said, stderr=said)
    return world, counter, a, b, bot, room, program


CONNECT = {
    "Python": ("way.py", """import json, os
from telegram_userbot_api import Client
app = Client("my_bot", bot_token=os.environ["BOT_TOKEN"], **json.loads(os.environ["WAY"]))
with app:
    print(app.me.first_name, json.dumps(app.get_proxy().to_dict()), flush=True)
    app.send_message(1001, "here")
"""),
    "JavaScript": ("way.mjs", """import { Client } from "telegram-userbot-api";
const way = JSON.parse(process.env.WAY);
const app = new Client("my_bot", { botToken: process.env.BOT_TOKEN, proxy: way.proxy, transport: way.transport, testMode: way.test_mode });
await app.start();
console.log(app.me.first_name, JSON.stringify(await app.getProxy()));
await app.sendMessage(1001, "here");
await app.stop();
"""),
}


NODE = os.environ.get("EXAMPLES_NODE", "node")


async def connects(kind, way, world, folder, bot):
    name, text = CONNECT[kind]
    packages = os.path.join(EXAMPLES, "../packages")
    os.makedirs(folder + "/node_modules", exist_ok=True)
    if not os.path.exists(folder + "/node_modules/telegram-userbot-api"):
        os.symlink(os.path.join(packages, "javascript"), folder + "/node_modules/telegram-userbot-api")
    with open(os.path.join(folder, name), "w") as file:
        file.write(text)
    env = {**os.environ, "TRUST_KEY": telegram.TRUST, "PYTHONPATH": packages + "/python", "PYTHONDONTWRITEBYTECODE": "1", "USERBOT_API_PROGRAM": os.path.join(HERE, "userbot_api"), "API_ID": "12345", "API_HASH": "0123456789abcdef" * 2, "BOT_TOKEN": bot.token, "WAY": json.dumps(way)}
    command = PYTHON if kind == "Python" else NODE
    program = await asyncio.create_subprocess_exec(command, name, cwd=folder, env=env, stdin=asyncio.subprocess.DEVNULL, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT)
    words = (await asyncio.wait_for(program.communicate(), 30))[0].decode()
    if program.returncode or "Balance {" not in words:
        raise Wrong(f"{kind} {way}: {words[-2000:]}")
    return json.loads(words[words.index("Balance {") + 8:].split("\n")[0])


@test
async def client_ways():
    world, counter, folder, a, b, c, bots, room, news = robots("client_ways", 2)
    await world.start()
    for bot in bots:
        world.say(a, bot, "hello")
    proxy, link = every_proxy(world, None)["socks5 with a login"]
    await proxy.start()
    kinds = [kind for kind in CONNECT if kind == "Python" or shutil.which(NODE)]
    for kind, first in zip(kinds, bots):
        inside = os.path.join(folder, kind)
        os.makedirs(inside)
        state = await connects(kind, {"proxy": link, "transport": "obfuscated_padded"}, world, inside, first)
        same([state["transport"], state["is_own"], state["is_connected"]], ["obfuscated_padded", True, True], kind)
        assert link not in json.dumps(state), state
        same(world.sent[-1][1]["message"], "here")
    same({there for _, there in world.ways}, {proxy.exit}, "only through the proxy")
    return world, None


@test
async def test_servers():
    world, counter, folder, a, b, c, bots, room, news = robots("test_servers", 2)
    for bot in bots:
        bot.dc = 10002
    await world.start()
    await world.open_place({"dc": 10002, "ip": "149.154.167.40"})
    kinds = [kind for kind in CONNECT if kind == "Python" or shutil.which(NODE)]
    for kind, bot in zip(kinds, bots):
        world.say(a, bot, "hello")
        inside = os.path.join(folder, kind)
        os.makedirs(inside)
        await connects(kind, {"test_mode": True}, world, inside, bot)
        await connects(kind, {"test_mode": True}, world, inside, bot)
    same({dc for dc, _ in world.ways}, {10002}, "only the test servers")
    same(world.calls["auth.importBotAuthorization"], len(kinds), "a login is kept")
    return world, None


async def ended(program, folder):
    program.send_signal(signal.SIGINT)
    await asyncio.wait_for(program.wait(), 20)
    with open(os.path.join(folder, "said.txt")) as file:
        words = file.read()
    if "Traceback" in words or "Error" in words:
        raise Wrong(words[-2000:])


def told_by(bot):
    known = {u["message"]["id"]: u["message"] for u in bot.log if "message" in u}
    return [(number, m["message"]) for number, m in sorted(known.items()) if m.get("out") and m.get("message")]


async def first_answer(world, a, bot, text):
    for _ in range(20):
        world.say(a, bot, text)
        for _ in range(20):
            await asyncio.sleep(0.05)
            if told_by(bot):
                return told_by(bot)[-1]
    raise Wrong(f"no answer to {text}")


async def food(name, *command):
    world, counter, a, b, bot, room, program = await with_buttons(name, *command)
    number, text = await first_answer(world, a, bot, "/start")
    same(text, "What would you like?")
    counter.press(a, bot, number, b"pizza")
    await until(lambda: (number, "Anna gets pizza.") in told_by(bot), "the message is edited")
    same([q["message"] for q in counter.answers.values()], ["Pizza costs 12 stars"])
    counter.press(a, bot, number, b"pay pizza")
    await until(lambda: counter.invoices, "an invoice")
    counter.pay(a, bot, max(n for _, n in counter.invoices))
    await until(lambda: told_by(bot)[-1][1] == "Thank you! Your pizza is on its way.", "thanks")
    question = counter.ask(b, bot, "PAS")
    await until(lambda: question in counter.results, "inline results")
    same([r["id"] for r in counter.results[question]["results"]], ["pasta"])
    where = {"_": "inputBotInlineMessageID64", "dc_id": 2, "owner_id": -10 ** 12 - 501, "id": 7, "access_hash": 5}
    counter.press(b, bot, where, b"pasta")
    await until(lambda: counter.inline, "the message of the inline mode is edited")
    same([one["message"] for one in counter.inline.values()], ["Ben gets pasta."])
    await ended(program, os.path.join(RUNS, name))
    return world, None


@test
async def python_bot():
    return await food("python_bot", PYTHON, "python/buttons.py")


@test
async def javascript_bot():
    if shutil.which(NODE):
        return await food("javascript_bot", NODE, "javascript/buttons.mjs")
    print("      node is not installed here")
    return World(1), None


@test
async def pyrogram_bot():
    world, counter, a, b, bot, room, program = await with_buttons("pyrogram_bot", PYTHON, "python/pyrogram_bot.py")
    number, text = await first_answer(world, a, bot, "/count")
    same(text, "0 for Anna")
    counter.press(a, bot, number, b"set_1")
    await until(lambda: (number, "1 for Anna") in told_by(bot), "one more")
    counter.press(a, bot, number, b"set_0")
    await until(lambda: (number, "0 for Anna") in told_by(bot), "back at nothing")
    last = counter.press(a, bot, number, b"set_0")
    await until(lambda: last in counter.answers, "the alert")
    same([counter.answers[last]["message"], counter.answers[last].get("alert")], ["It is 0 already", True])
    await ended(program, os.path.join(RUNS, "pyrogram_bot"))
    return world, None


ENDS = {"photo": "jpg", "video": "mp4", "document": "bin", "audio": "mp3", "voice": "ogg", "sticker": "webp"}


async def every_method(who):
    import every
    kinds, _, methods, _, _ = shapes.build.read()
    world, counter, folder, a, b, c, (bot,), room, news = robots("every_method_" + who)
    await world.start()
    program = await Program("every_method_" + who, world, LOG_LEVEL="error").start()
    me = await program.login(a)
    robot = User(program, (await program.ask("/login", data={"bot_token": bot.token}))["token"], bot)
    for text in ("one", "two", "three"):
        world.post(room, a, text)
        world.post(news, a, text)
    for person in (a, bot):
        world.say(b, person, "hello")
        world.say(c, person, "hello")
    for person in (me, robot):
        await person.updates(8, limit=3)
    files = {}
    for person in (me, robot):
        send = lambda method, name, data: upload(person, method, {name: (f"{name}.{ENDS[name]}", data)}, chat_id=1002)
        for method, name in (("sendPhoto", "photo"), ("sendVideo", "video"), ("sendDocument", "document"), ("sendAudio", "audio"), ("sendVoice", "voice"), ("sendSticker", "sticker")):
            made = (await send(method, name, os.urandom(2000)))[name]
            files.setdefault(person, {})[name] = (made[-1] if isinstance(made, list) else made)["file_id"]
    fake = every.Everything(world, room)
    await upload(robot, "uploadStickerFile", {"sticker": ("s.webp", os.urandom(500))}, user_id=1002, sticker_format="static")
    await robot("sendMessage", chat_id=1001, text="press", reply_markup=every.KEYS)
    pressed = max(u["message"]["id"] for u in a.log if "message" in u)
    poll = (await me("sendPoll", chat_id=-BASE - 501, question="Which?", options=["yes", "no"]))["message_id"]
    a.lock = bot.lock = telegram.check_password.Lock("secret")
    for method, number in {"clickButton": pressed, "stopPoll": poll, "votePoll": poll}.items():
        every.SPECIAL[method] = {**every.SPECIAL.get(method, {}), "message_id": number, **({"reply_markup": None} if number == poll else {})}
    slow = []
    good, refused = set(), collections.defaultdict(collections.Counter)
    rounds = int(os.environ.get("ROUNDS", "8"))
    left_out = ("logOut", "close", "setProxy", "deleteProxy", *every.LAST)
    plan = [(number, [m for m in methods if m not in left_out]) for number in range(rounds)] + [(number, every.LAST) for number in range(4)]
    person = me if who == "user" else robot
    for fake.round, names in plan:
        for method in names:
            given = every.params(kinds, method, methods[method], files[person], fake.round % 4 > 1)
            try:
                answer = await asyncio.wait_for(person(method, False, **given), 5)
            except asyncio.TimeoutError:
                answer = {"ok": False, "error_code": 0, "description": "no answer"}
                slow.append(method)
            if answer["ok"]:
                good.add(method)
            else:
                refused[method][f"{answer['error_code']} {answer['description']}"] += 1
    with open(os.path.join(HERE, "out", f"every-{who}.json"), "w") as out:
        json.dump({method: dict(all_of_them) for method, all_of_them in refused.items() if method not in good}, out, indent=1, ensure_ascii=False)
    print(f"      {len(good)} of {len(methods)} methods answered")
    same(slow, [], "methods without an answer")
    fake.says_no, claims = True, {}
    for fake.round in (1, 3):
        for method in [m for m in methods if m not in left_out] + list(every.LAST):
            fake.denied.clear()
            answer = await asyncio.wait_for(person(method, False, **every.params(kinds, method, methods[method], files[person], fake.round > 1)), 5)
            if answer["ok"] and answer["result"] is not False and fake.denied:
                claims[method] = [str(answer["result"])[:80], *sorted(set(fake.denied))]
    fake.says_no = False
    noted = ["checkBotUsername", "clickSponsoredMessage", "readChatHistory", "sendChatAction", *(["sendMessageDraft", "sendRichMessageDraft"] if who == "bot" else []), "setOnlineStatus", "viewSponsoredMessage", "viewStories"]
    same(sorted(claims), noted, "only here a no of Telegram means nothing")
    fake.round = 3
    guarded = await person("joinChat", invite_link="https://t.me/+hash1")
    same([guarded["status"], guarded["bot"]["id"], guarded["query_id"]], ["bot_check", 1002, "1"])
    for_bots = {method for method, words in refused.items() if who == "user" and all("only bots can use" in one or "belongs to bots" in one for one in words)}
    same(sorted(set(methods) - good - for_bots - {"logOut", "close", "setProxy", "deleteProxy"}), (["clickButton"] if who == "bot" else []) + ["declineCall", "uploadStickerFile"], "refused every time")
    return world, program


@test
async def every_method_as_user():
    return await every_method("user")


@test
async def every_method_as_bot():
    return await every_method("bot")


def engines(folder, place="/engine", way="share"):
    found = []
    for one in os.listdir("/proc"):
        if one.isdecimal():
            with contextlib.suppress(OSError), open(f"/proc/{one}/cmdline", "rb") as file:
                words = file.read().decode().split("\0")
                if words[1:3] == [way, folder + place]:
                    found.append(int(one))
    return found


@test
async def bots_share_one_engine():
    world, counter, folder, a, b, c, bots, room, news = robots("bots_share_one_engine", 5)
    await world.start()
    tokens = [bot.token for bot in bots]
    one, two = Talk(folder, "bots_check.py", "many", *tokens[:3]), Talk(folder, "bots_check.py", "names", *tokens[3:])
    await asyncio.gather(one.start(), two.start())
    same([await one.until("up"), await two.until("up")], [[7001, 7002, 7003], [7004, 7005]])
    old = engines(folder)
    same(len(old), 1)

    async def talked(word, count):
        for person in (a, b):
            for bot in bots:
                world.say(person, bot, word + person.name)
        for talk, mine in ((one, bots[:3]), (two, bots[3:])):
            await talk.until("told", count * 2 * len(mine))
            same(talk.notes["trouble"], [])
            for name, more in (("got", False), ("told", True)):
                wanted = [[bot.id, word + who, *([f"{bot.id}: {word}{who}"] if more else [])] for bot in mine for who in ("Anna", "Ben")]
                same(sorted(talk.notes[name][-len(wanted):]), sorted(wanted))
    await talked("hello ", 1)
    os.kill(old[0], signal.SIGKILL)
    for bot in bots:
        world.say(a, bot, "while away")
    await one.until("got", 9)
    await two.until("got", 6)
    same(sorted(one.notes["got"][-3:]), [[bot.id, "while away"] for bot in bots[:3]])
    await one.until("told", 9)
    await two.until("told", 6)
    new = engines(folder)
    same([len(new), new == old], [1, False])
    world.say(a, bots[1], "/again")
    same(await one.until("again"), [7002, True])
    await one.until("told", 10)
    one.notes["told"].clear(), two.notes["told"].clear()
    await talked("later ", 1)
    same(engines(folder), new)
    same([await one.end(), one.notes["down"]], [0, [[False] * 3]])
    world.say(a, bots[4], "alone")
    await two.until("told", 5)
    same([await two.end(), two.notes["down"], one.notes["trouble"], two.notes["trouble"]], [0, [[False] * 2], [], []])
    same(engines(folder), new)
    os.kill(new[0], signal.SIGTERM)
    return world, None


@test
async def bots_composed():
    world, counter, folder, a, b, c, bots, room, news = robots("bots_composed", 2)
    await world.start()
    talk = await Talk(folder, "bots_check.py", "compose", *[bot.token for bot in bots]).start()
    await talk.until("up", 2)
    for bot in bots:
        world.say(a, bot, "hi")
    await talk.until("told", 2)
    order = [name for name, value in talk.log if name in ("ready", "got") and (value if name == "ready" else value[0]) == 7001]
    same(order, ["ready", "got"], "a message that came while on_start was at work")
    await asyncio.sleep(0.3)
    talk.process.send_signal(signal.SIGTERM)
    await talk.until("over")
    same([await talk.end(), sorted(talk.notes["up"]), sorted(talk.notes["down"])], [0, [7001, 7002], [7001, 7002]])
    return world, None


@test
async def bots_without_asyncio():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bots_without_asyncio")
    await world.start()
    talk = await Talk(folder, "bots_check.py", "plain", bot.token).start()
    await talk.until("down")
    same(await talk.end(), 0)
    wanted = {"me": 7001, "sent": [True, "**plain** call", "plain call"], "members": [1001, 1002, 1003, 7001], "raw": 7001, "edited": "other", "deleted": True, "down": False}
    same({name: value if name != "members" else sorted(value) for name, value in talk.log if name != "refused"}, wanted)
    same(talk.notes["refused"][0][:2], [400, "MESSAGE_ID_INVALID"])
    return world, None


@test
async def bots_after_a_new_login():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bots_after_a_new_login")
    world.add(Group(77, "Old group", [a, bot]))
    world.ready = {"account.resetAuthorization": lambda *_: False}
    await world.start()
    talk = await Talk(folder, "bots_check.py", "fresh", bot.token, logged_in(world, a)[1]).start()
    await talk.until("reset", seconds=40)
    same(await talk.end(), 0)
    wanted = {"sent": ["Team", "after a new login"], "chat": "News", "channel": ["InputPeerChannel", 501 * 3 + 7001], "group": ["InputPeerChat", None], "person": ["InputPeerUser", 1002 * 7 + 7001],
              "me": ["InputPeerSelf", None], "no channel": ["ChannelInvalid"], "no group": ["ChatIdInvalid"], "no person": ["PeerIdInvalid"], "reset": False}
    same(dict(talk.log), wanted)
    return world, None


@test
async def bots_with_plugins():
    world, counter, folder, a, b, c, (bot,), room, news = robots("bots_with_plugins")
    head = "import json\nfrom telegram_userbot_api.compat import Client, filters\n\ndef note(*given):\n    print('NOTE ' + json.dumps(given), flush=True)\n\n"
    parts = {
        "greet.py": "@Client.on_message(filters.command('hi'))\nasync def greet(client, message):\n    await message.reply('hi there')\n    note('hi', client.me.id)\n",
        "deep/late.py": "@Client.on_message(filters.all, group=5)\ndef late(client, message):\n    note('late', message.text)\n",
        "left_out.py": "@Client.on_message(group=-9)\ndef never(client, message):\n    note('never', 0)\n",
    }
    for name, code in parts.items():
        os.makedirs(os.path.dirname(os.path.join(folder, "parts", name)), exist_ok=True)
        with open(os.path.join(folder, "parts", name), "w") as out:
            out.write(head + code)
    await world.start()
    talk = await Talk(folder, "bots_check.py", "plugins", bot.token, PYTHONPATH=os.path.join(EXAMPLES, "../packages/python") + ":" + folder).start()
    same(await talk.until("groups"), [0])
    await talk.until("connected")
    world.say(a, bot, "/hi")
    await talk.until("late")
    world.say(a, bot, "/end now")
    same(await talk.until("end"), ["end", "now"])
    await asyncio.sleep(0.2)
    same([talk.notes["hi"], talk.notes["late"], talk.notes["never"]], [[7001], ["/hi"], []])
    talk.process.send_signal(signal.SIGINT)
    await talk.until("over")
    same(await talk.end(), 0)
    return world, None


def copied(folder):
    shutil.copytree(os.path.join(EXAMPLES, "../packages"), os.path.join(folder, "packages"))
    os.makedirs(os.path.join(folder, "source", "schema"))
    shutil.copy(os.path.join(EXAMPLES, "../source/schema/api.tl"), os.path.join(folder, "source", "schema"))


def generated(folder):
    copied(folder)
    subprocess.run([sys.executable, os.path.join(folder, "packages", "build.py"), "generate"], check=True)


async def handled(kind, way):
    world, program, solo, a, b, room, news = await piped(f"{kind.lower()}_handlers_{way}")
    await solo.end()
    cleo = world.people[1003]
    folder = solo.home
    copy = os.path.join(folder, "packages")
    generated(folder)
    command = [PYTHON, os.path.join(HERE, "handlers_check.py"), way] if kind == "Python" else [os.environ.get("EXAMPLES_NODE", "node"), os.path.join(HERE, "handlers_check.mjs"), copy + "/javascript/index.js", way]
    if not shutil.which(command[0]):
        print("      not installed here:", kind)
        return world, program
    about = {"TRUST_KEY": telegram.TRUST, "PYTHONPATH": copy + "/python", "PYTHONUNBUFFERED": "1", "PYTHONDONTWRITEBYTECODE": "1", "USERBOT_API_PROGRAM": os.path.join(HERE, "userbot_api")}
    process = await asyncio.create_subprocess_exec(*command, cwd=folder, stdin=asyncio.subprocess.DEVNULL, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT, env={**os.environ, **about}, start_new_session=True)
    said, notes = [], []

    async def read():
        async for line in process.stdout:
            said.append(line.decode())
            if said[-1].startswith("NOTE "):
                notes.append(said[-1][5:].strip().replace("'", '"').replace('", "', '","'))
    reading = asyncio.create_task(read())

    async def until(true, what):
        for _ in range(500):
            if true():
                return
            await asyncio.sleep(0.02)
        raise Wrong(f"{kind} {way}: {what}, sent {[(to.id, q['message']) for to, q in world.sent]}\n{''.join(said)[-3000:]}")

    async def noted(*wanted):
        await until(lambda: len(notes) >= len(wanted), f"no {wanted}, only {notes}")
        await asyncio.sleep(0.03)
        same(sorted(notes), sorted(wanted), f"{kind} {way} notes, {''.join(said)[-1500:]}")
        notes.clear()

    async def sent(*wanted):
        await until(lambda: len(world.sent) >= len(wanted), f"no {wanted}")
        await asyncio.sleep(0.03)
        same(sorted((to.id, q["message"]) for to, q in world.sent), sorted(wanted), f"{kind} {way} sent {''.join(said)[-1500:]}")
        world.sent.clear()

    say = lambda text, who=b, **more: world.say(who, a, text, **more)
    forwarded = lambda who: [u["message"]["message"] for u in who.log if "fwd_from" in u.get("message", {})]
    waits = lambda count: asyncio.sleep(0.25)
    try:
        await noted("ApiError", "ApiError", "TypeError", "TypeError", 'threads True', "up", "start Anna")
        if way == "async":
            say("/listen")
            await sent((1002, "heard"), (1002, "all?"), (1003, "all?"))
            await noted("Bad Request: chat not found")
            say("/no groups"), say("cleo says", cleo)
            await sent((1001, "to me"))
            world.say(a, a, "from me")
            await noted('["/no groups","cleo says"]', "done")
        say("/groups x")
        await noted('first ["groups","x"]', 'second ["groups","x"]', "later gr")
        say("/groups", cleo), say("/key"), say("/zero")
        await noted('KeyError "missing" /key', "zero ZeroDivisionError")
        say("/auto now")
        await sent((1002, "/auto now by Ben"))
        await until(lambda: forwarded(cleo) == ["/auto now"] and forwarded(a) == ["/auto now"] * 2, f"nothing was forwarded {[u['message'] for u in cleo.log]}")
        say("slow one")
        await sent((1002, "found it"), (1002, "slow one!"))
        say("/wrong")
        await noted("ApiError sendMessage of a handler failed: Bad Request: chat not found")
        await sent((1002, "x"))
        for n in range(3):
            world.post(room, b, f"part {n}", grouped_id=9)
        await until(lambda: len([u for u in cleo.log if u["message"]["message"].startswith("part")]) == 3, "the album was not copied")
        people = [b, cleo, *[world.add(Person(2000 + n, f"1555000{2000 + n}", name=f"P{n}")) for n in range(4)]]
        for person in people:
            say("/name", person)
        await sent(*[(p.id, "your name?") for p in people])
        say("/again", people[1], media=telegram.Shown(world.keep("photo", b"x" * 500, 2)), message="")
        for person in people:
            say(person.name, person)
        await sent(*[(p.id, f"and your age, {p.name}?") for p in people])
        for person in people:
            say("33", person)
        await sent(*[(p.id, f"{p.name} is 33") for p in people])
        say("/later")
        await sent((1002, "quick!"), (1002, "There was no answer within 0.3 seconds."), (1002, "again?"))
        say("/no"), say("yes")
        await sent((1002, "thanks"))
        world.tell(a, {"_": "updateChannelUserTyping", "channel_id": 501, "from_id": BEN_HERE, "action": {"_": "sendMessageTypingAction"}})
        world.tell(a, {"_": "updateChannelUserTyping", "channel_id": 501, "from_id": BEN_HERE, "action": {"_": "sendMessageCancelAction"}})
        await noted("typing Ben Team")
        world.tell(a, {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusOnline", "expires": 9}})
        await noted("status Ben online")
        world.delete(room, [3])
        await noted("deleted [3]")
        say("/friend"), say("/add")
        await noted("added")
        await waits(1)
        say("/friend")
        await noted("friend Ben")
        say("/remove")
        await noted("removed")
        await waits(1)
        say("/friend"), say("/once")
        await noted("one more")
        await waits(1)
        say("/extra")
        await noted("extra")
        await waits(1)
        say("/extra"), say("/plugin here"), say("/quick"), say("/deep")
        await sent((1002, "plugin of Anna: /plugin here"), (1002, "Ben & co"), (1002, "deep plugin"))
        world.ready["messages.sendReaction"] = world.wrap(a, [])
        say("/like")
        await until(lambda: len(world.heard) == 5, "not all reactions")
        same(sorted([r.get("emoticon", "") for r in q["reaction"]] + ["big"] * q.get("big", False) for q in world.heard), sorted([["\U0001f44d"], ["\U0001f525", "big"], ["\U0001f601"], ["\u2764"], []]))
        await world.stop()
        await noted("down true" if kind == "JavaScript" else "down True")
        await world.start()
        await noted("up")
        child = int(subprocess.run(["pgrep", "-P", str(process.pid), "userbot_api"], capture_output=True, text=True, check=True).stdout.split()[0])
        os.kill(child, signal.SIGKILL)
        await until(lambda: "Starting it again" in "".join(said), "no new start")
        await noted("up")
        say("/auto again")
        await sent((1002, "/auto again by Ben"))
        world.sent.clear()
        if way == "async":
            say("/end")
        else:
            process.send_signal(signal.SIGTERM)
        same(await asyncio.wait_for(process.wait(), 10), 0, "".join(said)[-1500:])
        await reading
        same([n for n in notes if not n.startswith("over")], ["stop"])
        same(world.sent[-1][1]["message"], "stopping")
        same(any("Traceback" in line or "Exception" in line for line in said), False, "".join(said)[-2500:])
    finally:
        if process.returncode is None:
            os.killpg(process.pid, signal.SIGKILL)
    return world, program


@test
async def python_handlers():
    return await handled("Python", "sync")


@test
async def python_handlers_async():
    return await handled("Python", "async")


@test
async def javascript_handlers():
    return await handled("JavaScript", "sync")


@test
async def javascript_handlers_async():
    return await handled("JavaScript", "async")


@test
async def solo_examples():
    a, b = anna(), ben()
    world, program = await world_and_program("solo_examples", a, b)
    await program.stop()
    for name, command in {"Python": (PYTHON, "python/solo.py"), "JavaScript": (os.environ.get("EXAMPLES_NODE", "node"), "javascript/solo.mjs")}.items():
        if not runs_here(name, command):
            print("      not installed here:", name)
            continue
        folder = os.path.join(program.folder, name)
        about = {"FOLDER": folder, "PROGRAM": os.path.join(HERE, "userbot_api"), "API_ID": "12345", "API_HASH": "0123456789abcdef" * 2, "TRUST_KEY": telegram.TRUST, "PYTHONUNBUFFERED": "1"}
        process = await asyncio.create_subprocess_exec(*command, cwd=EXAMPLES, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.STDOUT, env={**os.environ, **about}, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
        said = b""

        async def until(text):
            nonlocal said
            while text not in said.decode():
                more = await asyncio.wait_for(process.stdout.read(1000), 20)
                if not more:
                    raise Wrong(f"{name}: no {text!r} in {said.decode()[-1500:]}")
                said += more

        try:
            await until("country code: ")
            process.stdin.write(f"+{a.phone}\n".encode())
            await until("Code: ")
            process.stdin.write(b"99999\n")
            await until("the code is wrong.")
            process.stdin.write(world.codes[a.phone][0].encode() + b"\n")
            await until("ends the program\n")
            assert "Logged in as Anna" in said.decode(), said
            before = len(world.sent)
            world.say(b, a, ".ping")
            world.say(a, b, ".ping")
            asked = a.next_id - 1
            for _ in range(400):
                if len(world.sent) > before:
                    break
                await asyncio.sleep(0.02)
            await asyncio.sleep(0.2)
            same([(to.id, q["message"], q["reply_to"]["reply_to_msg_id"]) for to, q in world.sent[before:]], [(b.id, "pong", asked)], name)
            os.killpg(process.pid, signal.SIGINT)
            rest = await asyncio.wait_for(process.stdout.read(), 8)
            same((await process.wait(), rest), (0, b""), name)
            print(f"      without a server in {name}: good")
        finally:
            if process.returncode is None:
                os.killpg(process.pid, signal.SIGKILL)
    program.process = None
    return world, program


DIRECT = {
    "Bash": ("bash", "bash/solo.sh"),
    "PHP": ("php", "php/solo.php"),
    "Ruby": ("ruby", "ruby/solo.rb"),
    "Go": ("go", "run", "go/solo.go"),
    "Java": ("java", "-cp", "java/gson.jar", "java/Solo.java"),
    "C#": ("dotnet", "run", "csharp/solo.cs"),
    "Rust": ("cargo", "run", "-q", "--offline", "--manifest-path", "rust/Cargo.toml", "--bin", "solo"),
    "Python": (PYTHON, "python/solo.py"),
    "JavaScript": (os.environ.get("EXAMPLES_NODE", "node"), "javascript/solo.mjs"),
}


async def direct_example(name, command, world, a, b, program):
    saved = lambda: [u["message"] for u in a.log if u.get("message", {}).get("peer_id", {}).get("user_id") == a.id]
    before = len(saved())
    about = {"FOLDER": os.path.join(program.folder, "home"), "PROGRAM": os.path.join(HERE, "userbot_api"), "TRUST_KEY": telegram.TRUST, "PYTHONUNBUFFERED": "1", "CARGO_HOME": os.environ.get("EXAMPLES_CARGO_HOME", "")}
    out = open(os.path.join(RUNS, "direct.log"), "w+")
    process = subprocess.Popen(command, cwd=EXAMPLES, stdin=subprocess.DEVNULL, stdout=out, stderr=out, env={**os.environ, **about}, start_new_session=True, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
    said = lambda: open(out.name).read()

    async def until(true, what):
        end = time.time() + 50
        while not true():
            if time.time() > end or process.poll() is not None:
                raise Wrong(f"{name}: {what}: {said()[-1500:]}")
            await asyncio.sleep(0.02)

    try:
        await until(lambda: "ends the program" in said(), "does not start")
        assert "Logged in as Anna" in said(), said()
        await until(lambda: len(saved()) == before + 2, "sends nothing")
        assert "without a server" in saved()[-2]["message"] and saved()[-1].get("media"), saved()[-2:]
        sent = len(world.sent)
        world.say(b, a, ".ping")
        world.say(a, b, "no command")
        world.say(a, b, ".ping")
        asked = a.next_id - 1
        await until(lambda: len(world.sent) > sent, "does not answer")
        await asyncio.sleep(0.2)
        same([(to.id, q["message"], q["reply_to"]["reply_to_msg_id"]) for to, q in world.sent[sent:]], [(b.id, "pong", asked)], name)
        os.killpg(process.pid, signal.SIGINT)
        await asyncio.to_thread(process.wait, 10)
        for _ in range(200):
            if subprocess.run(["pgrep", "-g", str(process.pid)], stdout=subprocess.DEVNULL).returncode:
                break
            await asyncio.sleep(0.02)
        else:
            raise Wrong(f"{name}: does not end")
        print(f"      without a server in {name}: good")
    finally:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass


@test
async def direct_examples():
    a, b = anna(), ben()
    world, program = await world_and_program("direct_examples", a, b)
    await program.stop()
    os.mkdir(program.folder + "/home")
    os.rename(program.folder + "/.env", program.folder + "/home/.env")
    login = Terminal("login", "home", folder=program.folder)
    await login.answer("the token of a bot: ", a.phone)
    await login.answer("sent another way): ", "12345")
    await login.until("Logged in: Anna (1001).\n")
    same(await login.end(), 0)
    for name, command in DIRECT.items():
        if runs_here(name, command):
            await direct_example(name, command, world, a, b, program)
        else:
            print("      not installed here:", name)
    program.process = None
    return world, program


async def robot_and_user(name, **settings):
    a, b = anna(), ben()
    bots = [Person(7001 + n, name="Robot", username=f"robot{n}_bot", token=f"{7001 + n}:AAbbccddeeffgghhiijjkkllmmnnooppqqr") for n in range(2)]
    world, program = await world_and_program(name, a, b, *bots, **settings)
    counter = Counter(world)
    room, news = world.add(Room(501, "Team", username="team_room")), world.add(Room(502, "News", broadcast=True))
    for one in (a, b, bots[0]):
        one.rooms |= {501, 502}
    me = await program.login(a)
    robot = User(program, (await program.ask("/login", data={"bot_token": bots[0].token}))["token"], bots[0])
    return world, program, counter, me, robot, a, b, bots, room, news


@test
async def reported_methods():
    world, program, counter, me, robot, a, b, bots, room, news = await robot_and_user("reported_methods")
    office, desk, wrong = world.office, world.office.desk, []
    face = {"photo": ("1.jpg", os.urandom(3000))}

    async def photo_of_a_bot():
        same(await upload(me, "setMyProfilePhoto", face), True)
        await me.refused("removeMyProfilePhoto", 400, "Bad Request: BOT_INVALID", bot_user_id="@robot0_bot")
        same(len(office.photos[1001]), 1, "the own photo stays")
        bots[1].owner, office.photos[7002] = a, [1]
        same(await me("removeMyProfilePhoto", bot_user_id="@robot1_bot"), True)
        same((len(office.photos[1001]), office.photos[7002]), (1, []), "only the bot's photo is gone")

    async def public_photo():
        same(await me("removeMyProfilePhoto", is_public=True), True)
        same((len(office.photos[1001]), office.emptied), (1, [(1001, True)]), "only the public photo is gone")

    async def photo_by_a_bot():
        same(await upload(robot, "setMyProfilePhoto", face), True)
        same(await robot("removeMyProfilePhoto"), True)
        same(office.photos[7001], [])

    async def session_that_is_not_there():
        world.ready = {name: lambda *_: False for name in ("account.resetAuthorization", "account.changeAuthorizationSettings")}
        for method in ("terminateSession", "confirmSession"):
            await me.refused(method, 400, "Bad Request: session not found", session_id="1")
        world.ready = {}

    async def keyboard():
        rows = {"inline_keyboard": [[{"text": "x", "callback_data": "x"}, {"text": "y", "url": "https://x.example"}]]}
        for chat in (1002, TEAM):
            has(await robot("sendMessage", chat_id=chat, text="*kb*", parse_mode="Markdown", reply_markup=rows), {"text": "kb", "reply_markup": rows})
        same("reply_markup" in await robot("sendMessage", chat_id=1002, text="k", reply_markup={"keyboard": [["a"]]}), False, "only inline keyboards are shown")

    async def names():
        same(await me("setMyName", first_name="Anna", last_name="Lee"), True)
        same(await me("setMyName", name="Annika"), True)
        same(await me("getMyName"), {"name": "Annika Lee"}, "the last name stays")
        same(await me("setMyName", name="Ann", last_name="Ray"), True)
        same(await me("getMyName"), {"name": "Ann Ray"})
        same(await me("setMyName", name="Ann", last_name=""), True)
        same(await me("getMyName"), {"name": "Ann"})

    async def usernames():
        await me.refused("setChatUsername", 400, "Bad Request: this username cannot be used.", chat_id="@team_room", username="telegram")
        await me.refused("setChatUsername", 400, "Bad Request: this username is taken.", chat_id="@team_room", username="@ben_b")
        await me.refused("setChatUsername", 400, "Bad Request: chat not found", chat_id="@nobody_here", username="crew_room")

        def invalid(*_):
            raise telegram.Refusal(400, "USERNAME_INVALID")

        world.ready = {"account.toggleUsername": invalid}
        await me.refused("setMyUsernameActive", 400, "Bad Request: this username cannot be used.", username="not_mine")
        world.ready = {}

    async def telegram_says_no():
        world.ready = {"account.toggleConnectedBotPaused": True}
        same(await me("pauseBusinessBot", chat_id="@ben_b"), True)
        world.ready = {name: lambda *_: False for name in ("account.toggleConnectedBotPaused", "messages.setTyping", "messages.updateDialogFilter")}
        world.ready["messages.getDialogFilters"] = {"_": "messages.dialogFilters", "filters": []}
        same(await me("pauseBusinessBot", chat_id="@ben_b"), False)
        same(await me("raw/account.toggleConnectedBotPaused", peer="@ben_b", paused=True), False)
        same(await robot("sendChatAction", chat_id=1002, action="typing"), True, "a no means nothing here")
        await me.refused("createChatFolder", 400, "Bad Request: Telegram did not save the folder.", name="Work", include_groups=True)
        world.ready = {}

    async def bot_without_parameter():
        has(await me("startBot", chat_id="@robot0_bot"), {"text": "/start", "chat": {"id": 7001}, "outgoing": True})
        same((desk.started, world.sent[-1][1]["message"]), ([], "/start"))
        has(await me("startBot", chat_id=7001, start_parameter="ref7"), {"text": "/start", "chat": {"id": 7001}})
        same(desk.started, ["ref7"])
        await me.refused("startBot", 400, "Bad Request: this is not a bot.", chat_id=1002)

    for point in (photo_of_a_bot, public_photo, photo_by_a_bot, session_that_is_not_there, keyboard, names, usernames, telegram_says_no, bot_without_parameter):
        try:
            await point()
        except Wrong as e:
            wrong.append(f"{point.__name__}: {str(e)[:300]}")
    same(wrong, [], "points of the report")
    return world, program


@test
async def hidden_edits():
    world, program, counter, me, robot, a, b, bots, room, news = await robot_and_user("hidden_edits")
    bot = bots[0]

    def edit(owner, number, other, sender, text, **more):
        m = {"_": "message", "id": number, "peer_id": {"_": "peerUser", "user_id": other.id}, "from_id": {"_": "peerUser", "user_id": sender.id}, "date": int(world.time()), "edit_date": int(world.time()), "message": text, "edit_hide": True, **more}
        world.push(owner, world.wrap(owner, [world.record(owner, {"_": "updateEditMessage", "message": m})], [other, owner]))

    fire = {"_": "messageReactions", "results": [{"_": "reactionCount", "reaction": FIRE, "count": 2}]}
    world.say(bot, a, "first")
    number = (await me.updates(1))[0]["message"]["message_id"]
    edit(a, number, bot, bot, "second")
    edited = (await me.updates(1))[0]["edited_message"]
    has(edited, {"message_id": number, "text": "second", "edit_hidden": True})
    assert abs(edited["edit_date"] - world.time()) < 20, edited
    edit(a, number, bot, bot, "second", reactions=fire, views=5, forwards=1)
    edit(a, number, bot, bot, "third", reactions=fire)
    has((await me.updates(1))[0]["edited_message"], {"text": "third"})
    keyboard = {"_": "replyInlineMarkup", "rows": [{"_": "keyboardInlineButtonRow", "buttons": [{"_": "keyboardInlineButton", "text": "x", "type": {"_": "inlineButtonTypeCallback", "data": telegram.b64(b"x")}}]}]}
    edit(a, number, bot, bot, "third", reply_markup=keyboard)
    has((await me.updates(1))[0]["edited_message"], {"text": "third", "reply_markup": {"inline_keyboard": [[{"text": "x", "callback_data": "x"}]]}})
    n, _ = world.post(room, b, "in the room")
    await me.updates(1)
    world.edit(room, n, "changed in the room", hidden=True)
    world.edit(room, n, "changed in the room", hidden=True)
    has((await me.updates(1))[0]["edited_message"], {"message_id": n, "text": "changed in the room"})
    same(await me.updates(1, 1), [], "the same text again is no edit")
    for number in range(500):
        world.post(room, b, f"{number} " + "x" * 900)
    await me.updates(500)
    world.edit(room, n, "changed in the room", hidden=True)
    same(await me.updates(1, 1), [], "remembered after half a megabyte of other messages")
    await program.stop()
    await program.start()
    world.edit(room, n, "after a restart", hidden=True)
    has((await me.updates(1))[0]["edited_message"], {"message_id": n, "text": "after a restart", "edit_unconfirmed": True})
    world.edit(room, n, "after a restart", hidden=True)
    world.edit(room, n, "and again", hidden=True)
    found = (await me.updates(1))[0]["edited_message"]
    same((found["text"], "edit_unconfirmed" in found), ("and again", False))
    world.edit(room, n, "for all to see")
    found = (await me.updates(1))[0]["edited_message"]
    same((found["text"], "edit_hidden" in found, "edit_unconfirmed" in found), ("for all to see", False, False))
    while await robot.updates(1, 1):
        pass

    def react(number, sender, text, **more):
        m = {"_": "message", "id": number, "peer_id": {"_": "peerChannel", "channel_id": room.id}, "from_id": {"_": "peerUser", "user_id": sender.id}, "date": int(world.time()), "edit_date": int(world.time()), "edit_hide": True, "message": text, "reactions": fire, **more}
        world.tell_room(room, world.record(room, {"_": "updateEditChannelMessage", "message": m}))

    page = {"_": "messageMediaWebPage", "webpage": {"_": "webPage", "id": 5, "url": "https://x.example/", "display_url": "x.example", "hash": 0, "title": "X"}}
    sent = await robot("sendMessage", chat_id=TEAM, text="never edited")
    linked = await robot("sendMessage", chat_id=TEAM, text="look: https://x.example")
    keys = await robot("sendMessage", chat_id=TEAM, text="with keys", reply_markup={"inline_keyboard": [[{"text": "x", "callback_data": "x"}]]})
    said, _ = world.post(room, b, "said by Ben")
    has((await robot.updates(1))[0]["message"], {"message_id": said})
    react(sent["message_id"], bot, "never edited")
    react(linked["message_id"], bot, "look: https://x.example", media=page)
    react(keys["message_id"], bot, "with keys", reply_markup=keyboard)
    react(said, b, "said by Ben")
    react(3, b, "older than the bot's login")
    react(4, bot, "sent by the bot long ago")
    same(await robot.updates(1, 2), [], "a reaction is no edit")
    react(5, bots[1], "by another bot")
    has((await robot.updates(1))[0]["edited_message"], {"message_id": 5, "text": "by another bot", "edit_hidden": True, "edit_unconfirmed": True})
    react(5, bots[1], "by another bot")
    react(5, bots[1], "changed by another bot")
    found = (await robot.updates(1))[0]["edited_message"]
    same((found["text"], "edit_unconfirmed" in found), ("changed by another bot", False))
    react(said, b, "really edited", edit_hide=False)
    found = (await robot.updates(1))[0]["edited_message"]
    same((found["text"], "edit_hidden" in found), ("really edited", False))
    world.say(a, bot, "to the bot")
    number = (await robot.updates(1))[0]["message"]["message_id"]
    edit(bot, number, a, a, "to the bot")
    edit(bot, number, a, a, "a new text")
    has((await robot.updates(1))[0]["edited_message"], {"message_id": number, "text": "a new text"})
    same(await robot.updates(1, 1), [])
    return world, program


@test
async def poll_votes():
    world, program, counter, me, robot, a, b, bots, room, news = await robot_and_user("poll_votes")
    paper = lambda *numbers: [telegram.b64(str(n).encode()) for n in numbers]

    def vote(who, *numbers):
        counter.qts[7001] = counter.qts.get(7001, 0) + 1
        counter.tell(bots[0], {"_": "updateMessagePollVote", "poll_id": 2 ** 60, "peer": who, "options": paper(*numbers), "positions": list(numbers), "qts": counter.qts[7001]})

    vote({"_": "peerUser", "user_id": 1002}, 0, 2)
    has((await robot.updates(1))[0]["poll_answer"], {"poll_id": str(2 ** 60), "user": {"id": 1002, "first_name": "Ben"}, "option_ids": [0, 2], "option_persistent_ids": paper(0, 2)})
    vote({"_": "peerChannel", "channel_id": 502})
    got = (await robot.updates(1))[0]["poll_answer"]
    has(got, {"voter_chat": {"id": NEWS}, "option_ids": []})
    same("user" in got, False)
    same(await robot("getUpdates", offset=robot.offset, timeout=0, allowed_updates=["message"]), [])
    vote({"_": "peerUser", "user_id": 1002}, 1)
    same(await robot("getUpdates", offset=robot.offset, timeout=1, allowed_updates=["message"]), [], "not wanted")
    return world, program


@test
async def level_from_outside():
    a = anna()
    world = World(1)
    world.add(a)
    await world.start()
    program = Program("level_from_outside", world)
    os.remove(program.folder + "/.env")
    level = lambda text: collections.Counter(re.findall(r"\] ([A-Z]+) : ", text))
    for number, (given, inside, wanted) in enumerate([("DEBUG", "", {"DEBUG", "INFO"}), ("notice", "", set()), ("notice", "LOG_LEVEL=info\n", {"INFO"}), ("loud", "", {"INFO", "WARNING"})]):
        folder = f"data{number}"
        os.makedirs(f"{program.folder}/{folder}")
        with open(f"{program.folder}/{folder}/.env", "w") as out:
            out.write(inside)
        os.environ.pop("TEST_LOG", None)
        solo = await Piped("level_from_outside", folder=folder).start(LOG_LEVEL=given)
        await solo.ask("admin/checkProxy", proxy="socks5://127.0.0.1:9")
        await solo.end()
        text = open(f"{program.folder}/{folder}/userbot_api.log").read()
        same(set(level(text)) - {"NOTICE"}, wanted, f"levels in the log with LOG_LEVEL={given} outside and {inside!r} inside")
        same("LOG_LEVEL=loud" in text, given == "loud", "the wrong value is named")
    return world, None


@test
async def reader_gone():
    world, program, solo, a, b, room, news = await piped("reader_gone")
    blocked(True)
    for n in range(3):
        solo.write(json.dumps({"id": 900 + n, "account": 1001, "method": "sendMessage", "params": {"chat_id": "me", "text": f"never {n}"}}))
    await asyncio.sleep(1)
    began = time.time()
    solo.process.stdin.close()
    await asyncio.wait_for(solo.process.wait(), 12)
    print(f"      without a network it ends {time.time() - began:.1f}s after its input")
    assert time.time() - began < 6, "it stays too long"
    blocked(False)
    for keep_reading in (False, True):
        solo = await Piped("reader_gone", 1001).start()
        await solo.ask("getMe")
        world.rtt = 1.0
        solo.write(json.dumps({"id": 950, "account": 1001, "method": "sendMessage", "params": {"chat_id": "me", "text": f"late {keep_reading}"}}))
        await asyncio.sleep(0.2)
        began = time.time()
        solo.process.stdin.close()
        if not keep_reading:
            solo.process._transport.get_pipe_transport(1).close()
        await asyncio.wait_for(solo.process.wait(), 12)
        if keep_reading:
            await solo.reader
            has(solo.odd[-1], {"id": 950, "ok": True})
        world.rtt = 0.002
    return world, None


@test
async def calm_retries():
    a, b = anna(), ben()
    world, program = await world_and_program("calm_retries", a, b)
    me = await program.login(a)
    await me("getMe")
    await world.stop()
    world.drop_all()
    counts, before = [], program.log().count("Connection refused (os error 111)\n")
    for _ in range(8):
        await asyncio.sleep(5)
        now = program.log().count("cannot be used over IPv")
        counts.append(now - before)
        before = now
    print(f"      tries in every 5 seconds without a network: {counts}")
    assert counts[0] <= 30 and max(counts[1:]) <= 12 and sum(counts[-3:]) <= 18 and sum(counts[5:]) < sum(counts[2:5]) < sum(counts[:2]), counts
    await world.start()
    began = time.time()
    has(await me("sendMessage", chat_id="me", text="here again"), {"text": "here again"})
    print(f"      a message goes out {time.time() - began:.1f}s after the network is back")
    assert time.time() - began < 2
    return world, program


@test
async def faulty_proxy():
    a, b = anna(), ben()
    world, program, found, _ = await with_proxies("faulty_proxy", (a, b))
    (good, good_link), (bad, bad_link) = found["socks5"], found["http"]
    await good.start()
    await bad.start()
    await program.start()
    me = await program.login(a)
    await me("sendMessage", chat_id="me", text="direct")
    bad.astray = telegram.HOMES[4]
    for world.strays, words, rest in (("refused", "it leads to another data center than 2", 25), ("welcome", "it leads to data center 4 instead of 2", 14)):
        same(await me("setProxy", proxy=bad_link), True)
        await asyncio.sleep(rest)
        for path, wanted in (("getMe", 503), ("getUpdates", 200), ("sendMessage", 503), ("raw/help.getNearestDc", 503)):
            answer = await asyncio.wait_for(me(path, False, timeout=0, chat_id="me", text="x"), 40)
            same(answer.get("error_code", 200) in (wanted, 503), True, f"{path}: {answer}")
        assert words in program.log(), "the log does not name the reason"
        same("Telegram refuses this login" in program.log(), False)
        same(await me("deleteProxy"), True)
        has(await me("sendMessage", chat_id="me", text="direct again"), {"text": "direct again"})
    for link in (good_link, None):
        await me("setProxy", proxy=bad_link)
        await asyncio.sleep(3)
        began = time.time()
        same(await (me("setProxy", proxy=link) if link else me("deleteProxy")), True)
        has(await me("sendMessage", chat_id="me", text="works again"), {"text": "works again"})
        print(f"      works {time.time() - began:.1f}s after the change")
        assert time.time() - began < 3
    await me("setProxy", proxy=good_link)
    key = next(k for k in world.keys.values() if k.person is a)
    key.dead = True
    world.drop_all()
    for _ in range(300):
        answer = await me("getMe", False)
        if answer.get("error_code") == 401:
            break
        await asyncio.sleep(0.1)
    has(answer, {"error_code": 401})
    key.dead = False
    began = time.time()
    same(await me("reconnect"), True)
    has(await me("sendMessage", chat_id="me", text="the login is back"), {"text": "the login is back"})
    assert time.time() - began < 3, "reconnect does not try the refused login at once"
    return world, program


def refusals(world, exits, answers, only_logins=False):
    count, usual = itertools.count(), telegram.Conn.packet

    def packet(self, packet):
        if self.exit() not in exits or only_logins and packet[:8] == bytes(8):
            return usual(self, packet)
        answer = answers[next(count) % len(answers)]
        world.calls["refused way"] += 1
        self.write(struct.pack("<i", answer)) if answer else self.transport.close()
    telegram.Conn.packet = packet
    return lambda: setattr(telegram.Conn, "packet", usual)


@test
async def refused_proxy():
    a, b = anna(), ben()
    world, program, found, _ = await with_proxies("refused_proxy", (a, b))
    (bad, bad_link), (good, good_link) = found["mtproxy"], found["socks4"]
    await bad.start()
    await good.start()
    await program.start()
    me = await program.login(a)
    await me("getMe")
    place = "mtproxy://127.0.0.1:4008"
    write = ("sendMessage", {"chat_id": "me", "text": "never sent"})
    for answers, reason, more in (((-429,), "Telegram refused the connection with code -429 because too many come from this address.", [write]), ((-404, 0), "", []), ((-404,), "code -404", [write, ("getMe", {}), ("raw/help.getNearestDc", {})])):
        stop = refusals(world, {bad.exit, good.exit}, answers)
        same(await me("setProxy", proxy=[bad_link, good_link] if answers == (-404,) else bad_link), True)
        began = time.time()
        for answer in await asyncio.gather(*(me(method, False, **params) for method, params in [("raw/help.getNearestDc", {}), *more])):
            same((answer.get("error_code"), place in str(answer), reason in str(answer)), (503, True, True), str(answer))
        print(f"      {answers} is told after {time.time() - began:.1f}s")
        assert time.time() - began < 17, "the reason comes too late"
        began = time.time()
        has(await me("raw/help.getNearestDc", False), {"error_code": 503})
        assert time.time() - began < 4, "later requests wait again"
        stop()
        same(await me("deleteProxy"), True)
        has(await me("sendMessage", chat_id="me", text="direct again"), {"text": "direct again"})
    same([q["message"] for _, q in world.sent if q.get("message") == "never sent"], [])
    stop = refusals(world, {bad.exit}, (-429,), only_logins=True)
    good.delay = 0.3
    before = world.calls["refused way"]
    same(await me("setProxy", proxy=[bad_link, good_link]), True)
    began = time.time()
    has(await me("sendMessage", chat_id="me", text="over the other one"), {"text": "over the other one"})
    print(f"      the other proxy is used after {time.time() - began:.1f}s")
    assert world.calls["refused way"] > before and time.time() - began < 17
    has(await me("getProxy"), {"current": "socks4://127.0.0.1:4001"})
    same(await me("deleteProxy"), True)
    await program.change(PUBLIC="yes", PROXY=bad_link)
    for _ in range(3):
        answer = await me("raw/help.getNearestDc", False)
        same((answer.get("error_code"), "4008" in str(answer), "over the proxy of this server" in str(answer)), (503, False, True), str(answer))
    stop()
    return world, program


@test
async def delivered_unanswered():
    a, b = anna(), ben()
    world, program, found, _ = await with_proxies("delivered_unanswered", (a, b))
    proxy, link = found["socks5"]
    await proxy.start()
    await program.start()
    me = await program.login(a)
    unknown = {"error_code": 500, "parameters": {"outcome_unknown": True}}
    texts = []

    def write(name):
        texts.append(name)
        return asyncio.create_task(me("sendMessage", False, chat_id="me", text=name))

    async def ends(way, trouble):
        has(await write(f"{way} works"), {"ok": True})
        proxy.is_mute = True
        waiting = [write(f"{way} {i}") for i in range(3)]
        await asyncio.sleep(1)
        proxy.is_mute = False
        began, stop = time.time(), await trouble()
        for answer in await asyncio.gather(*waiting):
            has(answer, unknown)
        print(f"      {way}: told after {time.time() - began:.1f}s")
        return stop

    async def refused():
        stop = refusals(world, {proxy.exit}, (-404,))
        world.drop_all()
        return stop

    async def moved():
        same(await me("deleteProxy"), True)
    same(await me("setProxy", proxy=link, transport="intermediate"), True)
    stop = await ends("refused", refused)
    answer = await me("sendMessage", False, chat_id="me", text="never sent")
    same((answer["error_code"], "parameters" in answer), (503, False), answer)
    stop()
    same(await me("setProxy", proxy=link, transport="default"), True)
    await ends("moved", moved)
    has(await write("the end"), {"ok": True})
    same([q["message"] for _, q in world.sent if q["_"] == "messages.sendMessage"], texts, "every message once")
    return world, program


@test
async def barred_proxy():
    a, b = anna(), ben()
    world, program, found, _ = await with_proxies("barred_proxy", (a, b))
    names = {"socks5 with a login": ("me%40home", "me"), "http with a login": ("me%40home", "me"), "mtproxy": (KEY.hex(), KEY[::-1].hex()), "mtproxy disguised": (KEY.hex(), KEY[::-1].hex()), "web": (KEY.hex(), KEY[::-1].hex())}
    for name in [*names, "socks4"]:
        await found[name][0].start()
    await program.start()
    me = await program.login(a)
    write = lambda text, **more: me("sendMessage", False, chat_id="me", text=text, **more)

    async def told(name, most, reason=""):
        began = time.time()
        for answer in await asyncio.gather(me("raw/help.getNearestDc", False), write("never sent")):
            has(answer, {"error_code": 503, "parameters": {"proxy_refused": True}})
            assert reason in answer["description"] and "over " in answer["description"], answer
        took = time.time() - began
        print(f"      {name} is told after {took:.1f}s: {answer['description']}")
        assert took < most, "the reason comes too late"
        began = time.time()
        has(await write("never sent"), {"error_code": 503, "parameters": {"proxy_refused": True}})
        assert time.time() - began < 2, "later requests wait again"
    for name, (right, wrong) in names.items():
        proxy, link = found[name]
        for proxy.is_silent in (False, True)[:1 + ("mtproxy" in name)]:
            same(await me("setProxy", proxy=link.replace(right, wrong)), True)
            await told(name, 13 if name == "mtproxy" or name == "mtproxy disguised" and not proxy.is_silent else 3, "username and password" if "login" in name else "secret")
            proxy.is_silent = False
            same(await me("setProxy", proxy=link), True)
            began = time.time()
            has(await write("works"), {"ok": True})
            assert time.time() - began < 3, "the right one takes too long"
    proxy, link = found["socks5 with a login"]
    began = time.time()
    same(await me("setProxy", proxy=[link.replace("me%40home", "me"), found["socks4"][1]]), True)
    has(await write("works"), {"ok": True})
    print(f"      the other proxy is used after {time.time() - began:.1f}s")
    assert time.time() - began < 4
    same(await me("setProxy", proxy=link), True)
    has(await write("works"), {"ok": True})
    proxy.login = ("somebody", "else")
    world.drop_all()
    await asyncio.sleep(1)
    await told("a login that is no longer good", 5, "username and password")
    proxy.login = LOGIN
    await asyncio.sleep(10)
    has(await write("works"), {"ok": True})
    same({q["message"] for _, q in world.sent if q["_"] == "messages.sendMessage"}, {"works"})
    found["mtproxy"][0].is_silent = True
    checked = await me("checkProxy", proxy=found["mtproxy"][1].replace(KEY.hex(), KEY[::-1].hex()))
    has(checked[0], {"is_working": False, "error": "Telegram did not answer in time; its secret may be wrong."})
    world.log[:] = [line for line in world.log if "the greeting does not know the secret" not in line]
    return world, program


@test
async def start_without_a_way():
    a, b = anna(), ben()
    world, _, found, _ = await with_proxies("start_without_a_way", (a, b))
    world.places = [{"dc": 2, "ip": "149.154.167.41"}]
    home = os.path.join(RUNS, "start_without_a_way")
    (socks, login), (hidden, secret) = found["socks5 with a login"], found["mtproxy"]
    hidden.is_silent, up = True, set() if shutil.which(NODE) else {"JavaScript"}
    for proxy in (socks, hidden):
        await proxy.start()

    async def tries(way, command):
        folder = f"{home}/{way}"
        os.makedirs(folder)
        _, text = logged_in(world, a)
        talk = Talk(folder, *command, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        if way == "JavaScript":
            os.makedirs(folder + "/node_modules")
            os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, command[0]), folder)]
        await talk.start()

        async def begin(**given):
            count = len(talk.notes["start"])
            talk.process.stdin.write(json.dumps({"folder": "one", **given}).encode() + b"\n")
            return await talk.until("start", count + 1, seconds=60)
        name, problem, _ = await begin(session_string=text)
        same((name, problem), ("Anna", None), way)
        for given, reason, most in ((login.replace("me%40home", "me"), "it refused the username and password", 5), (secret.replace(KEY.hex(), KEY[::-1].hex()), "its secret may be wrong", 15)):
            for more in ({}, {"session_string": text}) if way != "layer" else ({"session_string": text},):
                name, problem, took = await begin(proxy=given, **more)
                same((name, problem and reason in problem[1], problem and problem[2]), (None, True, True), f"{way}: {problem}")
                assert took < most, f"{way}: told after {took} s"
                print(f"      {way}: {took:.1f}s, {problem[0]}: {problem[1]}")
        refused = login.replace("me%40home", "me")
        if way == "layer":
            await begin(proxy=refused, session_string=text)
            name, problem, _ = await begin(session_string=text)
            same((name, problem), ("Anna", None), "without proxy= there is none, as in Pyrogram")
        else:
            for first in (["delete_proxy"], ["set_proxy", login]):
                await begin(proxy=refused)
                name, problem, _ = await begin()
                same((name, problem and problem[2]), (None, True), f"{way}: the saved proxy is still used")
                name, problem, _ = await begin(first=first)
                same((name, problem), ("Anna", None), f"{way}: {first[0]}")
                name, problem, _ = await begin()
                same((name, problem), ("Anna", None), f"{way}: after {first[0]}")
        name, problem, _ = await begin(proxy=login, session_string=text)
        same((name, problem), ("Anna", None), way)
        up.add(way)
        if way != "layer":
            await until(lambda: len(up) == 3, "the others are as far", 90)
            socks.server.close()
            name, problem, took = await begin(proxy=login)
            same((name, problem), ("Anna", None), "without a network the program goes on trying")
            assert any("There is no connection to Telegram yet." in line for line in talk.said), talk.said
        talk.process.stdin.close()
        await talk.process.wait()
    ways = {"package": ["start_check.py", "telegram_userbot_api"], "layer": ["start_check.py", "telegram_userbot_api.compat"], **({"JavaScript": ["start_check.mjs"]} if shutil.which(NODE) else {})}
    await asyncio.gather(*(tries(*one) for one in ways.items()))
    return world, None


@test
async def every_call():
    world, counter, folder, *_ = robots("every_call")
    talk = await Talk(folder, "calls_check.py").start()
    for name, least in (("hints", 2000), ("calls", 600)):
        wrong, count = await talk.until(name)
        same(wrong, [], name)
        assert count > least, f"only {count} {name}"
    same(await talk.end(), 0)
    if shutil.which(NODE):
        os.makedirs(folder + "/node_modules")
        os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
        talk = Talk(folder, "calls_check.mjs")
        talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, "calls_check.mjs"), folder)]
        await talk.start()
        wrong, count = await talk.until("calls")
        same([wrong, await talk.end()], [[], 0])
        assert count > 600, f"only {count} calls"
    return world, None


@test
async def unknown_outcome():
    world, counter, folder, a, b, c, (bot,), room, news = robots("unknown_outcome")
    await world.start()

    def slowly(rtt):
        world.rtt = rtt

    async def cut_off(before):
        await until(lambda: world.calls["messages.exportChatInvite"] > before, "the request does not arrive")
        slowly(0.002)
        world.sessions.clear()
        world.drop_all()

    program = await Program("unknown_outcome/server", world).start()
    me = await program.login(b)
    world.office.staff[501, 1002] = world.office.staff[501, 1001]
    await me("getChat", chat_id="@team_room")
    slowly(2.0)
    answer, _ = await asyncio.gather(me("createChatInviteLink", False, chat_id="@team_room"), cut_off(0))
    has(answer, {"ok": False, "error_code": 500, "parameters": {"outcome_unknown": True}})
    await program.stop()
    for number, script in enumerate(["calls_check.py"] + ["calls_check.mjs"] * bool(shutil.which(NODE))):
        _, text = logged_in(world, a)
        talk = Talk(folder, script, text, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        if script.endswith(".mjs"):
            os.makedirs(folder + "/node_modules")
            os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, script), folder)]
        await talk.start()
        await talk.until("slow")
        slowly(3.0)
        before = len(world.sent)
        talk.process.stdin.write(b"\n")
        if script.endswith(".mjs"):
            await talk.until("kill")
            [pid] = engines(folder, "/killed", "pipe")
            os.kill(pid, signal.SIGKILL)
        found = await talk.until("killed", seconds=30)
        same([one[:2] for one in found], [[True, True]] * 3, found)
        assert all("unknown whether" in one[2] for one in found), found
        slowly(0.002)
        talk.process.stdin.write(b"\n")
        same(await talk.until("after", seconds=30), "after")
        same([m["message"] for _, m in world.sent[before:]].count("after"), 1)
        await talk.until("slow", 2)
        slowly(2.0)
        before = world.calls["messages.exportChatInvite"]
        talk.process.stdin.write(b"\n")
        await cut_off(before)
        found = await talk.until("cut", seconds=30)
        same(found[:2] if isinstance(found, list) else found, [True, True], found)
        await talk.process.wait()
        await talk.reader
        same([line for line in talk.said if "Pipe" in line or "ignored" in line], [], "printed at the end")
        for key in [k for k in world.keys.values() if k.person is a]:
            key.dead = True
    return world, None


@test
async def early_messages():
    a, b = anna(), ben()
    world = World(1)
    [world.add(p) for p in (a, b)]
    await world.start()
    home, usual = os.path.join(RUNS, "early_messages"), world.answer
    shutil.rmtree(home, ignore_errors=True)
    said = {"Which size?": ("x", "M"), "Quick?": ("y", "z")}

    def answer(session, q):
        before, after = said.get(q.get("message"), (None, None)) if q["_"] == "messages.sendMessage" else (None, None)
        if before:
            world.say(b, a, before)
        found = usual(session, q)
        if before:
            world.say(b, a, after)
        return found
    world.answer = answer
    for script, way in [("order_check.py", way) for way in ("usual", "threads", "later")] + [("order_check.mjs", way) for way in ("usual", "later")] * bool(shutil.which(NODE)):
        folder, name = f"{home}/{script[-2:]}_{way}", f"{script} {way}"
        os.makedirs(folder)
        key, text = logged_in(world, a)
        talk = Talk(folder, script, text, way, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        if script.endswith(".mjs"):
            os.makedirs(folder + "/node_modules")
            os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, script), folder)]
        await talk.start()
        await talk.until("up")
        for late in (0, 0.6):
            talk.notes.clear()
            world.late_answers = {"messages.sendMessage": late} if late else {}
            world.say(b, a, "order")
            same([await talk.until("asked"), (await talk.until("got"))[1]], ["M", "x"], f"{name}: the answer to a question that is told after {late} s")
        talk.notes.clear()
        world.late_answers = {"messages.sendMessage": 3}
        began = time.time()
        world.say(b, a, "hurry")
        same(await talk.until("hurried"), "TimeoutError", name)
        same(sorted([(await talk.until("got", n))[1] for n in (1, 2)]), ["y", "z"], f"{name}: nothing is held back after the time is over")
        assert time.time() - began < 2.5, f"{name}: {time.time() - began:.1f}s"
        talk.notes.clear()
        world.late_answers, world.refuse["messages.sendMessage"] = {}, [400, "CHAT_WRITE_FORBIDDEN", 1]
        world.say(b, a, "hurry")
        same((await talk.until("hurried")) in ("Forbidden", "BadRequest", "ApiError"), True, name)
        same(await talk.end(), 0, "\n".join(talk.said[-20:]))
        key.dead = True
    return world, None


@test
async def one_after_the_other():
    a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
    world = World(1)
    [world.add(p) for p in (a, b, c)]
    await world.start()
    home = os.path.join(RUNS, "one_after_the_other")
    shutil.rmtree(home, ignore_errors=True)
    for script, way in [("order_check.py", way) for way in ("usual", "threads", "later", "closed")] + [("order_check.mjs", way) for way in ("usual", "later")] * bool(shutil.which(NODE)):
        folder = f"{home}/{script[-2:]}_{way}"
        os.makedirs(folder)
        key, text = logged_in(world, a)
        talk = Talk(folder, script, text, way, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        if script.endswith(".mjs"):
            os.makedirs(folder + "/node_modules")
            os.symlink(os.path.join(EXAMPLES, "../packages/javascript"), folder + "/node_modules/telegram-userbot-api")
            talk.command[:2] = [NODE, shutil.copy(os.path.join(HERE, script), folder)]
        await talk.start()
        await talk.until("up")
        for who, word in ((b, "slow"), (b, "after"), (c, "quick")):
            world.say(who, a, word)
        await talk.until("got", 3)
        got = [word for _, word in talk.notes["got"]]
        same(got.index("quick") < got.index("slow"), True, "other chats do not wait")
        same(got.index("after") < got.index("slow"), way == "usual", f"{script} {way}: {got}")
        if way != "usual":
            world.say(b, a, "order")
            world.say(b, a, "not a size")
            for _ in range(200):
                if any(q.get("message") == "Which size?" for _, q in world.sent):
                    break
                await asyncio.sleep(0.05)
            world.say(b, a, "M")
            same(await talk.until("asked"), "M", "the answer does not wait behind the question")
            same((await talk.until("got", 4))[1], "not a size")
            world.sent.clear()
            for number in range(60):
                for who in (b, c):
                    world.say(who, a, str(number))
            await talk.until("got", 124, 30)
            for who in (b, c):
                same([word for chat, word in talk.notes["got"][4:] if chat == who.id], [str(n) for n in range(60)], f"{script} {way}: the order of {who.name}")
            before = len(talk.notes["got"])
            world.say(b, a, "long")
            for number in range(1500):
                world.say(b, a, f"left {number}")
            await asyncio.sleep(0.7)
        same(await talk.end(), 0, "\n".join(talk.said[-20:]))
        if way != "usual":
            same([word for _, word in talk.notes["got"][before:] if word != "long"], [], f"{script} {way}: nothing begins after the end")
        same([line for line in talk.said if any(word in line for word in ("rror", "xception", "destroyed", "failed"))], [], f"{script} {way}: nothing is complained about: {talk.said[-20:]}")
        same(len(talk.notes["down"]), 1)
        key.dead = True
    return world, None


GOING = {"_": "groupCall", "id": 2 ** 55, "access_hash": 9, "participants_count": 1, "unmuted_video_limit": 1, "version": 1}
CALL = {"_": "inputGroupCall", "id": 2 ** 55, "access_hash": 9}
RIGHTS = {"_": "chatBannedRights", "until_date": 0}


@test
async def raw_updates_whole():
    world, program, solo, a, b, room, news = await piped("raw_updates_whole")
    trio = world.add(Group(301, "Trio", [a, b]))
    shown = lambda body: [body["update"]["_"], [u["id"] for u in body["users"]], [c["id"] for c in body["chats"]]]
    found = lambda kind: [u[kind] for _, u in solo.updates if kind in u]
    here = {"_": "peerChannel", "channel_id": 501}

    async def comes(*wanted):
        await solo.until(lambda: len(found("raw_update")) >= len(wanted), f"only {[shown(u) for u in found('raw_update')]}")
        await asyncio.sleep(0.1)
        same([shown(u) for u in found("raw_update")], [list(one) for one in wanted])
        same(found("raw"), [u["update"] for u in found("raw_update")], "the usual kind")
        solo.updates.clear()

    await solo.ask("receiveUpdates", allowed_updates=["raw", "raw_update"], skip_waiting=True)
    world.tell(a, {"_": "updateChannel", "channel_id": 501})
    await comes(("updateChannel", [], [501]))
    world.tell(a, {"_": "updateChat", "chat_id": 301}, {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusRecently"}}, {"_": "updateGroupCall", "peer": here, "call": GOING})
    await comes(("updateChat", [], [301]), ("updateUserStatus", [1002], []), ("updateGroupCall", [], [501]))
    world.post(room, b, "hi")
    await comes(("updateNewChannelMessage", [1002], [501]))
    world.post(room, b, "", service={"_": "messageActionChatDeleteUser", "user_id": 1001})
    await solo.until(lambda: found("raw_update"), "no service message")
    same([shown(u)[2] for u in found("raw_update")], [[501]])
    solo.updates.clear()
    world.say(b, a, "short", short=True)
    await comes(("updateNewMessage", [], []))
    world.post(room, b, "lost", quiet=True)
    world.post(room, b, "", quiet=True, service={"_": "messageActionChatDeleteUser", "user_id": 1003})
    world.post(room, b, "found")
    await comes(*[("updateNewChannelMessage", [1002], [501]), ("updateNewChannelMessage", [1002, 1003], [501]), ("updateNewChannelMessage", [1002], [501])])
    world.lost_pushes = 1.0
    world.in_group(trio, b, "lost too")
    world.lost_pushes = 0.0
    world.say(b, a, "found too")
    await comes(("updateNewMessage", [1002], [301]), ("updateNewMessage", [1002], []))
    world.rtt = 0.6
    call = asyncio.create_task(solo.ask("sendMessage", chat_id="@ben_b", text="slow"))
    await asyncio.sleep(0.2)
    world.post(room, a, "from my phone")
    await asyncio.sleep(0.2)
    same([call.done(), solo.updates], [False, []], "it waits for the end of the request")
    await call
    await comes(("updateNewChannelMessage", [1001], [501]))
    world.rtt = 0.002
    await asyncio.sleep(1)

    few = ["updateGroupCall", "messageService"]
    await solo.ask("receiveUpdates", handlers=[{"id": 1, "kinds": ["connection", "message"]}, {"id": 2, "kinds": ["raw_update"], "filter": ["or", ["in", "update._", *few], ["in", "update.message._", *few]]}])
    solo.updates.clear()
    world.tell(a, {"_": "updateUserStatus", "user_id": 1002, "status": {"_": "userStatusRecently"}}, {"_": "updateGroupCall", "peer": here, "call": GOING})
    world.post(room, b, "text")
    world.post(room, b, "", service={"_": "messageActionChatEditTitle", "title": "New"})
    await solo.until(lambda: len(found("message")) >= 2 and len(found("raw_update")) >= 2, "not everything came")
    await asyncio.sleep(0.2)
    same(sorted(shown(u)[0] for u in found("raw_update")), ["updateGroupCall", "updateNewChannelMessage"])
    same([u["message"].get("text") for _, u in solo.updates if "message" in u], ["text", None])
    await solo.end()
    return world, program


@test
async def other_data_center():
    world, program, solo, a, b, room, news = await piped("other_data_center")
    cleo, asked = world.people[1003], []

    def only_at(dc, code, text, give):
        def given(key, person, q):
            asked.append(key.dc)
            if key.dc != dc:
                raise telegram.Refusal(code, text)
            return give(q)
        return given

    def part(q):
        return {"_": "upload.file", "type": {"_": "storage.fileUnknown"}, "mtime": 0, "bytes": telegram.b64(b"part %d" % q["location"]["time_ms"])}

    def people(q):
        same([one["user_id"] for one in q["id"]], [cleo.id])
        return [cleo.user(a)]

    world.anywhere = {"upload.getFile": only_at(4, 303, "FILE_MIGRATE_4", part), "users.getUsers": only_at(5, 400, "NOTHING", people), "help.getAppConfig": only_at(2, 400, "NOTHING", lambda q: {"_": "help.appConfigNotModified"})}
    stream = dict(location={"_": "inputGroupCallStream", "call": CALL, "time_ms": 7, "scale": 0}, offset=0, limit=1024)
    has(await solo.ask("raw/upload.getFile", False, **stream), {"ok": False, "telegram_error": "303 FILE_MIGRATE_4"})
    for _ in range(3):
        same(telegram.un64((await solo.ask("raw/upload.getFile", dc=4, **stream))["bytes"]), b"part 7")
    same(asked, [2, 4, 4, 4])
    has(await solo.ask("raw/upload.getFile", False, dc=5, **stream), {"ok": False, "telegram_error": "303 FILE_MIGRATE_4"})
    same((await solo.ask("raw/users.getUsers", dc=5, id=["@cleo_c"]))[0]["id"], cleo.id)
    same((await solo.ask("raw/help.getAppConfig", dc=2, hash=0))["_"], "help.appConfigNotModified")
    same(asked[4:], [5, 5, 2])
    for wrong in (0, -4, 9, 10004, 4.5, "four", [4]):
        has(await solo.ask("raw/upload.getFile", False, dc=wrong, **stream), {"error_code": 400, "description": f"Bad Request: there is no data center {json.dumps(wrong)}."})
    has(await solo.ask("getMe", False, dc=4), {"error_code": 400, "description": "Bad Request: only raw methods can go to a data center of your choice."})
    same(len(asked), 7)
    await solo.end()
    return world, program


@test
async def cancelled_downloads():
    world, program, solo, a, b, room, news = await piped("cancelled_downloads")
    long = world.keep("document", os.urandom(90 << 20), 2, "", [])
    await solo.ask("receiveUpdates")
    world.say(b, a, "", media=telegram.Shown(long))
    await solo.until(lambda: solo.updates, "no file")
    file_id = solo.updates[0][1]["message"]["document"]["file_id"]
    parts = lambda: sorted(name for name in os.listdir(solo.home) if name.endswith(".part"))
    asked = lambda: world.calls["upload.getFile"]
    world.rtt = 0.1

    async def calm(what):
        await asyncio.sleep(0.3)
        before = asked()
        await asyncio.sleep(0.7)
        same(asked(), before, what)

    async def begin(path):
        task = asyncio.create_task(solo.ask("downloadFile", False, file_id=file_id, path=path))
        await asyncio.sleep(0)
        return task, solo.number

    first, number = await begin("one.bin")
    await solo.until(parts, "the download does not begin")
    same(await solo.ask("cancelDownload", id=number), True)
    same(parts(), [], "the unfinished file is gone with the answer")
    has(await first, {"ok": False, "error_code": 400, "description": "Bad Request: the download was cancelled."})
    await calm("a cancelled download goes on")
    assert asked() < 60, asked()
    same([await solo.ask("cancelDownload", id=one) for one in (number, 99999)], [False, False])
    has(await solo.ask("cancelDownload", False), {"error_code": 400, "description": "Bad Request: id not specified"})

    (first, _), (second, number), (third, _) = [await begin("same.bin") for _ in range(3)]
    await solo.until(lambda: len(parts()) == 3, "three downloads of one file do not run beside each other")
    same(parts(), ["same.bin.2.part", "same.bin.3.part", "same.bin.part"])
    same(await solo.ask("cancelDownload", id=number), True)
    has(await second, {"ok": False})
    for one in (first, third):
        has(await one, {"ok": True, "result": {"file_size": len(long.data)}})
    same([open(solo.home + "/same.bin", "rb").read() == long.data, parts()], [True, []])
    await solo.end()

    key, text = logged_in(world, a)
    for lib, names in (("telegram_userbot_api.compat", ["cancel", "limit", "stop", "watched", "memory"]), ("telegram_userbot_api", ["cancel", "limit"])):
        folder = f"{solo.home}/{lib}"
        os.makedirs(folder)
        talk = await Talk(folder, "cancel_check.py", lib, text, API_ID="12345", API_HASH="0123456789abcdef" * 2).start()
        await talk.until("up")
        before = asked()
        world.say(b, a, "", media=telegram.Shown(long))
        for name in names:
            got = await talk.until(name, seconds=30)
            same(got, [None if name == "stop" else "CancelledError" if name in ("cancel", "watched") else "TimeoutError", [], True], f"{lib} {name}")
            await asyncio.sleep(0.15)
            before = asked()
            await asyncio.sleep(0.6)
            same(asked(), before, f"{lib} {name}: the download goes on")
        same(await talk.until("whole", seconds=30), len(long.data))
        same(await talk.end(), 0, "\n".join(talk.said[-20:]))
        for pid in engines(folder):
            os.kill(pid, signal.SIGTERM)
        await until(lambda: not any(s.conn for s in world.sessions.values() if s.key is key), "still connected")
    return world, program


@test
async def progress_and_parts():
    world, program, solo, a, b, room, news = await piped("progress_and_parts")
    big, small, part = os.urandom((25 << 20) + 77), os.urandom(9000), 512 << 10
    for name, data in (("big.bin", big), ("small.jpg", small), ("other.bin", big[:-5])):
        with open(f"{solo.home}/{name}", "wb") as file:
            file.write(data)
    await asyncio.sleep(0.2)
    there = lambda name: f"file://{os.path.abspath(solo.home)}/{name}"
    parts = lambda: world.calls["upload.saveFilePart"] + world.calls["upload.saveBigFilePart"]
    asked = lambda: world.calls["messages.sendMedia"] + world.calls["messages.sendMultiMedia"]
    world.rtt = 0.05

    async def begin(method, **params):
        task = asyncio.create_task(solo.ask(method, False, **params))
        await asyncio.sleep(0)
        return task, solo.number

    async def steps(size, least, method, **params):
        task, number = await begin(method, progress=True, **params)
        answer = await task
        has(answer, {"ok": True}, method)
        got = solo.progress[number]
        same((sorted(got), got[-1], len(got) >= least), (got, [size, size], True), f"progress of {method}")
        return answer["result"], got

    m, got = await steps(len(big), 3, "sendDocument", chat_id=1002, document=there("big.bin"), thumbnail=there("small.jpg"))
    same({total for _, total in got}, {len(big)}, "the thumbnail does not count")
    file_id = m["document"]["file_id"]
    _, got = await steps(len(big), 1, "sendDocument", chat_id=1002, document=there("big.bin"))
    same(len(got), 1, "a file that is already uploaded")
    await steps(2 * len(big) - 5, 2, "sendMediaGroup", chat_id=1002, media=[{"type": "document", "media": there(name)} for name in ("big.bin", "other.bin")])
    loaded, _ = await steps(len(big), 3, "downloadFile", file_id=file_id, path="back.bin")
    same([loaded["file_size"], open(f"{solo.home}/back.bin", "rb").read() == big], [len(big), True])
    task, number = await begin("sendDocument", chat_id=1002, document=there("small.jpg"))
    has(await task, {"ok": True})
    same(solo.progress[number], [], "progress that nobody asked for")

    world.rtt = 0.2
    sent = asked()
    task, number = await begin("sendVideo", chat_id=1002, video=there("other.bin"), file_name="film.mp4", progress=True)
    has(await task, {"ok": True})
    os.utime(f"{solo.home}/other.bin")
    await asyncio.sleep(0.2)
    sent += 1
    for method, params in (("sendDocument", {"document": there("other.bin")}), ("sendMediaGroup", {"media": [{"type": "document", "media": there("other.bin")}] * 2}), ("uploadFile", {"file": there("other.bin")})):
        task, number = await begin(method, chat_id=1002, progress=True, **params)
        await solo.until(lambda: solo.progress[number], "the upload does not begin")
        same(await solo.ask("cancelTransfer", id=number), True, method)
        has(await task, {"ok": False, "error_code": 400, "description": "Bad Request: the upload was cancelled."})
        await asyncio.sleep(0.3)
        before = parts()
        await asyncio.sleep(0.5)
        same([parts(), asked()], [before, sent], f"{method} goes on after it was cancelled")
    has(await solo.ask("sendDocument", chat_id=1002, document=there("other.bin")), {"document": {"file_size": len(big) - 5}})
    with open(f"{solo.home}/late.bin", "wb") as file:
        file.write(small)
    task, number = await begin("sendDocument", chat_id=1002, document=there("late.bin"), progress=True)
    await solo.until(lambda: solo.progress[number] == [[9000, 9000]], "no progress")
    same(await solo.ask("cancelTransfer", id=number), False, "too late, the message is on its way")
    has(await task, {"ok": True})
    same([await solo.ask("cancelTransfer", id=n) for n in (number, 99999)], [False, False])

    world.rtt = 0.0
    pieces = [(0, None), (1 << 20, 1 << 20), ((2 << 20) - 10, 20), (5, 1 << 30), (len(big) - 3, 100), (len(big), 100), (len(big) + 5, 100)]
    for offset, limit in pieces:
        got = await solo.ask("downloadPart", file_id=file_id, offset=offset, **({} if limit is None else {"limit": limit}))
        same((base64.b64decode(got["data"]) == big[offset:offset + min(limit or 1 << 20, 1 << 20)], got["file_size"]), (True, len(big)), f"part at {offset}")
    for offset, limit, wanted in ((-5, None, big[-5:]), (-5, 5, big[-5:]), (-5, 3, big[-5:-2]), (-(3 << 20), None, big[-(3 << 20):-(2 << 20)]), (-len(big) - 9, 4, big[:4]), ("-7", "2", big[-7:-5])):
        got = await solo.ask("downloadPart", file_id=file_id, offset=offset, **({} if limit is None else {"limit": limit}))
        same(base64.b64decode(got["data"]) == wanted, True, f"part at {offset} with {limit}")
    for params, wrong in (({"limit": 0}, "limit must be at least 1."), ({"limit": -1}, "limit must be at least 1."), ({"offset": 1.5}, "offset must be a whole number."), ({"offset": "x"}, "offset must be a whole number.")):
        has(await solo.ask("downloadPart", False, file_id=file_id, **params), {"error_code": 400, "description": "Bad Request: " + wrong})
    has(await solo.ask("downloadPart", False, file_id="nonsense"), {"error_code": 400, "description": "Bad Request: wrong file identifier/HTTP URL specified"})

    text = lambda data: base64.b64encode(data).decode()
    whole = list(range(0, len(big), part))
    put = lambda n, good=True, **more: solo.ask("uploadPart", good, upload_id=-77, part=n, data=text(big[n * part:(n + 1) * part]), **more)
    same(await asyncio.gather(*(put(n) for n in range(len(whole) - 1))), [{"size": part}] * (len(whole) - 1))
    last = len(whole) - 1
    for more, wanted in (({}, "a part must have 524288 bytes; only the last one, which comes with file_size, can be shorter."), ({"file_size": 9}, f"file_size must be {len(big)} when the file ends with this part.")):
        has(await put(last, False, **more), {"error_code": 400, "description": "Bad Request: " + wanted})
    has(await solo.ask("uploadPart", False, upload_id=5, part=0, data="?"), {"error_code": 400, "description": "Bad Request: data must be Base64."})
    has(await solo.ask("uploadPart", False, part=0, data=text(b"x")), {"error_code": 400, "description": "Bad Request: upload_id not specified"})
    has(await solo.ask("uploadPart", False, upload_id=5, part=8000, data=text(big[:part])), {"error_code": 413})
    done = await put(last, file_size=len(big), name="a/stream of 1.bin")
    same(done, {"size": 77, "file": f"upload://-77/{len(big)}/a/stream of 1.bin"})
    before = parts()
    for more in ({}, {"file_name": "own.bin"}):
        m = await solo.ask("sendDocument", chat_id=1002, document=done["file"], thumbnail=there("small.jpg"), **more)
        has(m["document"], {"file_size": len(big), "file_name": more.get("file_name", "a/stream of 1.bin")})
    same(world.files[max(world.files)].data == big, True, "the streamed file")
    same(parts() - before <= 2, True, "the streamed file is not uploaded again")
    has(await solo.ask("sendDocument", False, chat_id=1002, document="upload://5"), {"error_code": 400, "description": "Bad Request: the address of the uploaded file is wrong."})
    await solo.end()
    return world, program


async def transfers(name, command, wrong_words, runner=PYTHON):
    a, b = anna(), ben()
    world, program = await world_and_program(name, a, b)
    data, name_of = os.urandom((25 << 20) + 77), [{"_": "documentAttributeFilename", "file_name": "whole.bin"}]
    digest = hashlib.sha256(data).hexdigest()
    folder = f"{RUNS}/{name}/there"
    os.makedirs(folder + "/tmp")
    _, text = logged_in(world, a)
    talk = Talk(folder, *command, text, API_ID="12345", API_HASH="0123456789abcdef" * 2, TMPDIR=folder + "/tmp")
    talk.command[0] = runner
    await talk.start()
    await talk.until("up")
    world.rtt = 0.1
    file = world.keep("document", data, 2, "", name_of)
    world.say(b, a, "", media=telegram.Shown(file))
    sent = lambda: world.calls["messages.sendMedia"] + world.calls["messages.sendMultiMedia"]
    size = len(data)

    async def steps(what, size, least, known=True):
        *more, got = await talk.until(what, seconds=30)
        same((sorted(got, key=lambda one: one[0]), got[-1], len(got) >= least), (got, [size, size], True), what)
        same({total for _, total in got[:-1]} <= {size if known else 0}, True, f"{what}: totals in {got[:3]}")
        return more
    same(await steps("downloaded", size, 3), [digest])
    same(await talk.until("stream"), [digest, 1 << 20, 26])
    same(await talk.until("middle"), [True, 2, True, []])
    same(await talk.until("from the end"), [True] * 8)
    same(await talk.until("wrong limit"), ["ValueError" if runner == PYTHON else "RangeError", "limit must not be negative."])
    same(await steps("path", size, 3), ["whole.bin", size])
    for what, file_name in (("generator", "made.bin"), ("half", "half.bin"), ("later", "file"), ("process", "cat.bin"), ("passed on", "passed.bin")):
        same(await steps(what, size, 3, False), [file_name, size], what)
    same(await steps("small", 10 << 20, 1), ["small.bin", 10 << 20])
    same(await talk.until("photo"), ["streamed", True])
    sizes, got, *_ = await talk.until("album", seconds=30)
    same([sizes, got[-1], sent()], [[size, size], [2 * size, 2 * size], 9], "album")
    kept = [one.data for one in world.files.values() if one is not file and len(one.data) >= size]
    same([one == data for one in kept], [True] * 8, "the files at Telegram")
    for what, wanted in wrong_words.items():
        same(await talk.until(what, seconds=30), wanted, what)
    got = await talk.until("slow", seconds=30)
    same((got[-1], len(got) < 5), ([size, size], True), f"a slow progress function: {got}")
    same([await talk.until("folders", seconds=30), await talk.until("threads")], [[], []], "what is left")
    same(sent(), 9, "messages of cancelled uploads")
    await talk.until("end")
    same(await talk.end(), 0, "\n".join(talk.said[-20:]))
    return world, program


PYTHON_WORDS = {
    "broken": ["RuntimeError", "the source has ended too early"], "empty": ["ApiError", "Bad Request: file must be non-empty"], "words": ["TypeError", "memoryview: a bytes-like object is required, not 'str'"],
    **{name: ["ValueError", "enough"] for name in ("stopped", "stopped stream", "stopped download")},
}


@test
async def python_transfers():
    return await transfers("python_transfers", ("transfer_check.py", "plain"), PYTHON_WORDS)


@test
async def python_transfers_async():
    return await transfers("python_transfers_async", ("transfer_check.py", "async"), {**PYTHON_WORDS, "cancelled": ["CancelledError", ""], "cancelled stream": ["CancelledError", ""]})


@test
async def javascript_transfers():
    if not shutil.which(NODE):
        print("      not installed here: JavaScript")
        return await world_and_program("javascript_transfers", anna())
    stopped = {name: ["RangeError", "enough"] for name in ("stopped", "stopped stream", "stopped download")}
    ended = {name: ["AbortError", "This operation was aborted"] for name in ("cancelled", "cancelled stream", "cancelled download", "cancelled before")}
    wrong = {"broken": ["RangeError", "the source has ended too early"], "empty": ["ApiError", "Bad Request: file must be non-empty"], "words": ["TypeError", "A file must give its content as bytes, not as number."]}
    return await transfers("javascript_transfers", ("transfer_check.mjs", os.path.join(EXAMPLES, "../packages/javascript/index.js")), {**wrong, **stopped, **ended, "closed": True, "parts": []}, NODE)


@test
async def kurigram_transfers():
    a, b = anna(), ben()
    world = World(1)
    world.places = [{"dc": 2, "ip": "149.154.167.41"}]
    [world.add(p) for p in (a, b)]
    await world.start()
    data = os.urandom((25 << 20) + 77)
    whole, small = len(data), 1 << 20
    file = world.keep("document", data, 2, "", [{"_": "documentAttributeFilename", "file_name": "whole.bin"}])
    calls = lambda: world.calls["messages.sendMedia"]
    shutil.rmtree(f"{RUNS}/kurigram_transfers", ignore_errors=True)
    all = {}
    for lib in ("pyrogram", "telegram_userbot_api.compat"):
        folder = f"{RUNS}/kurigram_transfers/{lib}"
        os.makedirs(folder)
        _, text = logged_in(world, a)
        talk = Talk(folder, "kurigram_transfer_check.py", lib, text, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        talk.command[0] = sys.executable if lib == "pyrogram" else PYTHON
        await talk.start()
        await talk.until("up")
        world.rtt, sent = 0.05, calls()
        world.say(b, a, "", media=telegram.Shown(file))
        await talk.until("end", seconds=60)
        same(await talk.end(), 0, "\n".join(talk.said[-20:]))
        all[lib] = [*talk.log, calls() - sent]
        world.rtt = 0.002
        for pid in engines(folder):
            os.kill(pid, signal.SIGTERM)
    steps = lambda size, *more: [True, [[size, size, *more]], True, True]
    parts = [["part", [limit, offset, size, True]] for limit, offset, size in ((3, 0, 3 * small), (0, 24, small + 77), (2, 5, 2 * small), (0, -2, small + 77), (1, -3, small), (0, 99, 0))]
    wanted = [["up", None], ["downloaded", [whole, steps(whole, "a", 1)]], ["held", ["whole.bin", True, steps(whole)]], ["stream", [True, [small] * 25 + [77]]], *parts]
    wanted += [["path", ["Message", steps(whole, "path")]], ["bytes", ["Message", steps(whole - 1, "bytes")]], ["again", str(whole)], ["stopped", None], ["stopped download", None], ["stopped memory", None], ["stopped late", [None, None]]]
    wanted += [["saved", ["InputFileBig", 51, "copy.bin", steps(whole - 2)]], ["cancelled", None], ["left", ["whole.bin"]], ["end", None], 3]
    wrong = [(lib, one, other) for lib, found in all.items() for one, other in itertools.zip_longest(found, wanted) if one != other]
    same(wrong, [], "found and wanted")
    return world, None


@test
async def denied_rights():
    world, program, solo, a, b, room, news = await piped("denied_rights")
    trio = world.add(Group(301, "Trio", [a, b]))
    await solo.ask("receiveUpdates")
    here = {501: {"_": "peerChannel", "channel_id": 501}, 301: {"_": "peerChat", "chat_id": 301}, 502: {"_": "peerChannel", "channel_id": 502}}
    every = {"can_" + name for name in ("send_messages", "send_audios", "send_documents", "send_photos", "send_videos", "send_video_notes", "send_voice_notes", "send_polls", "send_other_messages", "add_web_page_previews", "react_to_messages", "edit_tag", "change_info", "invite_users", "pin_messages", "manage_topics")}

    async def denied(where):
        solo.updates.clear()
        world.in_group(where, b, "hi") if where is trio else world.post(where, b, "hi")
        await solo.until(lambda: solo.updates, "no message")
        found = next(iter(message for name, message in solo.updates[0][1].items() if name != "update_id"))["chat"]
        return found.get("denied_permissions", "unknown")

    for where in (room, trio, news):
        same(await denied(where), "unknown")
    for banned, wanted in (({"send_photos": True}, {"can_send_photos"}), ({}, set()), ({"send_messages": True}, {name for name in every if name.startswith("can_send") or name.endswith("previews")}), ({"view_messages": True}, every), ({"send_photos": True, "pin_messages": True}, {"can_send_photos", "can_pin_messages"})):
        room.more["default_banned_rights"] = trio.more["default_banned_rights"] = news.more["default_banned_rights"] = {**RIGHTS, **banned}
        for where in (room, trio):
            same(set(await denied(where)), wanted)
        same(await denied(news), "unknown", "a channel has no such rights")
    for number, where in ((501, room), (301, trio), (502, news)):
        where.more.pop("default_banned_rights")
        if where is not trio:
            where.more["min"] = True
        world.push(a, {"_": "updateShort", "update": {"_": "updateChatDefaultBannedRights", "peer": here[number], "default_banned_rights": {**RIGHTS, "send_polls": True}, "version": 2}, "date": 5})
    await asyncio.sleep(0.2)
    same(await denied(room), ["can_send_polls"], "the change comes as an update of its own")
    await solo.end()
    solo = await Piped("denied_rights", 1001).start()
    await solo.ask("receiveUpdates")
    same(await denied(room), ["can_send_polls"], "it is still known after a new start")
    await solo.end()
    return world, program


@test
async def calls_like_kurigram():
    tools = os.path.join(HERE, "../calls")
    if not os.path.isdir(tools):
        print("      py-tgcalls is not installed here")
        return World(1), None
    found = {}
    for lib, way in (("pyrogram", "all"), ("telegram_userbot_api.compat", "all"), ("telegram_userbot_api.compat", "few")):
        a, b, c = anna(), ben(), Person(1003, "15550001003", name="Cleo", username="cleo_c")
        world = World(1)
        [world.add(p) for p in (a, b, c)]
        rooms = [world.add(Room(number, name)) for number, name in ((501, "Team"), (502, "Second"), (503, "Third"))]
        trio, news = world.add(Group(301, "Trio", [a, b, c])), world.add(Room(504, "News", broadcast=True))
        for one in (a, b, c):
            one.rooms |= {501, 502, 503, 504}
        for one in (rooms[0], trio):
            one.more["default_banned_rights"] = {**RIGHTS, "send_photos": True}
        await world.start()
        key, text = logged_in(world, a)
        folder = os.path.join(RUNS, "calls_like_kurigram", f"{lib}_{way}")
        shutil.rmtree(folder, ignore_errors=True)
        os.makedirs(folder)
        talk = Talk(folder, "tgcalls_check.py", lib, text, way, API_ID="12345", API_HASH="0123456789abcdef" * 2)
        talk.command[0] = sys.executable if lib == "pyrogram" else PYTHON
        talk.env["PYTHONPATH"] += os.pathsep + tools
        await talk.start()
        await talk.until("up", seconds=40)
        states = itertools.count(1)
        talk.said.append(lib)

        async def sees(update, *chats, users=()):
            world.push(a, {"_": "updates", "updates": [update], "users": [p.user(a) for p in users], "chats": list(chats), "date": int(world.time()), "seq": 0})
            await asyncio.sleep(0.2)

        async def state():
            world.say(b, a, "/state")
            return await talk.until("state", next(states))

        def service(room, by, action):
            return world.post(room, by, "", quiet=True, service=action)[1]

        begun = lambda peer: {"_": "updateGroupCall", "peer": peer, "call": GOING}
        place = lambda room: {"_": "peerChannel", "channel_id": room.id}
        gone = lambda room: {"_": "channelForbidden", "id": room.id, "title": room.title, "access_hash": 5, "megagroup": True}
        for one in (rooms[0], trio, news):
            world.in_group(trio, b, "rights") if one is trio else world.post(one, b, "rights")
        await talk.until("rights", 3)
        world.say(b, a, "/peers")
        await talk.until("peers")
        await sees(begun(place(rooms[0])), rooms[0].chat(a))
        await state()
        who = {"_": "groupCallParticipant", "peer": {"_": "peerUser", "user_id": 1002}, "date": 5, "source": 77, "just_joined": True, "versioned": True}
        await sees({"_": "updateGroupCallParticipants", "call": CALL, "participants": [who], "version": 2}, users=[b])
        if lib != "pyrogram":
            def only_at_4(code, text, give):
                def given(key, person, q):
                    if key.dc != 4:
                        raise telegram.Refusal(code, text)
                    return give(q)
                return given
            world.anywhere = {"upload.getFile": only_at_4(303, "FILE_MIGRATE_4", lambda q: {"_": "upload.file", "type": {"_": "storage.fileUnknown"}, "mtime": 0, "bytes": telegram.b64(b"part %d %d" % (q["location"].get("video_channel", 0), q["location"].get("video_quality", 0)))}),
                              "phone.getGroupCallStreamChannels": only_at_4(400, "CALL_MIGRATE_4", lambda q: {"_": "phone.groupCallStreamChannels", "channels": [{"_": "groupCallStreamChannel", "channel": 1, "scale": 0, "last_timestamp_ms": 5000}]})}
            world.say(b, a, "/stream")
            same(await talk.until("stream"), [5000, "part 0 0", "part 1 2", 1, True])
        await sees({"_": "updateGroupCall", "peer": place(rooms[0]), "call": {"_": "groupCallDiscarded", "id": 2 ** 55, "access_hash": 9, "duration": 60}}, rooms[0].chat(a))
        await state()
        await sees(begun(place(rooms[0])), rooms[0].chat(a))
        await sees(service(rooms[0], b, {"_": "messageActionChatDeleteUser", "user_id": 1003}), rooms[0].chat(a), users=[b, c])
        await state()
        a.rooms.discard(501)
        await sees({"_": "updateChannel", "channel_id": 501}, gone(rooms[0]))
        await state()
        await sees(begun(place(rooms[1])), rooms[1].chat(a))
        await sees(service(rooms[1], b, {"_": "messageActionChatDeleteUser", "user_id": 1001}), gone(rooms[1]), users=[b, a])
        await state()
        await sees(begun({"_": "peerChat", "chat_id": 301}), trio.chat(a))
        trio.more["left"] = True
        a.next_id += 1
        out = {"_": "messageService", "id": a.next_id, "peer_id": {"_": "peerChat", "chat_id": 301}, "from_id": {"_": "peerUser", "user_id": 1002}, "date": int(world.time()), "action": {"_": "messageActionChatDeleteUser", "user_id": 1001}}
        await sees(world.record(a, {"_": "updateNewMessage", "message": out}), trio.chat(a), users=[b, a])
        await state()
        same(await talk.end(), 0, "\n".join(talk.said[-20:]))
        found[lib, way] = dict(talk.notes)
        key.dead = True
        await world.stop()
    old = found["pyrogram", "all"]
    with open(os.path.join(RUNS, "calls_like_kurigram", "found.json"), "w") as out:
        json.dump({" ".join(name): notes for name, notes in found.items()}, out, indent=1)
    for way in ("all", "few"):
        new = found["telegram_userbot_api.compat", way]
        for name in ("up", "complaint", "peers", "rights", "state", "update"):
            same(new.get(name), old.get(name), f"{way}: {name}")
        rare = [one for one in new["raw"] if one[1] != "Message"]
        same(rare, [one for one in old["raw"] if one[1] != "Message"], f"{way}: raw")
        same(len(rare) < len(new["raw"]), way == "all", "ordinary messages come only when they are wanted")
    same([[one[1], re.sub(r".*\.|\W", "", one[2])] for one in old["update"]], [[-BASE - 501, "JOINED"], [-BASE - 501, "CLOSED_VOICE_CHAT"], [-BASE - 501, "KICKED"], [-BASE - 502, "KICKED"], [-301, "LEFT_GROUP"]])
    return world, None


@test
async def sent_back():
    world, program, counter, me, robot, a, b, bots, room, news = await robot_and_user("sent_back")
    plain = lambda text: {"_": "textPlain", "text": text}
    dates = {"day_of_week": True, "short_date": True, "long_date": True, "short_time": True, "long_time": True}

    async def looks(words, *entities, **more):
        world.say(b, bots[0], words, entities=list(entities), **more)
        return (await robot.updates(1))[0]["message"]

    for flags, wanted in ((dates, "wdDtT"), ({"short_time": True, "day_of_week": True}, "wt"), ({"long_date": True, "long_time": True}, "DT"), ({"relative": True}, "r"), ({}, "")):
        m = await looks("today", {"_": "messageEntityFormattedDate", "offset": 0, "length": 5, "date": 1700000000, **flags})
        same(m["entities"], [{"type": "date_time", "offset": 0, "length": 5, "unix_time": 1700000000, "date_time_format": wanted}])
        again = await robot("sendMessage", chat_id=1002, text=m["text"], entities=m["entities"])
        same(again["entities"], m["entities"])

    def button(chosen):
        return {"inline_keyboard": [[{"text": "share", "switch_inline_query_chosen_chat": chosen}]]}

    for places in ({"allow_user_chats": True}, {"allow_group_chats": True, "allow_channel_chats": True}, {"allow_bot_chats": True}, dict.fromkeys(("allow_user_chats", "allow_bot_chats", "allow_group_chats", "allow_channel_chats"), True)):
        chosen = {"query": "gifts", **places}
        m = await robot("sendMessage", chat_id=1002, text="buttons", reply_markup=button(chosen))
        same(m["reply_markup"], button(chosen))
        same((await robot("editMessageReplyMarkup", chat_id=1002, message_id=m["message_id"], reply_markup=button({**chosen, "query": ""})))["reply_markup"], button({**chosen, "query": ""}))

    found = [("mention", "textMention", "@ben_b", "username", "ben_b"), ("hashtag", "textHashtag", "#news", "hashtag", "news"), ("cashtag", "textCashtag", "$USD", "cashtag", "USD"),
             ("bot_command", "textBotCommand", "/start", "bot_command", "start"), ("bank_card_number", "textBankCard", "4242424242424242", "bank_card_number", "4242424242424242"), ("ton_address", "textTonAddress", "EQabc", "address", "EQabc")]
    rich = [{"_": there, "text": plain(words)} for _, there, words, _, _ in found]
    rich += [{"_": "textDate", "text": plain("today"), "date": 1700000000, **dates}, {"_": "textMentionName", "text": plain("Ben"), "user_id": 1002}, {"_": "textBold", "text": rich[1]}]
    rich += [{"_": "textButton", "text": plain("share"), "type": {"_": "inlineButtonTypeSwitchInline", "query": "gifts", "peer_types": [{"_": "inlineQueryPeerTypePM"}, {"_": "inlineQueryPeerTypeBroadcast"}]}}]
    block = {"_": "pageBlockParagraph", "text": {"_": "textConcat", "texts": rich}}
    got = (await looks("", rich_message={"_": "richMessage", "blocks": [block], "photos": [], "documents": []}))["rich_message"]
    texts = got["blocks"][0]["text"]
    for (kind, _, words, field, value), text in zip(found, texts):
        has(text, {"type": kind, "text": words, field: value})
    for text, wanted in zip(texts[6:], [{"type": "date_time", "date_time_format": "wdDtT"}, {"type": "text_mention", "user": {"id": 1002}}, {"type": "bold", "text": {"type": "hashtag"}},
                    {"type": "button", "button": {"text": "share", "switch_inline_query_chosen_chat": {"query": "gifts", "allow_user_chats": True, "allow_channel_chats": True}}}], strict=True):
        has(text, wanted)
    world.ready = {name: lambda person, q: world.wrap(person, []) for name in ("messages.sendMessage", "messages.editMessage")}
    for method, more in (("sendRichMessage", {}), ("editMessageText", {"message_id": 1})):
        world.heard.clear()
        await robot(method, False, chat_id=1002, rich_message=got, **more)
        sent = world.heard[0]["rich_message"]["blocks"][0]["text"]["texts"]
        same(sent[:6], [plain(words) for _, _, words, _, _ in found], method)
        same(sent[8], {"_": "textBold", "text": plain("#news")}, method)
        has(sent[6], rich[6])
        has(sent[7], rich[7])
        same(sent[9]["type"], rich[9]["type"], method)
    return world, program


@test
async def robot_after_a_new_login():
    world, program, counter, me, robot, a, b, bots, room, news = await robot_and_user("robot_after_a_new_login")
    world.add(Group(77, "Old group", [a, bots[0]]))
    small = -77
    asked = lambda: [world.calls[name] for name in ("channels.getChannels", "messages.getChats", "users.getUsers")]
    before = asked()
    has(await robot("sendMessage", chat_id=TEAM, text="here first"), {"chat": {"id": TEAM, "title": "Team"}, "text": "here first"})
    has(await robot("sendMessage", chat_id=TEAM, text="here again"), {"text": "here again"})
    same([now - then for now, then in zip(asked(), before)], [1, 0, 0], "one question is enough")
    has(await robot("getChat", chat_id=NEWS), {"id": NEWS, "title": "News", "type": "channel"})
    has(await robot("sendMessage", chat_id=small, text="old group"), {"chat": {"id": small}, "text": "old group"})
    has(await robot("sendMessage", chat_id=1002, text="a person"), {"chat": {"id": 1002}, "text": "a person"})

    async def anew():
        token = (await program.ask("/login", data={"bot_token": bots[0].token}))["token"]
        return User(program, token, bots[0])

    await robot("logOut")
    robot = await anew()
    answers = await asyncio.gather(*(robot("sendMessage", chat_id=TEAM, text=f"at once {n}") for n in range(20)))
    same([m["text"] for m in answers], [f"at once {n}" for n in range(20)])
    await robot("logOut")
    robot = await anew()
    has(await robot("resolvePeer", chat_id=TEAM), {"input_peer": {"_": "inputPeerChannel", "channel_id": 501}, "access_hash": str(501 * 3 + 7001)})
    has(await robot("resolvePeer", chat_id=1002), {"input_peer": {"_": "inputPeerUser", "user_id": 1002}, "access_hash": str(1002 * 7 + 7001)})
    has(await robot("resolvePeer", chat_id=small), {"input_peer": {"_": "inputPeerChat", "chat_id": 77}})
    has(await robot("resolvePeer", chat_id="me"), {"input_peer": {"_": "inputPeerSelf"}})
    has((await robot("raw/channels.getChannels", id=json.dumps([NEWS])))["chats"][0], {"id": 502, "access_hash": 502 * 3 + 7001})
    world.add(Room(503, "Not for robots"))
    for method, more in (("resolvePeer", {}), ("getChat", {}), ("sendMessage", {"text": "x"})):
        for chat in (-1000000000503, -1000000999999):
            answer = await robot(method, False, chat_id=chat, **more)
            has(answer, {"ok": False, "error_code": 400, "description": "Bad Request: chat not found", "telegram_error": "400 CHANNEL_INVALID"})
    for chat, why in ((999999, "400 PEER_ID_INVALID"), (-999, "400 CHAT_ID_INVALID")):
        has(await robot("resolvePeer", False, chat_id=chat), {"ok": False, "error_code": 400, "telegram_error": why})
    return world, program


async def run(name):
    began = time.time()
    world = program = None
    try:
        world, program = await asyncio.wait_for(tests[name](), 100)
        if world.log or world.unknown:
            raise Wrong("fake Telegram: " + "\n".join(world.log[:3]) + str(dict(world.unknown)))
        if program:
            text = open(program.folder + "/console.txt").read()
            if "panicked" in text:
                raise Wrong(text[text.index("thread"):][:600])
            await program.stop()
        no_secrets(name, world)
        if shapes.problems():
            raise Wrong(shapes.problems())
        print(f"GOOD {name} ({time.time() - began:.1f}s)")
        return True
    except Exception as e:
        import traceback
        print(f"BAD  {name}: {e if isinstance(e, Wrong) else traceback.format_exc()[-1500:]}")
        return False


def network():
    commands = ["ip link set lo up"] + [f"ip addr add {ip}/32 dev lo" for ip in telegram.HOMES.values()]
    commands += [f"ip -6 addr add {ip}/128 dev lo nodad" for ip in telegram.SIX.values()]
    for command in commands:
        subprocess.run(command.split(), check=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["names"]:
        print("\n".join(tests))
    else:
        network()
        good = asyncio.run(run(sys.argv[1]))
        sys.stdout.flush()
        os._exit(0 if good else 1)
