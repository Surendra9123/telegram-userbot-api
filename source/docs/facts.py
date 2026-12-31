# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import ast, json, os, re, sys
from collections import namedtuple

from constants import PACKAGES, SERVER_KINDS, SERVER_NEEDED

sys.path.insert(0, PACKAGES)
import build
from values import Values

Method = namedtuple("Method", "name about mark careful notes own line group params gives")
Param = namedtuple("Param", "name kind needed about origin")
Entry = namedtuple("Entry", "name about mark careful notes own line")
Group = namedtuple("Group", "key title about entries")


def text_of(name):
    with open(os.path.join(PACKAGES, name), encoding="utf-8") as file:
        return file.read()


def entries(name):
    groups, last = [], None
    for number, line in enumerate(text_of(name).splitlines(), 1):
        head = re.fullmatch(r"\[(\w+)(?: (.+))?\]", line)
        found = re.match(r"(\w+)(!?)(?: \((\w+)\))?: (.+)", line)
        if head:
            groups.append(Group(head[1], head[2] or "", [], []))
        elif line.startswith("  ! "):
            last.notes.append(line[4:])
        elif line.startswith("  "):
            word, about = line.strip().split(": ", 1)
            last.own[word] = about
        elif found:
            last = Entry(found[1], found[4], found[3], bool(found[2]), [], {}, number)
            groups[-1].entries.append(last)
        elif line:
            groups[-1].about.append(line)
    return [Group(key, title, " ".join(about), all) for key, title, about, all in groups]


def samples():
    parts = re.split(r"^\[(\w+)\]\n", text_of("samples.txt"), flags=re.M)
    read = lambda text: {name: json.loads(value) for name, value in (line.split(": ", 1) for line in text.strip().splitlines())}
    return {name: read(text) for name, text in zip(parts[1::2], parts[2::2])}


def origins():
    text = text_of("methods.txt")
    groups = {name: words.split() for name, words in re.findall(r"^(\w+): (.+)$", text.split("[groups]\n")[1].split("\n\n")[0], re.M)}
    out = {}
    for line in text.split("[methods]\n")[1].split("\n\n")[0].splitlines():
        words = line.split(" > ")[0].split()
        out[words[0]] = {param: word[1:] for word in words if word[0] == "*" for param in groups[word[1:]]}
    return out


class Facts:
    def __init__(self):
        self.version = build.version()
        self.kinds, self.objects, methods, self.shortcuts, self.updates = build.read()
        self.kinds.update(SERVER_KINDS)
        self.type_pages = build.pages()
        self.types = {one["name"]: (one, page) for page in self.type_pages for one in page["types"]}
        *groups, params = entries("words.txt")
        self.meanings = {one.name: one.about for one in params.entries}
        given = samples()
        self.usual, self.special, self.scenes = given["parameters"], given["methods"], given["events"]
        self.samples = Values(self.objects, given["fields"], given["shown"], given["inner"])
        self.server = build.server()
        come_from = origins()
        self.groups, self.methods = [], {}
        for group in groups:
            self.groups.append((group, [one.name for one in group.entries]))
            for one in group.entries:
                needed, loose, others, gives = methods.get(one.name) or (SERVER_NEEDED.get(one.name, []), [], [word for word in one.own if word not in SERVER_NEEDED.get(one.name, [])], self.server.get(one.name))
                kept = [*needed, *loose, *others]
                params = [Param(word, self.kinds.get(word), word in needed, one.own.get(word) or self.meanings.get(word), come_from.get(one.name, {}).get(word, "")) for word in kept]
                self.methods[one.name] = Method(*one, group.key, params, gives)
        self.wanted = {*methods, *self.server}
        self.uploading = {name for name, method in methods.items() if build.uploads(self.kinds, name, method)}
        self.options, self.functions, self.filters, kinds = entries("client.txt")
        self.events = kinds.entries
        self.events_about = kinds.about
        self.bound = {}
        for owner, given, method, fixed in self.shortcuts:
            self.bound.setdefault(method, []).append((owner, given, fixed))
        self.low = {name.lower(): name for name in self.methods}

    def example(self, name):
        method = self.methods[name]
        needed = {one.name: self.usual[one.name] for one in method.params if one.needed and one.name in self.usual}
        return {**needed, **self.special.get(name, {})}

    def needed(self, name):
        return [one.name for one in self.methods[name].params if one.needed]

    def field(self, kind, path):
        for word in path.split("."):
            if word == "full_name" and kind in ("Chat", "User"):
                return "str"
            kind = next((inner for field, inner, _ in self.objects.get(kind, []) if field == word), None)
        return kind

    def problems(self):
        out = [f"packages/words.txt: {name} is missing" for name in sorted(self.wanted - {*self.methods})]
        out += [f"packages/words.txt: {name} is no method" for name in self.methods if name not in self.wanted]
        for name, method in self.methods.items():
            known = {one.name for one in method.params}
            out += [f"packages/words.txt: {name} has no words about {one.name}" for one in method.params if not one.about]
            out += [f"packages/words.txt: {name} does not take {word}" for word in method.own if word not in known]
            out += [f"packages/samples.txt: {name} does not take {word}" for word in self.special.get(name, {}) if word not in known]
            out += [f"packages/samples.txt: {name} needs a value for {one.name}" for one in method.params if one.needed and one.name not in self.example(name)]
        used = {one.name for method in self.methods.values() for one in method.params}
        out += [f"packages/samples.txt: {name} is no method" for name in self.special if name not in self.methods]
        out += [f"packages/words.txt: no method takes {word}" for word in self.meanings if word not in used and word != "replied_by"]
        given = {one.name for one in self.events}
        out += [f"packages/client.txt: the update {name} is missing" for name in self.updates if name not in given]
        out += [f"packages/samples.txt: the update {name} has no example" for name in given - {*self.scenes, "gift_craft_failed"}]
        out += [f"packages/samples.txt: {name} has no field {path}" for name, scene in self.scenes.items() for path in scene["show"] if not self.field(self.updates.get(name, ("", ""))[1], path)]
        out += self.samples.problems()
        for place, text in self.sentences():
            if not re.search(r"[.!?:]\)?$", text):
                out.append(f"{place}: no full stop after \"{text[-40:]}\"")
        return out

    def sentences(self):
        for name, method in self.methods.items():
            yield f"packages/words.txt, {name}", method.about
            yield from ((f"packages/words.txt, {name}", text) for text in (*method.notes, *method.own.values()))
        yield from ((f"packages/words.txt, {name}", text) for name, text in self.meanings.items())
        for group in (self.options, self.functions, self.filters):
            yield from ((f"packages/client.txt, {one.name}", one.about) for one in group.entries)
        yield from ((f"packages/client.txt, {one.name}", text) for one in self.events for text in (one.about, *one.notes))


def python_functions(name, owner=None):
    tree = ast.parse(text_of(f"python/telegram_userbot_api/{name}"))
    body = next(one.body for one in tree.body if isinstance(one, ast.ClassDef) and one.name == owner) if owner else tree.body
    return {one.name: one for one in body if isinstance(one, (ast.FunctionDef, ast.AsyncFunctionDef))}


def python_params(function):
    given = function.args
    plain = [one for one in given.args if one.arg != "self"]
    usual = [None] * (len(plain) - len(given.defaults)) + given.defaults
    out = [(one.arg, short_hint(one.annotation), value and ast.unparse(value).replace("'", '"')) for one, value in zip(plain, usual)]
    if given.vararg:
        out.append(("*" + given.vararg.arg, short_hint(given.vararg.annotation), None))
    elif given.kwonlyargs:
        out.append(("*", "", None))
    out += [(one.arg, short_hint(one.annotation), value and ast.unparse(value).replace("'", '"')) for one, value in zip(given.kwonlyargs, given.kw_defaults)]
    return out + ([("**" + given.kwarg.arg, "", None)] if given.kwarg else [])


def short_hint(node):
    text = ast.unparse(node).replace("'", "").replace('"', "") if node else ""
    for word, short in (("os.PathLike[str]", "Path"), ("re.Pattern[str]", "Pattern"), ("Dict[str, Any]", "dict"), ("Sequence[Any]", "list"), ("Iterable[Who]", "list"), ("Iterable[str]", "list"), ("Who", "int | str")):
        text = text.replace(word, short)
    text = re.sub(r"Callable\[\.\.\., [\w\[\], ]+?\]", "function", text)
    while re.search(r"(Union|Optional)\[[^\[\]]*\]", text):
        text = re.sub(r"(Union|Optional)\[([^\[\]]*)\]", lambda m: " | ".join(dict.fromkeys(part for part in m[2].split(", ") if part != "None")), text)
    return " | ".join(dict.fromkeys(text.split(" | "))).replace("Any", "any")


def script_text():
    return text_of("javascript/own.d.ts")


def script_options():
    body = re.search(r"interface Options \{\n(.*?)\n\}", script_text(), re.S)[1]
    return dict(re.findall(r"^  (\w+)\?: (.+);$", body, re.M))


def script_functions():
    body = re.search(r"export class Client \{\n(.*?)\n\}", script_text(), re.S)[1]
    out = {}
    for name, rest in re.findall(r"^  (?:readonly )?(\w+)(.+);$", body, re.M):
        out.setdefault(name, []).append(name + rest)
    return out


def script_filters():
    body = re.search(r"namespace filters \{\n(.*?)\n\}", script_text(), re.S)[1]
    out = {name: f"{name}({given})" for name, given in re.findall(r"function (\w+)(?:<[^>]*>)?\((.*)\)", body)}
    return out | {name: name for name in re.findall(r"(\w+): Filter\b(?!\))", "\n".join(line for line in body.splitlines() if "const" in line))}


def python_filters():
    tree = ast.parse(text_of("python/telegram_userbot_api/filters.py"))
    out = {}
    for one in tree.body:
        if isinstance(one, ast.FunctionDef) and ast.unparse(one.returns or ast.Constant(0)) in ("Filter", "People"):
            words = ", ".join(name if value is None else f"{name}={value}" for name, _, value in python_params(one))
            out[one.name] = f"{one.name}({words})"
        elif isinstance(one, ast.Assign):
            for target in one.targets:
                for name in target.elts if isinstance(target, ast.Tuple) else [target]:
                    if isinstance(name, ast.Name) and name.id.islower() and name.id != "one":
                        out[name.id] = name.id
    out.pop("made", None)
    return out


def rust_rows():
    code, out = "", {}
    for place, _, names in os.walk(os.path.join(PACKAGES, "..", "source", "src", "methods")):
        for name in sorted(names):
            with open(os.path.join(place, name), encoding="utf-8") as file:
                code += file.read()
    for name, raw in re.findall(r'Row\("(\w+)", "([\w.]+)"', code):
        out.setdefault(name, []).append(raw)
    return {name: raw[0] for name, raw in out.items() if len(set(raw)) == 1 and "." in raw[0]}
