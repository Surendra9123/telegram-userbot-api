# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import ast, re

import facts
from calls import camel, snake
from constants import OBJECT_GIVES, OTHER_PACKAGES, PROOF_NAMES, TRANSFER_WORDS
from facts import text_of

BLOCK = re.compile(r"^```(python|js)[^\n]*\n(.*?)^```$", re.S | re.M)
STRING = re.compile(r'"(?:[^"\\\n]|\\.)*"|/(?:[^/\\\n]|\\.)+/(?=[),])')


class Proof:
    def __init__(self, known):
        self.known = known
        own = facts.python_functions("client.py", "Client")
        self.python = {name: [one for one, _, _ in facts.python_params(function)] for name, function in own.items() if name[0] != "_"}
        self.python |= {snake(name): [one.name for one in method.params] + self.more(name) for name, method in known.methods.items() if snake(name) not in self.python and method.group != "receive"}
        self.python |= {f"on_{name}": ["filters", "group"] for name in known.updates} | {name: ["function"] for name in ("on_start", "on_stop", "on_connect", "on_disconnect")} | {"on_error": ["*errors"], "me": []}
        self.script = {*facts.script_functions(), *(name for name, method in known.methods.items() if method.group != "receive"), *(camel(f"on_{name}") for name in known.updates)}
        self.options = [name for name, _, _ in facts.python_params(own["__init__"])], {*facts.script_options()}
        self.filters = {*facts.python_filters()}, {*facts.script_filters()}
        self.exported = {*ast.literal_eval(re.search(r"^__all__ = (.+)$", text_of("python/telegram_userbot_api/__init__.py"), re.M)[1])}, {*re.findall(r"\w+", re.search(r"^export \{(.+)\};$", text_of("javascript/index.js"), re.M)[1]), "Client"}
        self.gives = {}
        for owner, given, method, fixed in known.shortcuts:
            self.gives.setdefault(owner, {})[given] = [one.name for one in known.methods[method].params if one.name not in fixed] + self.more(method)

    def more(self, method):
        return [*TRANSFER_WORDS["python"]] if method in self.known.uploading else []

    def has(self, kind, name, script):
        fields = {("from_user" if one == "from" and not script else one): inner for one, inner, _ in self.known.objects[kind]}
        shown = lambda one: camel(one) if script else one
        more = {shown(one) for one in (*OBJECT_GIVES["*"], *OBJECT_GIVES.get(kind, ()), *self.gives.get(kind, ()))}
        return name in fields or name in more, fields.get(name)

    def path(self, start, words, script):
        kind = PROOF_NAMES.get(start)
        for word in words:
            if kind not in self.known.objects:
                return None
            there, inner = self.has(kind, word, script)
            if not there:
                return f"{kind} has no {word}"
            kind = inner
        return None

    def words(self, call, taken, name):
        if any(one[0] == "*" and one != "*" for one in taken):
            return []
        return [f"{name} does not take {one.arg}" for one in call.keywords if one.arg and one.arg not in taken] + ([f"{name} takes less than {len(call.args)}"] if len(call.args) > len(taken) else [])

    def python_block(self, text):
        out, clients = [], {"app", "client"}
        tree = ast.parse(text)
        for one in ast.walk(tree):
            if isinstance(one, ast.Assign) and isinstance(one.value, ast.Call) and ast.unparse(one.value.func) == "Client":
                clients |= {ast.unparse(name) for name in one.targets}
        for one in ast.walk(tree):
            if isinstance(one, ast.ImportFrom) and one.module == "telegram_userbot_api":
                out += [f"{name.name} is not in the package" for name in one.names if name.name not in self.exported[0]]
            if isinstance(one, ast.Attribute):
                words = ast.unparse(one).split(".")
                if not all(word.isidentifier() for word in words):
                    continue
                if words[0] in clients and words[1] not in self.python:
                    out.append(f"a client has no {words[1]}")
                if words[0] == "filters" and words[1] not in self.filters[0]:
                    out.append(f"there is no filter {words[1]}")
                out.append(self.path(words[0], words[1:], False))
            if isinstance(one, ast.Call):
                name = ast.unparse(one.func)
                words = name.split(".")
                if name == "Client":
                    out += self.words(one, self.options[0], name)
                elif len(words) == 2 and words[0] in clients and words[1] in self.python:
                    out += self.words(one, self.python[words[1]], name)
                elif len(words) == 2 and words[1] in self.gives.get(PROOF_NAMES.get(words[0]), {}):
                    out += self.words(one, self.gives[PROOF_NAMES[words[0]]][words[1]], name)
        return out

    def script_block(self, text):
        bare = STRING.sub('""', text)
        out = [f"{name} is not in the package" for names in re.findall(r'import \{([^}]+)\} from "telegram-userbot-api"', text) for name in re.findall(r"\w+", names) if name not in self.exported[1]]
        clients = {"app", "client", *re.findall(r"(\w+) = new Client\(", bare)}
        out += [f"a client has no {name}" for name in re.findall(rf"(?<![\w.])(?:{'|'.join(clients)})\.(\w+)", bare) if name not in self.script]
        out += [f"there is no filter {name}" for name in re.findall(r"(?<![\w.])filters\.(\w+)", bare) if name not in self.filters[1]]
        out += [f"Client does not take {name}" for inside in re.findall(r"new Client\([^{)]*\{([^}]*)\}", re.sub(r"(?<=: )\{[^{}]*\}", '""', bare)) for name in re.findall(r"(\w+):", inside) if name not in self.options[1]]
        return out + [self.path(start, re.findall(r"\w+", rest), True) for start, rest in re.findall(r"(?<![\w.])(\w+)((?:\??\.\w+)+)", bare)]

    def problems(self, guides):
        out = []
        for one in guides:
            for kind, text in BLOCK.findall(one.text):
                if any(word in text for word in OTHER_PACKAGES):
                    continue
                try:
                    found = self.python_block(text) if kind == "python" else self.script_block(text)
                except SyntaxError as problem:
                    found = [f"line {problem.lineno} of an example cannot be read"]
                out += [f"{one.file}: {line}" for line in found if line]
        return out
