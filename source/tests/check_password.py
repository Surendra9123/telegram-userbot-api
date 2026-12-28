# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, hashlib, json, os, subprocess, sys

P = int("C71CAEB9C6B1C9048E6C522F70F13F73980D40238E3E21C14934D037563D930F48198A0AA7C14058229493D22530F4DBFA336F6E0AC925139543AED44CCE7C3720FD51F69458705AC68CD4FE6B6B13ABDC9746512969328454F18FAF8C595F642477FE96BB2A941D5BCD1D4AC8CC49880708FA9B378E3C4F3A9060BEE67CF9A4A4A695811051907E162753B56B0F6B410DBA74D8A84B2A14B3144E0EF1284754FD17ED950D5965B4B9DD46582DB1178D169C6BC465B0D6FF9CA3928FEF5B9AE4E418FC15E83EBEA0F87FA9FF5EED70050DED2849F47BF959D956850CE929851F0D8115F635B105EE2E4E15D04B2454BF6F4FADF034B10403119CD8E3B92FCC5B", 16)
G = 3
ALGO = "passwordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow"
long = lambda n: n.to_bytes(256, "big")
number = lambda b: int.from_bytes(b, "big")
h = lambda *parts: hashlib.sha256(b"".join(parts)).digest()
b64 = lambda b: base64.b64encode(b).decode()


class Lock:
    def __init__(self, password, salt1=b"", salt2=b""):
        self.salt1, self.salt2 = salt1 or os.urandom(40), salt2 or os.urandom(16)
        sh = lambda data, salt: h(salt, data, salt)
        first = sh(sh(password.encode(), self.salt1), self.salt2)
        x = sh(hashlib.pbkdf2_hmac("sha512", first, self.salt1, 100000), self.salt2)
        self.v = pow(G, number(x), P)

    def question(self):
        self.b = number(os.urandom(256))
        self.srp_id = number(os.urandom(7))
        self.B = (number(h(long(P), long(G))) * self.v + pow(G, self.b, P)) % P
        algo = {"_": ALGO, "salt1": b64(self.salt1), "salt2": b64(self.salt2), "g": G, "p": b64(long(P))}
        return algo, b64(long(self.B)), self.srp_id

    def right(self, a, m1):
        u = number(h(a, long(self.B)))
        shared = pow(number(a) * pow(self.v, u, P) % P, self.b, P)
        mixed = bytes(x ^ y for x, y in zip(h(long(P)), h(long(G))))
        return m1 == h(mixed, h(self.salt1), h(self.salt2), a, long(self.B), h(long(shared)))


if __name__ == "__main__":
    wrong = 0
    for i in range(6):
        password = ["secret", "päss wörd 🏟", "x" * 300][i % 3]
        lock = Lock(password)
        algo, theirs, _ = lock.question()
        for given in (password, password + "1"):
            about = {"password": given, "algo": algo, "srp_B": theirs, "ours": b64(os.urandom(256))}
            answer = json.loads(subprocess.run([sys.argv[1], "password"], input=json.dumps(about), capture_output=True, text=True, check=True).stdout)
            good = lock.right(base64.b64decode(answer["A"]), base64.b64decode(answer["M1"]))
            wrong += good != (given == password)
    bad = dict(about, algo=dict(algo, p=b64(long(P + 2))))
    refused = "error" in json.loads(subprocess.run([sys.argv[1], "password"], input=json.dumps(bad), capture_output=True, text=True, check=True).stdout)
    print(f"password proof: {wrong} of 12 wrong, unsafe numbers refused: {refused}")
    sys.exit(bool(wrong) or not refused)
