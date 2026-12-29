# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, json, os, random, subprocess, sys
from urllib.parse import quote, unquote
from pyrogram.connection import proxy as theirs

rng = random.Random(7)
key = lambda: os.urandom(16)
urlsafe = lambda b: base64.urlsafe_b64encode(b).decode().rstrip("=")


def secret(web=False):
    kinds = [key(), b"\xdd" + key(), b"\xee" + key() + b"www.example.org", key()[:9], b"\xdd" + key() + b"x", b"\xee" + key(), b"\xaa" + key()]
    data = rng.choice(kinds[:3] * 4 + kinds[3:])
    return rng.choice([data.hex(), data.hex().upper(), urlsafe(data), base64.b64encode(data).decode()])


def host():
    return rng.choice(["1.2.3.4", "proxy.example.org", "Proxy.Example.ORG", "relay.test", "localhost"])


def port():
    return rng.choice([443, 1080, 8080, 1, 65535])


def link():
    site = rng.choice(["https://t.me/", "http://telegram.me/", "t.me/", "tg://", "https://www.telegram.dog/", "https://t.org/"])
    kind = rng.choice(["proxy", "socks", "webproxy"])
    more = {"proxy": f"&port={port()}&secret={quote(secret(), safe='')}", "webproxy": f"&secret={quote(secret(), safe='')}",
            "socks": f"&port={port()}" + rng.choice(["", f"&user={quote('a b@:/ü')}&pass={quote('p#%?&=')}"])}[kind]
    return f"{site}{kind}?{rng.choice(['server', 'host']) if kind == 'webproxy' else 'server'}={host()}{more}"


def whole():
    kind = rng.choice(["socks4", "socks5", "http", "mtproxy", "web"])
    out = {"scheme": kind, "hostname": host(), "port": port() if kind != "web" else 443}
    if kind in ("mtproxy", "web"):
        out["secret"] = secret()
    elif rng.random() < 0.5:
        out |= {"username": "me:x" if kind != "http" else "me", "password": "p@ss:word"}
    return out


def url():
    login = rng.choice(["", "me:secret@", "me:p%40ss@"])
    return f"{rng.choice(['socks4', 'socks5', 'http', 'SOCKS5'])}://{login}{host()}:{port()}"


def told(given):
    try:
        found = theirs.normalize_proxy(given)
    except ValueError:
        return None
    full = getattr(found, "secret", None)
    name = type(found).__name__.removesuffix("Proxy").lower().replace("mt", "mtproxy")
    clean = unquote if isinstance(given, str) and "%40ss" in given else str
    login = [clean(found.username or ""), clean(found.password or "")] if full is None and (found.username or found.password) else None
    return [name, found.hostname.lower(), getattr(found, "port", 443), login, full[-16:].hex() if full else None, bool(full) and (len(full) == 17 or bool(getattr(found, "sni_hostname", None))), getattr(found, "sni_hostname", None), ""]


def with_path():
    data = key()
    marked, name = urlsafe(b"\x70" + data), rng.choice(["web", "tg"])
    path = rng.choice(["a", "a/b-c/d_e", "x9", "", "-a", "a//b", "a b", "a" * 129])
    site = rng.choice(["relay.test", "Relay.Test", "relay", "1.2.3.4", "a.b.7", "a.0x1f", "-a.b"])
    text = f"tg://webproxy?server={quote(site + '/' + path if path else site, safe='')}&secret={marked}"
    if name == "web":
        text = f"web://{data.hex()}@{site}/{path}"
    fine = site.lower() == "relay.test" and path in ("a", "a/b-c/d_e", "x9", "")
    return text, ["web", "relay.test", 443, None, data.hex(), False, None, path] if fine else None


paths = [with_path() for _ in range(300)]
cases = [rng.choice([link, whole, url])() for _ in range(3000)]
found = json.loads(subprocess.run([sys.argv[1], "proxy"], input=json.dumps(cases + [p[0] for p in paths]), capture_output=True, text=True, check=True).stdout)
wrong, good = [], 0
for case, (ours, again) in zip(cases, found):
    wanted = told(case)
    good += wanted is not None
    if ours != wanted or again != ours:
        wrong.append((case, wanted, ours, again))
for (text, wanted), (ours, again) in zip(paths, found[len(cases):]):
    if ours != wanted or again != ours:
        wrong.append((text, wanted, ours, again))
for one in wrong[:10]:
    print(*one, sep="\n    ")
print(f"{len(cases)} proxies, {good} of them right: {len(cases) - len(wrong)} are read as in Kurigram and written back the same, {len(wrong)} differ")
sys.exit(bool(wrong))
