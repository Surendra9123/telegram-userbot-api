# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, base64, collections, hmac, json, os, socket, ssl, struct, time, zlib
from hashlib import sha256
from pyrogram.crypto import aes

TAGS = {b"\xef" * 4: "abridged", b"\xee" * 4: "intermediate", b"\xdd" * 4: "padded"}
STARTS = {"abridged": b"\xef", "intermediate": b"\xee" * 4, "padded": b"\xdd" * 4}
FORBIDDEN = [b"HEAD", b"POST", b"GET ", b"OPTI", b"\xdd" * 4, b"\xee" * 4, b"\x16\x03\x01\x02"]
RECORD, CCS = b"\x17\x03\x03", b"\x14\x03\x03\x00\x01\x01"
OPEN, DATA, CLOSE, WINDOW, PING, PONG, HELLO, WELCOME, BYE = 1, 2, 3, 4, 5, 6, 0x10, 0x11, 0x1f


class Stream:
    def __init__(self, key, iv):
        self.key, self.iv, self.state = key, bytearray(iv), bytearray(1)

    def __call__(self, data):
        return aes.ctr256_encrypt(bytes(data), self.key, self.iv, self.state) if data else b""


class Hidden:
    def __init__(self, start, secret=None):
        assert start[0] != 0xef and start[:4] not in FORBIDDEN and start[4:8] != bytes(4), "a start that Telegram refuses"
        both = start[8:56]
        self.read = Stream(*self.keys(both, secret))
        self.write = Stream(*self.keys(both[::-1], secret))
        plain = self.read(start)
        self.kind = TAGS.get(plain[56:60])
        self.dc = struct.unpack_from("<h", plain, 60)[0]

    @staticmethod
    def keys(both, secret):
        return sha256(both[:32] + secret).digest() if secret else both[:32], both[32:]


class Wire:
    def __init__(self, secret=None):
        self.buf, self.kind, self.hidden, self.count, self.sent = b"", None, None, 0, 0
        self.secret = secret

    def name(self):
        return ("obfuscated_" if self.hidden else "") + self.kind

    def begin(self):
        if self.buf[:1] == b"\xef":
            self.kind, self.buf = "abridged", self.buf[1:]
        elif len(self.buf) >= 8 and self.buf[:4] in TAGS:
            self.kind, self.buf = TAGS[self.buf[:4]], self.buf[4:]
        elif len(self.buf) >= 8 and self.buf[4:8] == bytes(4):
            self.kind = "full"
        elif len(self.buf) >= 64:
            self.hidden = Hidden(self.buf[:64], self.secret)
            self.kind = self.hidden.kind
            assert self.kind, "an unknown transport"
            self.buf = self.hidden.read(self.buf[64:])

    def feed(self, data):
        self.buf += self.hidden.read(data) if self.hidden else data
        if not self.kind:
            self.begin()
        out = []
        while self.kind and self.buf:
            packet = getattr(self, self.kind)()
            if packet is None:
                break
            out.append(packet)
        return out

    def cut(self, at, size, after=0):
        if len(self.buf) < at + size + after:
            return None
        packet, self.buf = self.buf[at:at + size], self.buf[at + size + after:]
        return packet

    def abridged(self):
        if self.buf[0] < 127:
            return self.cut(1, self.buf[0] * 4)
        return self.cut(4, int.from_bytes(self.buf[1:4], "little") * 4) if len(self.buf) >= 4 else None

    def intermediate(self):
        size = struct.unpack_from("<I", self.buf)[0] if len(self.buf) >= 4 else None
        assert size is None or size < 1 << 24, "a wrong length"
        return None if size is None else self.cut(4, size)

    def padded(self):
        packet = self.intermediate()
        if packet is None:
            return None
        if packet[:8] == bytes(8):
            return packet[:20 + struct.unpack_from("<I", packet, 16)[0]]
        return packet[:24 + (len(packet) - 24) // 16 * 16]

    def full(self):
        if len(self.buf) < 4:
            return None
        size, whole = struct.unpack_from("<I", self.buf)[0], self.buf
        assert 12 <= size < 1 << 24, "a wrong length"
        packet = self.cut(8, size - 12, 4)
        if packet is None:
            return None
        assert struct.unpack_from("<I", whole, 4)[0] == self.count, "a wrong number"
        assert zlib.crc32(whole[:size - 4]) == struct.unpack_from("<I", whole, size - 4)[0], "a wrong checksum"
        self.count += 1
        return packet

    def wrap(self, packet):
        n = len(packet)
        if self.kind == "abridged":
            data = (bytes((n // 4,)) if n < 508 else b"\x7f" + (n // 4).to_bytes(3, "little")) + packet
        elif self.kind == "full":
            data = struct.pack("<II", n + 12, self.sent) + packet
            data += struct.pack("<I", zlib.crc32(data))
            self.sent += 1
        else:
            packet += os.urandom(os.urandom(1)[0] % 16) if self.kind == "padded" else b""
            data = struct.pack("<I", len(packet)) + packet
        return self.hidden.write(data) if self.hidden else data


def greeting(hello, secret, domain):
    assert hello[:3] == b"\x16\x03\x01" and hello[5] == 1 and len(hello) == 5 + struct.unpack(">H", hello[3:5])[0], "a wrong greeting"
    given, blank = hello[11:43], hello[:11] + bytes(32) + hello[43:]
    wanted = hmac.new(secret, blank, sha256).digest()
    assert wanted[:28] == given[:28], "the greeting does not know the secret"
    said = struct.unpack("<I", bytes(a ^ b for a, b in zip(wanted[28:], given[28:])))[0]
    assert abs(said - time.time()) < 10, "the greeting has a wrong time"
    at = 43 + 1 + hello[43]
    at += 2 + struct.unpack_from(">H", hello, at)[0]
    at += 1 + hello[at]
    end, seen = at + 2 + struct.unpack_from(">H", hello, at)[0], {}
    assert end == len(hello), "a wrong length in the greeting"
    at += 2
    while at < end:
        kind, size = struct.unpack_from(">HH", hello, at)
        assert kind not in seen, "an extension twice"
        seen[kind], at = hello[at + 4:at + 4 + size], at + 4 + size
    assert at == end and seen[0][5:] == domain.encode(), "a wrong name in the greeting"
    answer = b"\x16\x03\x03" + struct.pack(">H", 122) + b"\x02\x00\x00\x76\x03\x03" + bytes(32) + os.urandom(84) + CCS
    noise = os.urandom(1000 + os.urandom(1)[0])
    answer += RECORD + struct.pack(">H", len(noise)) + noise
    return answer[:11] + hmac.new(secret, given + answer, sha256).digest() + answer[43:]


def real_site_accepts(hello, cert):
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(*cert)
    context.set_alpn_protocols(["h2", "http/1.1"])
    given, answer = ssl.MemoryBIO(), ssl.MemoryBIO()
    site = context.wrap_bio(given, answer, server_side=True)
    given.write(hello)
    try:
        site.do_handshake()
    except ssl.SSLWantReadError:
        pass
    found = answer.read()
    return found[:1] == b"\x16" and found[5] == 2


class Proxy:
    def __init__(self, world, kind, port, exit, login=None, secret=None, domain=None, cert=None, host="127.0.0.1", delay=0.0, path=""):
        self.path = path
        self.world, self.kind, self.port, self.exit, self.login, self.secret = world, kind, port, exit, login, secret
        self.domain, self.cert, self.host, self.delay = domain, cert, host, delay
        self.seen, self.writers, self.sessions, self.hellos, self.astray = collections.Counter(), set(), {}, [], None
        self.is_silent = self.is_mute = False

    async def start(self):
        context = None
        if self.kind in ("https", "web"):
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(*self.cert)
        self.server = await asyncio.start_server(self.line, self.host, self.port, ssl=context)
        return self

    async def stop(self):
        self.server.close()
        for writer in list(self.writers):
            writer.transport.abort()
        await asyncio.sleep(0)

    async def onward(self, ip, port):
        await asyncio.sleep(self.delay)
        self.seen[ip] += 1
        ip = self.astray or ip
        return await asyncio.open_connection(ip, port, local_addr=None if ":" in ip else (self.exit, 0))

    async def copy(self, reader, writer, change=lambda data: data):
        try:
            while data := await reader.read(65536):
                writer.write(change(data))
                await writer.drain()
        except (ConnectionError, OSError):
            pass
        writer.close()

    async def both(self, a, b, there=lambda data: data, back=lambda data: data):
        self.writers.add(b[1])
        try:
            await asyncio.gather(self.copy(a[0], b[1], there), self.copy(b[0], a[1], lambda data: b"" if self.is_mute else back(data)))
        finally:
            self.writers.discard(b[1])

    async def line(self, reader, writer):
        self.writers.add(writer)
        self.seen["lines"] += 1
        try:
            await getattr(self, self.kind)(reader, writer)
        except (asyncio.IncompleteReadError, ConnectionError, OSError):
            pass
        except AssertionError as e:
            self.world.log.append(f"{self.kind} proxy: {e}")
        finally:
            self.writers.discard(writer)
            writer.close()

    async def socks4(self, reader, writer):
        version, command, port, ip = struct.unpack(">BBH4s", await reader.readexactly(8))
        user = (await reader.readuntil(b"\0"))[:-1].decode()
        assert (version, command) == (4, 1)
        if self.login and user != self.login[0]:
            return writer.write(b"\0\x5d" + bytes(6))
        there = await self.onward(socket.inet_ntoa(ip), port)
        writer.write(b"\0\x5a" + bytes(6))
        await self.both((reader, writer), there)

    async def socks5(self, reader, writer):
        version, count = await reader.readexactly(2)
        ways = await reader.readexactly(count)
        assert version == 5
        if self.login:
            if 2 not in ways:
                return writer.write(b"\x05\xff")
            writer.write(b"\x05\x02")
            assert (await reader.readexactly(1)) == b"\1"
            user = await reader.readexactly((await reader.readexactly(1))[0])
            password = await reader.readexactly((await reader.readexactly(1))[0])
            good = (user.decode(), password.decode()) == self.login
            writer.write(b"\1\0" if good else b"\1\1")
            if not good:
                self.seen["wrong login"] += 1
                return
        else:
            writer.write(b"\x05\0")
        version, command, _, kind = await reader.readexactly(4)
        ip = await reader.readexactly({1: 4, 4: 16}[kind])
        port = struct.unpack(">H", await reader.readexactly(2))[0]
        assert (version, command) == (5, 1)
        try:
            there = await self.onward(socket.inet_ntop(socket.AF_INET if kind == 1 else socket.AF_INET6, ip), port)
        except OSError:
            return writer.write(b"\x05\x05\0\x01" + bytes(6))
        writer.write(b"\x05\0\0\x03\x05hello\0\x50" if self.exit.endswith("2") else b"\x05\0\0\x01" + bytes(6))
        await self.both((reader, writer), there)

    async def http(self, reader, writer):
        head = (await reader.readuntil(b"\r\n\r\n")).decode().split("\r\n")
        what, place, version = head[0].split(" ")
        headers = {k.lower(): v for k, v in (h.split(": ", 1) for h in head[1:] if h)}
        assert (what, version, headers["host"]) == ("CONNECT", "HTTP/1.1", place)
        if self.login and headers.get("proxy-authorization") != "Basic " + base64.b64encode(":".join(self.login).encode()).decode():
            return writer.write(b"HTTP/1.1 407 Who are you\r\nProxy-Authenticate: Basic\r\nContent-Length: 0\r\n\r\n")
        ip, port = place.rsplit(":", 1)
        there = await self.onward(ip.strip("[]"), int(port))
        writer.write(b"HTTP/1.1 200 Connection established\r\nVia: test\r\n\r\n")
        await self.both((reader, writer), there)

    https = http

    async def hidden(self, start):
        hidden = Hidden(start, self.secret[-16:])
        assert hidden.kind, "the start was not made with the secret"
        assert len(self.secret) == 16 or hidden.kind == "padded", "this secret needs padding"
        self.seen[hidden.kind] += 1
        assert abs(hidden.dc) in self.world.homes, f"data center {hidden.dc} is unknown"
        there = await self.onward(self.world.homes[abs(hidden.dc)], 443)
        there[1].write(STARTS[hidden.kind])
        return hidden, there

    async def mtproxy(self, reader, writer):
        if self.domain:
            return await self.disguised(reader, writer)
        try:
            hidden, there = await self.hidden(await reader.readexactly(64))
        except AssertionError:
            self.seen["refused"] += 1
            while await reader.read(100) and self.is_silent:
                pass
            return
        await self.both((reader, writer), there, hidden.read, hidden.write)

    async def disguised(self, reader, writer):
        head = await reader.readexactly(5)
        hello = head + await reader.readexactly(struct.unpack(">H", head[3:])[0])
        self.hellos.append(hello)
        if self.is_silent:
            return writer.write(b"\x15\x03\x03\0\x02\x02\x28")
        writer.write(greeting(hello, self.secret[-16:], self.domain))
        assert await reader.readexactly(6) == CCS, "no change of ciphers"

        async def record():
            head = await reader.readexactly(5)
            assert head[:3] == RECORD, "no record of application data"
            return await reader.readexactly(struct.unpack(">H", head[3:])[0])

        def records(data):
            data = hidden.write(data)
            return b"".join(RECORD + struct.pack(">H", len(data[i:i + 5000])) + data[i:i + 5000] for i in range(0, len(data), 5000))
        begun = b""
        while len(begun) < 64:
            begun += await record()
        hidden, there = await self.hidden(begun[:64])
        there[1].write(hidden.read(begun[64:]))

        async def up():
            try:
                while True:
                    there[1].write(hidden.read(await record()))
                    await there[1].drain()
            except (asyncio.IncompleteReadError, ConnectionError, OSError):
                there[1].close()
        await asyncio.gather(up(), self.copy(there[0], writer, records))

    async def web(self, reader, writer):
        while True:
            head = (await reader.readuntil(b"\r\n\r\n")).decode().split("\r\n")
            what, path, _ = head[0].split(" ")
            headers = {k.lower(): v for k, v in (h.split(": ", 1) for h in head[1:] if h)}
            body = await reader.readexactly(int(headers.get("content-length", 0)))
            status, more, data = await self.page(what, path, body)
            lines = [f"HTTP/1.1 {status} X", *([] if status == 204 else [f"Content-Length: {len(data)}"]), *(f"{k}: {v}" for k, v in more.items())]
            writer.write("\r\n".join(lines).encode() + b"\r\n\r\n" + data)
            await writer.drain()

    async def page(self, what, path, body):
        base = f"/{self.path}/api/v1/session" if self.path else "/api/v1/session"
        if (what, path) == ("POST", base):
            secret = self.secret
            what_for = f"tdesktop-web-proxy-bridge-v2\nrelay.test\n{self.path}" if self.path else "tdesktop-web-proxy-bridge-v1\nrelay.test"
            wanted = hmac.new(secret, what_for.encode(), sha256).digest()
            if json.loads(body)["bridge"] != base64.urlsafe_b64encode(wanted).rstrip(b"=").decode():
                return 403, {}, b""
            name = os.urandom(8).hex()
            self.sessions[name] = Relayed(self)
            return 200, {"Content-Type": "application/json"}, json.dumps({"id": name, "cursor": 5}).encode()
        name, _, rest = path[len(base) + 1:].partition("/")
        session = self.sessions.get(name)
        if not session:
            return 404, {}, b""
        if what == "DELETE":
            self.seen["deleted"] += 1
            self.sessions.pop(name).close()
            return 200, {}, b""
        what, _, query = rest.partition("?")
        given = dict(p.split("=") for p in query.split("&"))
        if what == "up":
            return await session.up(int(given["seq"]), body), {}, b""
        return await session.down(int(given["cursor"]), int(given["wait"]) / 1000)


def frame(kind, stream, body=b""):
    return struct.pack(">II", kind << 24 | stream, len(body)) + body


class Relayed:
    def __init__(self, proxy):
        self.proxy, self.seq, self.cursor, self.out, self.news = proxy, 0, 5, b"", asyncio.Event()
        self.start, self.hidden, self.there, self.credit, self.room, self.task, self.open, self.waited = b"", None, None, 4 << 20, 4 << 20, None, False, asyncio.Event()

    def close(self):
        if self.there:
            self.there[1].close()

    def tell(self, *what):
        self.out += frame(*what)
        self.news.set()

    async def up(self, seq, body):
        assert seq == self.seq, "a wrong number of a relay request"
        self.seq += 1
        at = 0
        while at < len(body):
            head, size = struct.unpack_from(">II", body, at)
            kind, stream, data = head >> 24, head & 0xffffff, body[at + 8:at + 8 + size]
            at += 8 + size
            self.proxy.seen[kind] += 1
            if kind == HELLO:
                assert (stream, data) == (0, b"\1")
                self.tell(WELCOME, 0)
                self.tell(PING, 0, b"abc")
            elif kind == OPEN:
                assert stream == 1 and not self.open
                self.open = True
            elif kind == DATA:
                assert self.open and size <= 65536
                self.room -= size
                assert self.room >= 0, "more data than allowed"
                await self.data(data)
                self.room += size
                self.tell(WINDOW, 1, struct.pack(">I", size))
            elif kind == WINDOW:
                self.credit += struct.unpack(">I", data)[0]
                self.waited.set()
            elif kind == PONG:
                assert data == b"abc"
        return 200

    async def data(self, data):
        if self.hidden:
            self.there[1].write(self.hidden.read(data))
            return await self.there[1].drain()
        self.start += data
        if len(self.start) >= 64:
            self.hidden, self.there = await self.proxy.hidden(self.start[:64])
            self.there[1].write(self.hidden.read(self.start[64:]))
            self.task = asyncio.create_task(self.back())

    async def back(self):
        try:
            while data := await self.there[0].read(30000):
                while self.credit < len(data):
                    self.waited.clear()
                    await self.waited.wait()
                self.credit -= len(data)
                self.tell(DATA, 1, self.hidden.write(data))
        except (ConnectionError, OSError):
            pass
        self.tell(CLOSE, 1)

    async def down(self, cursor, wait):
        assert cursor == self.cursor, "a wrong cursor"
        if not self.out:
            self.news.clear()
            try:
                await asyncio.wait_for(self.news.wait(), min(wait, 2))
            except asyncio.TimeoutError:
                return 204, {"X-Cursor": str(self.cursor)}, b""
        data, self.out = self.out, b""
        self.cursor += len(data)
        return 200, {"X-Cursor": str(self.cursor)}, data
