# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, base64, contextlib, json, os, re, struct, subprocess, sys, time

PART = 1 << 20
TEXT = "This is message number {} of the comparison"
ANSWER = "It costs 5 euros"
API = {"API_ID": "12345", "API_HASH": "0123456789abcdef" * 2}


async def many(count, width, work):
    numbers = iter(range(count))

    async def worker():
        for number in numbers:
            await work(number)
    await asyncio.gather(*[worker() for _ in range(width)])


class Client:
    def __init__(self, about):
        self.about, self.seen, self.news = about, 0, asyncio.Event()

    def got(self, count=1):
        self.seen += count
        self.news.set()

    async def wait(self, total):
        while self.seen < total:
            self.news.clear()
            await self.news.wait()


class Program(Client):
    def run(self, *words, **pipes):
        folder = self.about["folder"]
        self.began = time.monotonic()
        env = {**os.environ, **API, "TRUST_KEY": self.about["trust"]}
        return subprocess.Popen([self.about["program"], *words], cwd=folder, env=env, **pipes)

    async def log_in(self, phone):
        state = await self.ask("login", phone_number=phone)
        return await self.ask("login", login=state["login"], code="12345")

    async def start(self):
        await self.open()
        await self.log_in(self.about["phones"][0])
        await self.close()
        await self.open()
        await self.ask("getMe")
        ready = time.monotonic() - self.began
        await self.ask("getChat", chat_id="@ben_b")
        await self.listen()
        return {"pid": self.process.pid, "ready": ready}

    async def send(self, count, width):
        await many(count, width, lambda n: self.ask("sendMessage", chat_id=self.about["friend"], text=TEXT.format(n)))

    async def accounts(self, count):
        await many(count, 4, lambda n: self.log_in(self.about["phones"][n + 1]))


class Server(Program):
    async def open(self):
        with open(self.about["folder"] + "/.env", "w") as settings:
            settings.write("".join(f"{k}={v}\n" for k, v in {**API, "PORT": 8090}.items()))
        self.process, self.lines = self.run(stdout=subprocess.DEVNULL), []
        while True:
            try:
                self.lines.append(await asyncio.open_connection("127.0.0.1", 8090))
                return
            except OSError:
                await asyncio.sleep(0.002)

    async def close(self):
        self.process.terminate()
        self.process.wait()

    async def reply(self, line):
        head = await line[0].readuntil(b"\r\n\r\n")
        return int(re.search(rb"(?i)content-length: (\d+)", head)[1])

    async def ask(self, method, **params):
        place = "/login" if method == "login" else f"/user{self.token}/{method}"
        body = json.dumps(params).encode()
        line = self.lines.pop() if self.lines else await asyncio.open_connection("127.0.0.1", 8090)
        line[1].write(f"POST {place} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {len(body)}\r\n\r\n".encode() + body)
        answer = json.loads(await line[0].readexactly(await self.reply(line)))
        self.lines.append(line)
        if not answer["ok"]:
            raise RuntimeError(f"{method}: {answer}")
        return answer["result"]

    async def log_in(self, phone):
        state = await super().log_in(phone)
        self.token = getattr(self, "token", state["token"])

    async def listen(self):
        self.reading = asyncio.create_task(self.read())

    async def read(self):
        offset = 0
        while True:
            found = await self.ask("getUpdates", offset=offset, timeout=50)
            offset = found[-1]["update_id"] + 1 if found else offset
            self.got(sum("text" in u.get("message", {}) for u in found))

    async def upload(self, path):
        line = await asyncio.open_connection("127.0.0.1", 8090)
        head = b'--part\r\nContent-Disposition: form-data; name="chat_id"\r\n\r\n%d\r\n--part\r\nContent-Disposition: form-data; name="document"; filename="film.bin"\r\n\r\n' % self.about["friend"]
        tail = b"\r\n--part--\r\n"
        size = len(head) + os.path.getsize(path) + len(tail)
        line[1].write(f"POST /user{self.token}/sendDocument HTTP/1.1\r\nHost: localhost\r\nContent-Type: multipart/form-data; boundary=part\r\nContent-Length: {size}\r\n\r\n".encode() + head)
        with open(path, "rb") as file:
            while data := file.read(PART):
                line[1].write(data)
                await line[1].drain()
        line[1].write(tail)
        self.file = json.loads(await line[0].readexactly(await self.reply(line)))["result"]["document"]["file_id"]

    async def download(self, path):
        found = await self.ask("getFile", file_id=self.file)
        line = await asyncio.open_connection("127.0.0.1", 8090, limit=PART)
        line[1].write(f"GET /file/user{self.token}/{found['file_path']} HTTP/1.1\r\nHost: localhost\r\n\r\n".encode())
        left = await self.reply(line)
        with open(path, "wb") as file:
            while left:
                data = await line[0].read(PART)
                left -= file.write(data)


class Pipe(Program):
    async def open(self):
        self.process = self.run("pipe", "data", stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.answers, self.number = {}, 0
        reader = asyncio.StreamReader(limit=1 << 26)
        await asyncio.get_running_loop().connect_read_pipe(lambda: asyncio.StreamReaderProtocol(reader), self.process.stdout)
        self.reading = asyncio.create_task(self.read(reader))

    async def close(self):
        self.process.stdin.close()
        await self.reading
        self.process.wait()

    async def read(self, reader):
        while line := await reader.readline():
            line = json.loads(line)
            if "update" in line:
                self.got("text" in line["update"].get("message", {}))
            else:
                self.answers.pop(line["id"]).set_result(line)

    async def ask(self, method, **params):
        self.number += 1
        self.answers[self.number] = answer = asyncio.get_running_loop().create_future()
        self.process.stdin.write(json.dumps({"id": self.number, "account": getattr(self, "account", None), "method": method, "params": params}).encode() + b"\n")
        self.process.stdin.flush()
        answer = await answer
        if not answer["ok"]:
            raise RuntimeError(f"{method}: {answer}")
        return answer["result"]

    async def log_in(self, phone):
        state = await super().log_in(phone)
        self.account = getattr(self, "account", state["user"]["id"])

    async def listen(self):
        await self.ask("receiveUpdates")

    async def upload(self, path):
        message = await self.ask("sendDocument", chat_id=self.about["friend"], document="file://" + path)
        self.file = message["document"]["file_id"]

    async def download(self, path):
        await self.ask("downloadFile", file_id=self.file, path=path)


def session_of(about, number):
    text = struct.pack(">BI?256sQ?", 2, 12345, False, bytes.fromhex(about["keys"][number]), about["ids"][number], False)
    return base64.urlsafe_b64encode(text).decode().rstrip("=")


class Package(Client):
    async def start(self):
        os.environ.update(TRUST_KEY=self.about["trust"], USERBOT_API_PROGRAM=self.about["program"])
        sys.path.insert(0, os.environ["PACKAGE"])
        import telegram_userbot_api as library
        self.library = library
        self.app = library.Client("data", *API.values(), session_string=session_of(self.about, 0))
        with contextlib.redirect_stdout(sys.stderr):
            await self.app.start()
        await self.app.get_chat("@ben_b")
        return {"pid": self.app._engine.process.pid, "ready": time.time() - self.about["began"]}

    async def answer(self):
        @self.app.on_message(self.library.filters.command("price"))
        async def price(message):
            await message.reply(ANSWER)


class Action(Package):
    async def answer(self):
        self.app.on_message(self.library.filters.command("price")).reply(ANSWER)


class Library(Client):
    async def start(self):
        self.app, self.more = await self.log_in(0), []
        return {"pid": os.getpid(), "ready": time.time() - self.about["began"]}

    async def accounts(self, count):
        for number in range(count):
            self.more.append(await self.log_in(number + 1))


class Kurigram(Library):
    async def log_in(self, number):
        from pyrogram import Client as App, handlers, raw, types
        app = App(f"account{number}", session_string=session_of(self.about, number), in_memory=True)

        async def get_me():
            return await types.User._parse(app, (await app.invoke(raw.functions.users.GetUsers(id=[raw.types.InputUserSelf()])))[0])
        app.get_me = get_me
        placed = app.add_handler(handlers.MessageHandler(self.handle))
        await app.start()
        if not number:
            self.placed = placed
            await app.get_users("ben_b")
        return app

    async def handle(self, app, message):
        if message.text and not message.outgoing:
            self.got()

    async def answer(self):
        from pyrogram import filters
        self.app.remove_handler(*self.placed)

        @self.app.on_message(filters.command("price"))
        async def price(app, message):
            await message.reply(ANSWER)

    async def send(self, count, width):
        await many(count, width, lambda n: self.app.send_message(self.about["friend"], TEXT.format(n)))

    async def upload(self, path):
        self.message = await self.app.send_document(self.about["friend"], path)

    async def download(self, path):
        await self.app.download_media(self.message, path)


class Telethon(Library):
    async def log_in(self, number):
        from telethon import TelegramClient, events
        from telethon.crypto import AuthKey
        from telethon.network import ConnectionTcpAbridged
        from telethon.sessions import MemorySession
        session = MemorySession()
        session.set_dc(2, "149.154.167.51", 443)
        session.auth_key = AuthKey(bytes.fromhex(self.about["keys"][number]))
        app = TelegramClient(session, 12345, "0" * 32, connection=ConnectionTcpAbridged)
        app.add_event_handler(self.handle, events.NewMessage(incoming=True))
        await app.connect()
        await app.get_me()
        if not number:
            await app.get_input_entity("ben_b")
        return app

    async def handle(self, event):
        if event.message.message:
            self.got()

    async def answer(self):
        from telethon import events
        self.app.remove_event_handler(self.handle)

        @self.app.on(events.NewMessage(pattern=r"/price\b"))
        async def price(event):
            await event.reply(ANSWER)

    async def send(self, count, width):
        await many(count, width, lambda n: self.app.send_message(self.about["friend"], TEXT.format(n)))

    async def upload(self, path):
        self.message = await self.app.send_file(self.about["friend"], path, force_document=True)

    async def download(self, path):
        await self.app.download_media(self.message, path)


async def main():
    kind = {"server": Server, "pipe": Pipe, "kurigram": Kurigram, "telethon": Telethon, "function": Package, "action": Action}[sys.argv[1]]
    client = kind(json.loads(sys.stdin.readline()))
    loop = asyncio.get_running_loop()
    while line := await loop.run_in_executor(None, sys.stdin.readline):
        what, *params = json.loads(line)
        print(json.dumps(await getattr(client, what)(*params)), flush=True)
    os._exit(0)


try:
    from uvloop import run
except ImportError:
    from asyncio import run
run(main())
