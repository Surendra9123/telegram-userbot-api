# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import base64, gzip, hashlib, io, json, os, re, sys, tarfile, zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SITE = "https://github.com/Surendra9123/telegram-userbot-api"
DOCS = "https://surendra9123.github.io/telegram-userbot-api"
ABOUT = "Telegram user accounts in Python and JavaScript, simple and fast, with a ready program inside"
WORDS = ["telegram", "userbot", "mtproto", "telegram-api", "telegram-client", "bot"]
PYTHON, SCRIPT = os.path.join(HERE, "python"), os.path.join(HERE, "javascript")
PLACES = {
    "linux-x64": "manylinux_2_28_x86_64",
    "linux-arm64": "manylinux_2_28_aarch64",
    "darwin-arm64": "macosx_11_0_arm64",
    "darwin-x64": "macosx_10_12_x86_64",
    "win32-x64": "win_amd64",
}
IN_PYTHON = {"chat": "Who", "chats": "Union[Who, Sequence[Who]]", "file": "InputFile", "str": "str", "int": "int", "float": "float", "bool": "bool", "ints": "Union[int, Sequence[int]]", "list": "Sequence[Any]", "any": "Any", "object": "Dict[str, Any]"}
IN_SCRIPT = {"chat": "Who", "chats": "Who | Who[]", "file": "InputFile", "str": "string", "int": "number", "float": "number", "bool": "boolean", "ints": "number | number[]", "list": "any[]", "any": "any", "object": "Record<string, any>"}
ANSWER_ONLY = ("get", "translate")
WITH_FILES = ("media", "rich_message", "content", "stickers")
UPLOADING = r"(send|edit|upload|create|post|add|replace)[A-Z]|set(Chat|MyProfile|BusinessAccountProfile)Photo|setStickerSetThumbnail"
OWN_FIELDS = ("fullName", "command", "matches", "stopPropagation", "continuePropagation")
SIMPLE = {"str": "string", "int": "number", "float": "number", "bool": "boolean", "Any": "any", "Object": "TelegramObject"}


def version():
    with open(os.path.join(ROOT, "source", "Cargo.toml")) as file:
        return re.search(r'^version = "(.+)"', file.read(), re.M)[1]


def server():
    with open(os.path.join(HERE, "methods.txt"), encoding="utf-8") as file:
        return dict(re.findall(r"^(\w+) > (\S+)$", file.read().split("\n[server]\n")[1].split("\n\n")[0], re.M))


def pages():
    with open(os.path.join(HERE, "types.txt"), encoding="utf-8") as file:
        text = file.read()
    out = []
    for start, body in re.findall(r"^\[(\w+ [^\]\n]+)\]\n(.*?)(?=^\[\w+ [^\]\n]+\]\n|\Z)", text, re.S | re.M):
        about, *blocks = body.strip().split("\n\n")
        page = {"file": start.split()[0], "title": start.split(" ", 1)[1], "about": about, "types": []}
        for block in blocks:
            first, *lines = block.split("\n")
            name, meaning = first.split(": ", 1)
            parts = [["", []]]
            for line in lines:
                if line.startswith("-- "):
                    parts.append([line[3:], []])
                    continue
                field, _, words = line.partition(" ")
                field, kind = field.split(":")
                parts[-1][1].append((field, kind.rstrip("?"), kind.endswith("?"), words))
            page["types"].append({"name": name, "about": meaning, "parts": parts})
        out.append(page)
    return out


def read():
    with open(os.path.join(HERE, "methods.txt"), encoding="utf-8") as file:
        text = file.read()
    parts = {name: body.strip().split("\n") for name, body in re.findall(r"\[(\w+)\]\n(.*?)(?=\n\[\w+\]\n|\Z)", text, re.S)}
    pairs = lambda name: [line.split(": ", 1) for line in parts[name]]
    kinds = {name: kind for kind, names in pairs("parameters") for name in names.split()}
    groups = {name: words.split() for name, words in pairs("groups")}
    objects = {one["name"]: [field[:3] for _, fields in one["parts"] for field in fields] for page in pages() for one in page["types"]}
    methods = {}
    for line in parts["methods"]:
        left, gives = line.split(" > ")
        needed, _, others = left.partition(" | ") if " | " in left else (left, "", "")
        name, *needed = needed.split()
        others = [p for word in others.split() for p in (groups[word[1:]] if word[0] == "*" else [word])]
        if needed[:1] == ["|"]:
            needed, others = [], needed[1:] + others
        loose = [p[:-1] for p in needed if p.endswith("?")]
        methods[name] = (needed[:len(needed) - len(loose)], loose, others, gives)
    shortcuts = [(*line.split()[0].split("."), line.split()[1], dict(pair.split("=") for pair in line.split()[2:])) for line in parts["shortcuts"]]
    updates = {name: (*about.split(" > "),) for name, about in pairs("updates")}
    return kinds, objects, methods, shortcuts, {name: (names.split(), shape) for name, (names, shape) in updates.items()}


def write_raw():
    spaces, rows, kind = {"t": {}, "f": {}}, [], "t"
    with open(os.path.join(ROOT, "source", "schema", "api.tl"), encoding="utf-8") as file:
        layer, *lines = file.read().splitlines()
    for line in lines:
        kind = "f" if line.startswith("---functions") else "t" if line.startswith("---types") else kind
        found = re.fullmatch(r"([\w.]+)#\w+ (.*?)= ?[^=]*;", line.strip())
        if not found:
            continue
        name, fields = found.groups()
        if "." in name:
            spaces[kind][name.split(".")[0]] = True
        marks = [(field, "?" if shape.endswith("?true") else "!" if re.search(r"\bbytes>?$", shape) else "") for field, shape in (word.split(":") for word in fields.split() if ":" in word and word[0] != "{") if shape != "#"]
        rows.append(f"{kind} {name} {' '.join(field + mark for field, mark in marks)}".rstrip() + " ")
    head = [layer.split()[-1], *(f"{kind}: {' '.join(sorted(names))}" for kind, names in spaces.items())]
    with open(os.path.join(PYTHON, "telegram_userbot_api", "compat", "tables", "raw.txt"), "w", encoding="utf-8") as file:
        file.write("\n".join(head + rows) + "\n")


def snake(name):
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def camel(name):
    return re.sub(r"_(\w)", lambda m: m[1].upper(), name)


def big(name):
    return camel("_" + name)


def actions_of(shortcuts, shape):
    return [(given, method, bound) for owner, given, method, bound in shortcuts if owner == shape and not method.startswith(ANSWER_ONLY)]


def license_lines(sign):
    with open(os.path.abspath(__file__)) as file:
        return "".join(sign + file.readline()[1:] for _ in range(4)) + "\n"


def wrapped(start, words, end):
    whole = start + ", ".join(words) + end
    if len(whole) <= 160:
        return whole
    space = " " * (len(start) - len(start.lstrip()) + 4)
    lines = [space]
    for word in words:
        if len(lines[-1]) + len(word) > 148:
            lines.append(space)
        lines[-1] += word + ", "
    return "\n".join([start, *(line.rstrip() for line in lines), space[4:] + end])


def uploads(kinds, name, method):
    return bool(re.match(UPLOADING, name)) and any(kinds[p] == "file" or p in WITH_FILES for names in method[:3] for p in names)


def python_type(kind):
    if kind.endswith("[]"):
        return f"Many[{python_type(kind[:-2])}]"
    return kind if kind in ("str", "int", "float", "bool", "Any", "Object") else f'"{kind}"'


def python_result(kind):
    return "Any" if kind in ("str", "int", "float", "bool") else python_type(kind)


def python_heads(method, bound, kind, watched=False):
    free, loose, more = ([p for p in names if p not in bound] for names in method[:3])
    maybe = lambda names: [f"{p}: Optional[{kind(p)}] = None" for p in names]
    return ["self", *[f"{p}: {kind(p)}" for p in free], *maybe(loose), *(["*"] if more or watched else []), *maybe(more), *(["progress: Optional[Progress] = None"] if watched else []), "**more: Any"]


def python_call(kinds, name, method, given, bound):
    needed, loose, others, gives = method
    watched = uploads(kinds, name, method)
    heads = python_heads(method, bound, lambda p: IN_PYTHON[kinds[p]], watched)
    where = {p: ("self.message and " if path.startswith("message.") else "") + "self." + re.sub(r"^from\b", "from_user", path) for p, path in bound.items()}
    values = [f"{p}={where.get(p, p)}" for p in needed + loose + others] + ["progress=progress"] * watched
    client = "self._client" if bound else "self"
    return "\n".join([wrapped(f"    def {given}(", heads, f") -> {python_result(gives)}:"), wrapped(f"        return {client}._run(", [f'"{name}"', f'"{gives}"', "more", *values], ")")]) + "\n"


def python_action(kinds, shape, given, method, about, bound):
    needed, loose, others, _ = about
    heads = python_heads(about, bound, lambda p: IN_PYTHON["chats" if p == "chat_id" else kinds[p]])
    values = [f'{p}="{{{bound[p]}}}"' if p in bound else f"{p}={p}" for p in needed + loose + others]
    return "\n".join([wrapped(f"    def {given}(", heads, f') -> "{shape}Actions":'), wrapped("        return self._act(", [f'"{method}"', "more", *values], ")")]) + "\n"


def write_python_handlers(kinds, methods, shortcuts, updates, head):
    out = [head + "from __future__ import annotations\n\nfrom typing import Any, Dict, Optional, Sequence, Union\n\nfrom .events import Actions, Event, Handler\nfrom .objects import InputFile, Who\n"]
    acting = [shape for shape in dict.fromkeys(shape for _, shape in updates.values()) if actions_of(shortcuts, shape)]
    for shape in acting:
        out.append(f"\n\nclass {shape}Actions(Actions):\n" + "\n".join(python_action(kinds, shape, given, method, methods[method], bound) for given, method, bound in actions_of(shortcuts, shape)))
    for name, (names, shape) in updates.items():
        out.append(f"\n\nclass {big(name)}Handler(Handler):\n    kinds = ({', '.join(json.dumps(n) for n in names)},)\n    shape = \"{shape}\"\n")
    out.append("\n\nclass Handlers:\n" + "".join(f"    on_{name} = Event({big(name)}Handler, {shape + 'Actions' if shape in acting else 'Actions'})\n" for name, (_, shape) in updates.items()))
    with open(os.path.join(PYTHON, "telegram_userbot_api", "handlers.py"), "w") as file:
        file.write("".join(out))


def write_python(kinds, objects, methods, shortcuts, updates):
    head = license_lines("#")
    out = [head + "from __future__ import annotations\n\nfrom typing import Any, Dict, Optional, Sequence, Union\n\nfrom .objects import Chats_, InputFile, Many, Message_, Object, Progress, User_, Who\n".replace("Chats_, ", "Chat_, ")]
    own = {"Message": "Message_", "Chat": "Chat_", "User": "User_"}
    for name, fields in objects.items():
        names = [(("from_user" if field == "from" else field), field, kind, free) for field, kind, free in fields]
        lines = [f"\n\nclass {name}({own.get(name, 'Object')}):"]
        lines += [f"    {shown}: {'Optional[' + python_type(kind) + ']' if free else python_type(kind)}" for shown, _, kind, free in names]
        lines += ["", "    _fields = {" + ", ".join(f'"{field}": "{kind}"' for _, field, kind, _ in names) + "}"]
        out.append("\n".join(lines) + "\n")
        out += ["\n" + python_call(kinds, method, methods[method], given, bound) for owner, given, method, bound in shortcuts if owner == name]
    with open(os.path.join(PYTHON, "telegram_userbot_api", "types.py"), "w") as file:
        file.write("".join(out))
    out = [head + "from __future__ import annotations\n\nfrom typing import Any, Dict, Optional, Sequence, Union\n\nfrom .objects import InputFile, Many, Object, Progress, Who\n"]
    names = lambda *wanted: "{" + ", ".join(f'"{p}"' for p, kind in kinds.items() if kind in wanted) + "}"
    out.append("from .types import " + ", ".join(sorted({about[3].rstrip("[]") for about in methods.values()} & set(objects))) + f"\n\nFILES = {names('file')}\nLISTS = {names('chats', 'ints')}\n\n\nclass Methods:\n")
    write_python_handlers(kinds, methods, shortcuts, updates, head)
    out.append("\n".join(python_call(kinds, name, method, snake(name), {}) for name, method in methods.items()))
    with open(os.path.join(PYTHON, "telegram_userbot_api", "methods.py"), "w") as file:
        file.write("".join(out))


def script_type(kind):
    return script_type(kind[:-2]) + "[]" if kind.endswith("[]") else SIMPLE.get(kind, kind)


def script_lines(given, method, bound, kind, gives, extra=""):
    free, loose, others = ([p for p in names if p not in bound] for names in method[:3])
    more = lambda names: "more?: { " + "".join(f"{p}?: {kind(p)}; " for p in names) + extra + "[name: string]: any }"
    first = [f"{p}: {kind(p)}" for p in free]
    ways = [[*first, *[f"{p}?: {kind(p)}" for p in loose], more(others)]] + ([[*first, more(loose + others)]] if loose else [])
    return "\n".join(f"  {given}({', '.join(heads)}): {gives};" for heads in ways)


def script_call(kinds, name, given, method, bound):
    extra = "progress?: Progress; signal?: AbortSignal; " if uploads(kinds, name, method) else ""
    return script_lines(given, method, bound, lambda p: IN_SCRIPT[kinds[p]], f"Promise<{script_type(method[3])}>", extra)


def script_action(kinds, shape, given, about, bound):
    return script_lines(given, about, bound, lambda p: IN_SCRIPT["chats" if p == "chat_id" else kinds[p]], f"{shape}Actions")


def script_handlers(kinds, methods, shortcuts, updates):
    out = []
    acting = [shape for shape in dict.fromkeys(shape for _, shape in updates.values()) if actions_of(shortcuts, shape)]
    for shape in acting:
        out.append(f"export interface {shape}Actions extends Actions {{\n" + "\n".join(script_action(kinds, shape, camel(given), methods[method], bound) for given, method, bound in actions_of(shortcuts, shape)) + "\n}\n\n")
    lines = []
    for name, (_, shape) in updates.items():
        kind = script_type(shape)
        lines += [f"  on{big(name)}(...filters: Filter<{kind}>[]): {shape + 'Actions' if shape in acting else 'Actions'};", f"  on{big(name)}(...filtersAndHandler: Handled<{kind}>): this;", f"  on{big(name)}(...filtersAndHandler: Placed<{kind}>): this;"]
    return "".join(out) + "export interface Handlers {\n" + "\n".join(lines) + "\n}\n\n"


def write_script(kinds, objects, methods, shortcuts, updates):
    head = license_lines("//")
    table = {name: [needed, gives, *([loose] if loose else [])] for name, (needed, loose, _, gives) in methods.items()}
    short = {}
    for owner, given, method, bound in shortcuts:
        short.setdefault(owner, {})[camel(given)] = [method, bound]
    fields = {name: {field: kind for field, kind, _ in rows if kind.rstrip("[]") in objects} for name, rows in objects.items()}
    styled = [name for name, (_, _, others, _) in methods.items() if "parse_mode" in others]
    show = lambda value: json.dumps(value, separators=(", ", ": "))
    rows = lambda name, all: f"export const {name} = {{\n" + "".join(f"  {key}: {show(value)},\n" for key, value in all.items()) + "};\n"
    with open(os.path.join(SCRIPT, "tables.js"), "w") as file:
        file.write(head + rows("methods", table) + "\n" + rows("fields", {k: v for k, v in fields.items() if v}) + "\n" + rows("shortcuts", short) + f"\nexport const files = {show([p for p, kind in kinds.items() if kind == 'file'])};\n\nexport const lists = new Set({show([p for p, kind in kinds.items() if kind in ('chats', 'ints')])});\n\nexport const styled = new Set({show(styled)});\n\n" + rows("updates", {f"on{big(name)}": about for name, about in updates.items()}))
    out = [head]
    with open(os.path.join(SCRIPT, "own.d.ts")) as file:
        own = file.read().split("\n\n", 1)[1]
    for name, rows in objects.items():
        clash = [field for field, _, _ in rows if field in OWN_FIELDS]
        extra = f" extends Omit<TelegramObject, {' | '.join(map(json.dumps, clash))}>" if clash else " extends TelegramObject, OwnMessage" if name == "Message" else " extends TelegramObject"
        lines = [f"export interface {name}{extra} {{", *[f"  {field}{'?' if free else ''}: {script_type(kind)};" for field, kind, free in rows]]
        lines += ["  ask(text: string, ...filtersAndMore: Asking): Promise<Message>;"] if name in ("Chat", "User") else []
        lines += [script_call(kinds, method, camel(given), methods[method], bound) for owner, given, method, bound in shortcuts if owner == name]
        out.append("\n".join(lines) + "\n}\n\n")
    out.append(script_handlers(kinds, methods, shortcuts, updates))
    out.append("export interface Methods {\n" + "\n".join(script_call(kinds, name, name, method, {}) for name, method in methods.items()) + "\n}\n\n")
    with open(os.path.join(SCRIPT, "index.d.ts"), "w") as file:
        file.write("".join(out) + own)


def generate():
    about = read()
    write_python(*about)
    write_script(*about)
    write_raw()


def check_installs():
    number, wrong = version(), []
    for name in ("README.md", "packages/python/README.md", "packages/javascript/README.md"):
        lines = re.findall(r"(?:pip|npm) install [^`\n]*", text_of(os.path.join(ROOT, name)).decode())
        wrong += [f"{name}: {line}" for line in lines if not re.search(rf"--force-reinstall .*--find-links \S+/expanded_assets/v{re.escape(number)}$|/download/v{re.escape(number)}/telegram-userbot-api-{re.escape(number)}\.tgz$", line)] or ([] if lines else [f"{name}: no install command"])
    if wrong:
        sys.exit(f"these install commands do not lead to version {number}:\n" + "\n".join(wrong))


def check():
    check_installs()
    folder, code = os.path.join(ROOT, "source", "src"), ""
    for place, _, names in os.walk(folder):
        for name in names:
            with open(os.path.join(place, name)) as file:
                code += file.read()
    kinds, objects, methods, _, updates = read()
    known = lambda name: re.search(rf'"(?:[^"\n]* )?\??{name}(?:"|[>:=][^"\n]*(?:"|\\\\))', code)
    twice = [f"{name}.{field}" for name, fields in objects.items() for field in {one[0] for one in fields} if sum(one[0] == field for one in fields) > 1]
    if twice:
        sys.exit(f"packages/types.txt: {', '.join(twice)} is there twice")
    unknown = [kind for names, _ in updates.values() for kind in names if f'"{kind}"' not in code]
    unknown += [name for name in methods if not any(f'"{one}"' in code for one in (name.lower(), snake(name).removeprefix("send_")))] + [name for name in kinds if not known(name)]
    if unknown:
        sys.exit(f"packages/methods.txt: the program does not know {', '.join(unknown)}")
    rows = {name: re.findall(r"(?:^| )(\??)(\w+)(?=[>:])", words) for name, words in re.findall(r'Row\("(\w+)", "[^"]+", "((?:[^"\\]|\\.)*)"', code)}
    wrong = []
    for name, (needed, loose, others, _) in methods.items():
        if name.lower() in rows:
            row = rows[name.lower()]
            given, there = {*needed, *loose, *others}, {word for _, word in row}
            wrong += [f"{name}: {word} is missing" for word in sorted(there - given)] + [f"{name}: {word} must be there" for mark, word in row if not mark and word in others]
    if wrong:
        sys.exit("packages/methods.txt: " + "\n".join(wrong))
    print(f"packages: {len(methods)} methods fit the program")


def files_of(folder, endings):
    return sorted(name for name in os.listdir(folder) if name.endswith(endings))


def text_of(path):
    with open(path, "rb") as file:
        return file.read()


def wheel(program, place, out):
    name = f"telegram_userbot_api-{version()}"
    info = f"{name}.dist-info"
    inside = os.path.join(PYTHON, "telegram_userbot_api")
    exe = "userbot_api.exe" if place.startswith("win32") else "userbot_api"
    files = [(f"telegram_userbot_api/{n}", text_of(os.path.join(inside, n)), 0o644) for n in files_of(inside, (".py", ".typed"))]
    for part, endings in (("compat", ".py"), ("compat/tables", ".txt")):
        files += [(f"telegram_userbot_api/{part}/{n}", text_of(os.path.join(inside, part, n)), 0o644) for n in files_of(os.path.join(inside, part), endings)]
    files.append((f"telegram_userbot_api/bin/{exe}", text_of(program), 0o755))
    meta = [
        "Metadata-Version: 2.4", "Name: telegram-userbot-api", f"Version: {version()}", f"Summary: {ABOUT}", f"Keywords: {','.join(WORDS)}", "License-Expression: MIT",
        "License-File: LICENSE", "Requires-Python: >=3.9", f"Project-URL: Documentation, {DOCS}", f"Project-URL: Source, {SITE}", "Classifier: Programming Language :: Python :: 3",
        "Classifier: Topic :: Communications :: Chat", "Classifier: Typing :: Typed", "Description-Content-Type: text/markdown", "",
    ]
    files.append((f"{info}/METADATA", "\n".join(meta).encode() + b"\n" + text_of(os.path.join(PYTHON, "README.md")), 0o644))
    files.append((f"{info}/WHEEL", f"Wheel-Version: 1.0\nGenerator: telegram-userbot-api\nRoot-Is-Purelib: false\nTag: py3-none-{PLACES[place]}\n".encode(), 0o644))
    files.append((f"{info}/entry_points.txt", b"[console_scripts]\ntelegram-userbot-api = telegram_userbot_api.__main__:main\n", 0o644))
    files.append((f"{info}/licenses/LICENSE", text_of(os.path.join(ROOT, "LICENSE")), 0o644))
    digest = lambda data: base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode()
    record = "".join(f"{path},sha256={digest(data)},{len(data)}\n" for path, data, _ in files) + f"{info}/RECORD,,\n"
    path = os.path.join(out, f"{name}-py3-none-{PLACES[place]}.whl")
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as whole:
        for name, data, mode in [*files, (f"{info}/RECORD", record.encode(), 0o644)]:
            entry = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            entry.compress_type, entry.external_attr = zipfile.ZIP_DEFLATED, (0o100000 | mode) << 16
            whole.writestr(entry, data)
    return path


def tarball(name, files, out):
    return packed(os.path.join(out, f"{name}-{version()}.tgz"), "package/", files)


def packed(path, folder, files):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w", format=tarfile.USTAR_FORMAT) as whole:
        for inside, content, mode in files:
            entry = tarfile.TarInfo(folder + inside)
            entry.size, entry.mode, entry.mtime = len(content), mode, 1767225600
            whole.addfile(entry, io.BytesIO(content))
    with open(path, "wb") as file, gzip.GzipFile("", "wb", 9, file, 1767225600) as small:
        small.write(data.getvalue())
    return path


def archive(program, place, out):
    windows = place.startswith("win32")
    files = [("userbot_api.exe" if windows else "userbot_api", text_of(program), 0o755), (".env.example", text_of(os.path.join(ROOT, ".env.example")), 0o644), ("LICENSE", text_of(os.path.join(ROOT, "LICENSE")), 0o644)]
    path = os.path.join(out, f"userbot_api-{place}")
    if not windows:
        return packed(f"{path}.tar.gz", "userbot_api/", files)
    with zipfile.ZipFile(f"{path}.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as whole:
        for name, data, _ in files:
            whole.writestr(zipfile.ZipInfo(f"userbot_api/{name}", (2026, 1, 1, 0, 0, 0)), data, zipfile.ZIP_DEFLATED)
    return f"{path}.zip"


def npm_about(name, text, **more):
    about = {"name": name, "version": version(), "description": text, "license": "MIT", "homepage": DOCS, "repository": {"type": "git", "url": f"git+{SITE}.git"}, **more}
    return ("package.json", json.dumps(about, indent=2).encode() + b"\n", 0o644)


def npm_program(program, place, out):
    system, processor = place.split("-")
    exe = "userbot_api.exe" if system == "win32" else "userbot_api"
    name = f"telegram-userbot-api-{place}"
    about = npm_about(name, f"The program inside telegram-userbot-api for {place}", os=[system], cpu=[processor], **({"libc": ["glibc"]} if system == "linux" else {}))
    readme = f"# {name}\n\nThe program inside [telegram-userbot-api]({SITE}) for {place}. Install `telegram-userbot-api`, it brings this package along.\n"
    return tarball(name, [about, (f"bin/{exe}", text_of(program), 0o755), ("README.md", readme.encode(), 0o644), ("LICENSE", text_of(os.path.join(ROOT, "LICENSE")), 0o644)], out)


def npm(out, address=None):
    programs = {f"telegram-userbot-api-{place}": f"{address}/telegram-userbot-api-{place}-{version()}.tgz" if address else version() for place in PLACES}
    about = npm_about("telegram-userbot-api", ABOUT, keywords=WORDS, type="module", main="./index.js", types="./index.d.ts", bin={"telegram-userbot-api": "cli.js"}, engines={"node": ">=20.19"}, optionalDependencies=programs)
    files = [(n, text_of(os.path.join(SCRIPT, n)), 0o755 if n == "cli.js" else 0o644) for n in files_of(SCRIPT, (".js", ".md")) + ["index.d.ts"]]
    return tarball("telegram-userbot-api", [about, *files, ("LICENSE", text_of(os.path.join(ROOT, "LICENSE")), 0o644)], out)


if __name__ == "__main__":
    what, *given = sys.argv[1:] or ["generate"]
    if what == "version":
        print(version())
    elif what == "check":
        check()
    else:
        generate()
    if what == "program":
        os.makedirs(given[2], exist_ok=True)
        print(wheel(*given))
        print(npm_program(*given))
        print(archive(*given))
    elif what == "npm":
        os.makedirs(given[0], exist_ok=True)
        print(npm(*given))
