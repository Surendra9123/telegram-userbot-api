# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, functools, gzip, json, os, platform, shutil, statistics, struct, subprocess, sys, time
from importlib import metadata

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.environ["FAKE"])
os.chdir(os.environ["FAKE"])
import telegram, tl
from telegram import Person, World

MESSAGES, ROUNDS, WIDTH, ACCOUNTS, MEGABYTES = 2000, 3, 50, 20, 100
LIBRARIES, WITH_HANDLERS = ("server", "pipe", "kurigram", "telethon"), ("action", "function", "kurigram", "telethon")
KINDS, ONE_IN, SINGLE = (*LIBRARIES, "action", "function"), 100, 300
PACKAGES = {"kurigram": ["Kurigram", "kuricrypt", "uvloop"], "telethon": ["Telethon", "cryptg", "uvloop"]}
WORK = os.environ["WORK"]
telegram.SCHEMA.by_id[0x7abe77ec] = telegram.SCHEMA.by_name["ping"] = ("ping", 0x7abe77ec, [("ping_id", "long", None)], "Pong", True)


class Conn(telegram.Conn):
    def strict(self, *_):
        return 0

    def message(self, session, number, seq, body):
        if struct.unpack_from("<I", body)[0] == telegram.GZIP:
            body = gzip.decompress(tl.Reader(body[4:]).text())
        if struct.unpack_from("<I", body)[0] == 0x7abe77ec:
            return self.later({"_": "pong", "msg_id": number, "ping_id": struct.unpack_from("<q", body, 4)[0]}, content=False)
        super().message(session, number, seq, body)


telegram.Conn = Conn


class Telegram(World):
    def __init__(self):
        super().__init__()
        self.news = asyncio.Event()

    def answer(self, session, q):
        if q["_"] == "messages.sendMessage":
            self.news.set()
        if q["_"] == "help.getConfig":
            home = {"_": "dcOption", "ip_address": telegram.HOMES[2], "port": 443, "id": 2}
            fields = telegram.SCHEMA.by_name["config"][2]
            usual = {"int": 0, "string": "", "Bool": False}
            return {"_": "config", **{f: usual[k] for f, k, flag in fields if not flag and k in usual}, "this_dc": 2, "dc_options": [home], "date": int(self.time()), "expires": int(self.time()) + 3600}
        return super().answer(session, q)


def clock(pid):
    return time.clock_gettime(~pid << 3 | 2)


def memory(pid, what="VmRSS"):
    return int(open(f"/proc/{pid}/status").read().split(what + ":")[1].split()[0]) / 1024


def size(names):
    seen, left = set(), list(names)
    while left:
        name = left.pop()
        if name.lower() in seen:
            continue
        seen.add(name.lower())
        for need in metadata.requires(name) or []:
            if "extra" not in need:
                left.append(functools.reduce(lambda text, sign: text.split(sign)[0], " ;<>=!~[(", need))
    files = {file.locate().resolve() for name in seen for file in metadata.files(name) or []}
    return sum(file.stat().st_size for file in files if file.is_file() and file.suffix != ".pyc") / (1 << 20)


class Side:
    async def start(self, kind, about):
        self.process = await asyncio.create_subprocess_exec(sys.executable, os.path.join(HERE, "clients.py"), kind, stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE, cwd=about["folder"])
        self.say(about)
        found = await self.do("start")
        self.pid, self.script = found["pid"], self.process.pid
        return found["ready"]

    def say(self, value):
        self.process.stdin.write(json.dumps(value).encode() + b"\n")

    async def do(self, *what):
        self.say(what)
        line = await asyncio.wait_for(self.process.stdout.readline(), 120)
        if not line:
            raise SystemExit(f"{what[0]} has failed")
        return json.loads(line)

    async def cost(self, work):
        before, script, began = clock(self.pid), clock(self.script), time.monotonic()
        await work
        own = clock(self.pid) - before
        return own, own if self.script == self.pid else own + clock(self.script) - script, time.monotonic() - began


async def handlers(side, world, friend, me, rounds, out):
    me.next_id = max(me.next_id, 1000)
    await side.do("answer")

    async def answered(count):
        while len(world.sent) < count:
            world.news.clear()
            await world.news.wait()

    async def busy(one_in, count=MESSAGES):
        goal = len(world.sent) + count // one_in
        for number in range(count):
            world.say(friend, me, f"/price {number}" if number % one_in == one_in - 1 else f"Message number {number} of the comparison")
            if number % 20 == 19:
                await asyncio.sleep(0)
        await asyncio.wait_for(answered(goal), 30)
    await busy(1, 500)
    await rounds("busy", lambda: busy(ONE_IN))
    await rounds("answers", lambda: busy(1))
    waits = []
    for number in range(SINGLE):
        await asyncio.sleep(0.002)
        began = time.perf_counter()
        world.say(friend, me, f"/price {number}")
        await asyncio.wait_for(answered(len(world.sent) + 1), 10)
        waits.append(time.perf_counter() - began)
    out["wait"] = statistics.median(waits) * 1000


async def measure(kind):
    world = Telegram()
    world.rtt = 0.0
    people = [world.add(Person(1001 + n, f"1555{n:07}", name=f"Person {n}", username="ben_b" if n == 1 else f"person_{n}")) for n in range(ACCOUNTS + 2)]
    me, friend = people[:2]
    own = [me, *people[2:]]
    folder = os.path.join(WORK, kind)
    os.makedirs(folder + "/data", mode=0o700)
    keys = []
    for person in own:
        key = telegram.Key(os.urandom(256), 2)
        key.person, key.inited = person, True
        world.keys[key.id] = key
        keys.append(key.whole.hex())
    await world.start()
    side, out = Side(), {}
    about = {"folder": folder, "program": os.environ["PROGRAM"], "trust": telegram.TRUST, "friend": friend.id, "phones": ["+" + p.phone for p in own], "ids": [p.id for p in own], "keys": keys}
    out["ready"] = await side.start(kind, {**about, "began": time.time()})

    async def rounds(name, work):
        found = [await side.cost(work()) for _ in range(ROUNDS)]
        for part, column in (("", 0), ("_all", 1), ("_time", 2)):
            out[name + part] = statistics.median(row[column] for row in found) * 1e6 / MESSAGES

    async def end():
        assert not world.log, world.log[0]
        side.process.kill()
        await world.stop()
        return out
    if kind not in LIBRARIES:
        await handlers(side, world, friend, me, rounds, out)
        return await end()
    await side.do("send", 500, WIDTH)
    await asyncio.sleep(1)
    out["memory"] = memory(side.pid)
    out["memory_all"] = out["memory"] + (0 if side.script == side.pid else memory(side.script))
    await side.do("accounts", ACCOUNTS)
    await asyncio.sleep(1)
    out["account"] = (memory(side.pid) - out["memory"]) / ACCOUNTS
    seen = 0

    async def receive(count):
        nonlocal seen
        seen += count
        waiting = asyncio.create_task(side.do("wait", seen))
        for number in range(count):
            world.say(friend, me, f"Message number {number} of the comparison")
            if number % 20 == 19:
                await asyncio.sleep(0)
        await waiting
    await receive(500)
    before = len(world.sent)
    await rounds("send", lambda: side.do("send", MESSAGES, WIDTH))
    assert len(world.sent) == before + MESSAGES * ROUNDS
    await rounds("receive", lambda: receive(MESSAGES))
    if kind in WITH_HANDLERS:
        await handlers(side, world, friend, me, rounds, out)

    data = os.urandom(1 << 20) * MEGABYTES
    with open(folder + "/film.bin", "wb") as file:
        file.write(data)
    for name, words in (("upload", ("upload", folder + "/film.bin")), ("download", ("download", folder + "/back.bin"))):
        with open(f"/proc/{side.pid}/clear_refs", "w") as peak:
            peak.write("5")
        out[name], out[name + "_all"], out[name + "_time"] = await side.cost(side.do(*words))
        out[name + "_memory"] = memory(side.pid, "VmHWM")
        world.parts.clear()
    with open(folder + "/back.bin", "rb") as file:
        assert file.read() == data
    del data
    world.files.clear()
    out["disk"] = size(PACKAGES[kind]) if kind in PACKAGES else os.path.getsize(os.environ["PROGRAM"]) / (1 << 20)
    return await end()


def machine():
    name = next((line.split(":")[1].strip() for line in open("/proc/cpuinfo") if line.startswith("model name")), platform.machine())
    return f"{name}, {os.cpu_count()} cores"


def network():
    for command in ["ip link set lo up", *[f"ip addr add {ip}/32 dev lo" for ip in telegram.HOMES.values()], *[f"ip -6 addr add {ip}/128 dev lo nodad" for ip in telegram.SIX.values()]]:
        subprocess.run(command.split(), check=True)


if __name__ == "__main__":
    network()
    found = {}
    for kind in sys.argv[2:] or KINDS:
        shutil.rmtree(os.path.join(WORK, kind), ignore_errors=True)
        found[kind] = asyncio.run(measure(kind))
        shutil.rmtree(os.path.join(WORK, kind), ignore_errors=True)
        print(kind, {k: round(v, 2) for k, v in found[kind].items()}, file=sys.stderr, flush=True)
    versions = {name: metadata.version(name) for names in PACKAGES.values() for name in names}
    about = {"source": os.environ.get("SOURCE", ""), "date": time.strftime("%Y-%m-%d", time.gmtime()), "machine": machine(), "python": platform.python_version(), "versions": versions, "messages": MESSAGES, "rounds": ROUNDS, "width": WIDTH, "accounts": ACCOUNTS, "megabytes": MEGABYTES, "one_in": ONE_IN, "single": SINGLE}
    with open(sys.argv[1], "w") as file:
        json.dump({**about, "results": found}, file, indent=1)
