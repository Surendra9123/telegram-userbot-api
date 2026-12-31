# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, os, re, struct, zlib

PLAIN = {"int", "long", "double", "string", "bytes", "int128", "int256", "Bool", "true"}
VECTOR, YES, NO = 0x1cb5c415, 0x997275b5, 0xbc799737


class Schema:
    def __init__(self, path):
        self.by_id, self.by_name, functions = {}, {}, False
        for line in open(path):
            line = line.strip()
            if line == "---functions---":
                functions = True
            found = re.match(r"^([\w.]+)#([0-9a-f]+) (.*?)= ([\w.<>!]+);$", line)
            if not found or found[1] in ("vector", "boolTrue", "boolFalse", "true"):
                continue
            name, number, rest, gives = found.groups()
            fields = []
            for part in rest.split():
                if part.startswith("{") or part.endswith("}"):
                    continue
                field, kind = part.split(":", 1)
                flag = re.match(r"^(flags\d*)\.(\d+)\?(.*)$", kind)
                fields.append((field, flag[3] if flag else kind, (flag[1], int(flag[2])) if flag else None))
            entry = (name, int(number, 16), fields, gives, functions)
            self.by_id[entry[1]] = entry
            self.by_name[name] = entry

    def write(self, value):
        if value["_"] == "unknown object":
            return struct.pack("<I", 0xFEEDBEE1) + value["data"]
        name, number, fields, _, _ = self.by_name[value["_"]]
        known = {f for f, k, _ in fields if k != "#"} | {"_"}
        assert set(value) <= known, f"{name} has no {set(value) - known}"
        out, flags = [struct.pack("<I", number)], {}
        for field, kind, flag in fields:
            if flag and value.get(field) is not None and value[field] is not False:
                flags[flag[0]] = flags.get(flag[0], 0) | 1 << flag[1]
            if flag and kind == "Bool" and field in value:
                flags[flag[0]] = flags.get(flag[0], 0) | 1 << flag[1]
        for field, kind, flag in fields:
            if kind == "#":
                out.append(struct.pack("<I", flags.get(field, 0)))
            elif kind == "true" or flag and not flags.get(flag[0], 0) >> flag[1] & 1:
                continue
            else:
                out.append(self.write_value(kind, value[field]))
        return b"".join(out)

    def write_value(self, kind, v):
        if kind == "int":
            return struct.pack("<i", v)
        if kind == "long":
            return struct.pack("<q", v)
        if kind == "double":
            return struct.pack("<d", v)
        if kind == "string":
            return text(v.encode())
        if kind == "bytes":
            return text(v if isinstance(v, bytes) else base64.b64decode(v))
        if kind in ("int128", "int256"):
            return v if isinstance(v, bytes) else base64.b64decode(v)
        if kind == "Bool":
            return struct.pack("<I", YES if v else NO)
        inner = re.match(r"^[Vv]ector<(.*)>$", kind)
        if inner:
            return struct.pack("<II", VECTOR, len(v)) + b"".join(self.write_value(inner[1], x) for x in v)
        return self.write(v)

    def read(self, data):
        r = Reader(data)
        out = self.read_object(r)
        assert r.at == len(data), f"{len(data) - r.at} bytes left after {out}"
        return out

    def read_object(self, r):
        number = r.word()
        if number in (YES, NO):
            return number == YES
        name, _, fields, _, _ = self.by_id[number]
        out, flags = {"_": name}, {}
        for field, kind, flag in fields:
            if kind == "#":
                flags[field] = r.word()
            elif flag and not flags[flag[0]] >> flag[1] & 1:
                continue
            else:
                out[field] = True if kind == "true" else self.read_value(kind, r)
        return out

    def read_value(self, kind, r):
        if kind == "int":
            return struct.unpack("<i", r.take(4))[0]
        if kind == "long":
            return struct.unpack("<q", r.take(8))[0]
        if kind == "double":
            return struct.unpack("<d", r.take(8))[0]
        if kind == "string":
            return r.text().decode()
        if kind == "bytes":
            return base64.b64encode(r.text()).decode()
        if kind in ("int128", "int256"):
            return base64.b64encode(r.take(16 if kind == "int128" else 32)).decode()
        inner = re.match(r"^[Vv]ector<(.*)>$", kind)
        if inner:
            assert r.word() == VECTOR
            return [self.read_value(inner[1], r) for _ in range(r.word())]
        return self.read_object(r)


class Reader:
    def __init__(self, data):
        self.data, self.at = data, 0

    def take(self, n):
        out = self.data[self.at:self.at + n]
        assert len(out) == n, "too short"
        self.at += n
        return out

    def word(self):
        return struct.unpack("<I", self.take(4))[0]

    def text(self):
        n = self.take(1)[0]
        head = 1
        if n == 254:
            n, head = int.from_bytes(self.take(3), "little"), 4
        out = self.take(n)
        self.take(-(head + n) % 4)
        return out


def text(b):
    head = bytes([len(b)]) if len(b) < 254 else b"\xfe" + len(b).to_bytes(3, "little")
    return head + b + b"\0" * (-(len(head) + len(b)) % 4)


HERE = os.path.dirname(os.path.abspath(__file__))
