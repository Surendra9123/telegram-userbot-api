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
IN_PYTHON = {"chat": "Who", "chats": "Union[Who, Sequence[Who]]", "file": "File", "str": "str", "int": "int", "float": "float", "bool": "bool", "ints": "Union[int, Sequence[int]]", "list": "Sequence[Any]", "any": "Any", "object": "Dict[str, Any]"}
IN_SCRIPT = {"chat": "Who", "chats": "Who | Who[]", "file": "File", "str": "string", "int": "number", "float": "number", "bool": "boolean", "ints": "number | number[]", "list": "any[]", "any": "any", "object": "Record<string, any>"}
SIMPLE = {"str": "string", "int": "number", "float": "number", "bool": "boolean", "Object": "TelegramObject"}


def version():
    with open(os.path.join(ROOT, "source", "Cargo.toml")) as file:
        return re.search(r'^version = "(.+)"', file.read(), re.M)[1]


def read():
    with open(os.path.join(HERE, "methods.txt")) as file:
        text = file.read()
    parts = {name: body.strip().split("\n") for name, body in re.findall(r"\[(\w+)\]\n(.*?)(?=\n\[\w+\]\n|\Z)", text, re.S)}
    pairs = lambda name: [line.split(": ", 1) for line in parts[name]]
    kinds = {name: kind for kind, names in pairs("parameters") for name in names.split()}
    groups = {name: words.split() for name, words in pairs("groups")}
    objects = {name: [(field.split(":")[0], field.split(":")[1].rstrip("?"), field.endswith("?")) for field in fields.split()] for name, fields in pairs("objects")}
    methods = {}
    for line in parts["methods"]:
        left, gives = line.split(" > ")
        needed, _, others = left.partition(" | ") if " | " in left else (left, "", "")
        name, *needed = needed.split()
        others = [p for word in others.split() for p in (groups[word[1:]] if word[0] == "*" else [word])]
        methods[name] = (needed, others, gives)
    for name, about in methods.items():
        if about[0][:1] == ["|"]:
            methods[name] = ([], about[0][1:] + about[1], about[2])
    shortcuts = [(*line.split()[0].split("."), line.split()[1], dict(pair.split("=") for pair in line.split()[2:])) for line in parts["shortcuts"]]
    return kinds, objects, methods, shortcuts


def snake(name):
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def camel(name):
    return re.sub(r"_(\w)", lambda m: m[1].upper(), name)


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


def python_type(kind):
    if kind.endswith("[]"):
        return f"Many[{python_type(kind[:-2])}]"
    return kind if kind in ("str", "int", "float", "bool") else f'"{kind}"' if kind != "Object" else "Object"


def python_result(kind):
    return "Any" if kind in ("str", "int", "float", "bool") else python_type(kind)


def python_call(kinds, name, method, given, bound):
    needed, others, gives = method
    free, more = [p for p in needed if p not in bound], [p for p in others if p not in bound]
    heads = ["self", *[f"{p}: {IN_PYTHON[kinds[p]]}" for p in free], *(["*"] if more else []), *[f"{p}: Optional[{IN_PYTHON[kinds[p]]}] = None" for p in more], "**more: Any"]
    where = {p: f"self.{path}" for p, path in bound.items()}
    values = [f"{p}={where.get(p, p)}" for p in needed + others]
    client = "self._client" if bound else "self"
    return "\n".join([wrapped(f"    def {given}(", heads, f") -> {python_result(gives)}:"), wrapped(f"        return {client}._run(", [f'"{name}"', f'"{gives}"', "more", *values], ")")]) + "\n"


def write_python(kinds, objects, methods, shortcuts):
    head = license_lines("#")
    out = [head + "from __future__ import annotations\n\nfrom typing import Any, Dict, Optional, Sequence, Union\n\nfrom .objects import Chats_, File, Many, Message_, Object, User_, Who\n".replace("Chats_, ", "Chat_, ")]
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
    out = [head + "from __future__ import annotations\n\nfrom typing import Any, Dict, Optional, Sequence, Union\n\nfrom .objects import File, Many, Object, Who\n"]
    names = lambda *wanted: "{" + ", ".join(f'"{p}"' for p, kind in kinds.items() if kind in wanted) + "}"
    out.append("from .types import " + ", ".join(sorted({gives.rstrip("[]") for _, _, gives in methods.values()} & set(objects))) + f"\n\nFILES = {names('file')}\nLISTS = {names('chats', 'ints')}\n\n\nclass Methods:\n")
    out.append("\n".join(python_call(kinds, name, method, snake(name), {}) for name, method in methods.items()))
    with open(os.path.join(PYTHON, "telegram_userbot_api", "methods.py"), "w") as file:
        file.write("".join(out))


def script_type(kind):
    return script_type(kind[:-2]) + "[]" if kind.endswith("[]") else SIMPLE.get(kind, kind)


def script_call(kinds, given, method, bound):
    needed, others, gives = method
    free, more = [p for p in needed if p not in bound], [p for p in others if p not in bound]
    heads = [f"{p}: {IN_SCRIPT[kinds[p]]}" for p in free] + ["more?: { " + " ".join(f"{p}?: {IN_SCRIPT[kinds[p]]};" for p in more) + (" " if more else "") + "[name: string]: any }"]
    return f"  {given}({', '.join(heads)}): Promise<{script_type(gives)}>;"


def write_script(kinds, objects, methods, shortcuts):
    head = license_lines("//")
    table = {name: [needed, gives] for name, (needed, _, gives) in methods.items()}
    short = {}
    for owner, given, method, bound in shortcuts:
        short.setdefault(owner, {})[camel(given)] = [method, bound]
    fields = {name: {field: kind for field, kind, _ in rows if kind.rstrip("[]") in objects} for name, rows in objects.items()}
    styled = [name for name, (_, others, _) in methods.items() if "parse_mode" in others]
    show = lambda value: json.dumps(value, separators=(", ", ": "))
    rows = lambda name, all: f"export const {name} = {{\n" + "".join(f"  {key}: {show(value)},\n" for key, value in all.items()) + "};\n"
    with open(os.path.join(SCRIPT, "tables.js"), "w") as file:
        file.write(head + rows("methods", table) + "\n" + rows("fields", {k: v for k, v in fields.items() if v}) + "\n" + rows("shortcuts", short) + f"\nexport const files = {show([p for p, kind in kinds.items() if kind == 'file'])};\n\nexport const lists = new Set({show([p for p, kind in kinds.items() if kind in ('chats', 'ints')])});\n\nexport const styled = new Set({show(styled)});\n")
    out = [head]
    with open(os.path.join(SCRIPT, "own.d.ts")) as file:
        own = file.read().split("\n\n", 1)[1]
    for name, rows in objects.items():
        extra = {"Message": " extends TelegramObject, OwnMessage", "Chat": " extends TelegramObject", "User": " extends TelegramObject"}.get(name, " extends TelegramObject")
        lines = [f"export interface {name}{extra} {{", *[f"  {field}{'?' if free else ''}: {script_type(kind)};" for field, kind, free in rows]]
        lines += [script_call(kinds, camel(given), methods[method], bound) for owner, given, method, bound in shortcuts if owner == name]
        out.append("\n".join(lines) + "\n}\n\n")
    out.append("export interface Methods {\n" + "\n".join(script_call(kinds, name, method, {}) for name, method in methods.items()) + "\n}\n\n")
    with open(os.path.join(SCRIPT, "index.d.ts"), "w") as file:
        file.write("".join(out) + own)


def generate():
    about = read()
    write_python(*about)
    write_script(*about)


def check():
    folder, code = os.path.join(ROOT, "source", "src"), ""
    for place, _, names in os.walk(folder):
        for name in names:
            with open(os.path.join(place, name)) as file:
                code += file.read()
    kinds, _, methods, _ = read()
    unknown = [name for name in methods if not any(f'"{one}"' in code for one in (name.lower(), snake(name).removeprefix("send_")))] + [name for name in kinds if f'"{name}"' not in code]
    if unknown:
        sys.exit(f"packages/methods.txt: the program does not know {', '.join(unknown)}")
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
