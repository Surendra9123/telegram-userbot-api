# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, re, shlex

from constants import FILE_ENDINGS, FILE_PLACE, SOON_POSITIONAL, WIDTH


def snake(name):
    return re.sub(r"([A-Z])", lambda m: "_" + m[1].lower(), name)


def camel(name):
    return re.sub(r"_(\w)", lambda m: m[1].upper(), name)


def is_file(value):
    return isinstance(value, str) and re.fullmatch(rf"[\w-]+\.({'|'.join(FILE_ENDINGS)})", value) is not None


def with_files(value, place=FILE_PLACE):
    if isinstance(value, dict):
        return {key: with_files(one, place) for key, one in value.items()}
    if isinstance(value, list):
        return [with_files(one, place) for one in value]
    return place + value if is_file(value) else value


def quoted(value):
    return json.dumps(value, ensure_ascii=False)


def flat(params):
    return all(isinstance(value, (str, int, float, bool)) for value in params.values())


def broken(start, parts, end, space="    ", last=","):
    whole = start + ", ".join(parts) + end
    if len(whole) <= WIDTH or not parts:
        return whole
    return "\n".join([start.rstrip(), *(space + part.replace("\n", "\n" + space) + "," for part in parts[:-1]), space + parts[-1].replace("\n", "\n" + space) + last, end.lstrip()])


def nested(value, shown, sign, open_list="[", close_list="]", open_map="{", close_map="}", space="    ", last=",", start="", end=""):
    inner = lambda one, start="": nested(one, shown, sign, open_list, close_list, open_map, close_map, space, last, start)
    if isinstance(value, dict):
        return broken(start + open_map, [inner(one, sign(key)) for key, one in value.items()], close_map + end, space, last)
    if isinstance(value, list):
        return broken(start + open_list, [inner(one) for one in value], close_list + end, space, last)
    return start + shown(value) + end


def python_value(value, start=""):
    return nested(value, lambda one: quoted(one) if isinstance(one, str) else repr(one), lambda key: quoted(key) + ": ", start=start)


def script_key(key):
    return (key if re.fullmatch(r"[A-Za-z_]\w*", key) else quoted(key)) + ": "


def script_value(value, start="", end=""):
    return nested(value, quoted, script_key, open_map="{ ", close_map=" }", space="  ", start=start, end=end)


def python(name, params, needed=(), owner="app", wait=False):
    first = [key for key in needed if key in params][:SOON_POSITIONAL]
    if [key for key in params if key in needed][:len(first)] != first or list(needed)[:len(first)] != first:
        first = []
    parts = [python_value(params[key]) for key in first] + [python_value(value, f"{key}=") for key, value in params.items() if key not in first]
    return broken(f"{'await ' if wait else ''}{owner}.{snake(name)}(", parts, ")")


def python_raw(name, params):
    return broken("app.invoke(", [quoted(name)] + [python_value(value, f"{key}=") for key, value in params.items()], ")")


def script(name, params, needed=(), owner="app"):
    first = [key for key in needed if key in params]
    rest = {key: value for key, value in params.items() if key not in first}
    parts = [script_value(params[key]) for key in first] + ([script_value(rest)] if rest else [])
    return called(f"await {owner}.{name}(", parts, [params[key] for key in first] + ([rest] if rest else []))


def called(start, parts, given):
    if parts and isinstance(given[-1], (dict, list)) and len(start + ", ".join(parts)) > WIDTH - 2 and "\n" not in "".join(parts[:-1]):
        head = start + ", ".join([*parts[:-1], ""])
        if len(head) < WIDTH / 2:
            return script_value(given[-1], head, ");")
    return broken(start, parts, ");", "  ")


def script_raw(name, params):
    return called("await app.invoke(", [quoted(name)] + ([script_value(params)] if params else []), [name] + ([params] if params else []))


def php(name, params):
    text = lambda one: "'" + one.replace("\\", "\\\\").replace("'", "\\'") + "'" if "\n" not in one else quoted(one).replace("$", "\\$")
    shown = lambda one: text(one) if isinstance(one, str) else quoted(one)
    return nested(params, shown, lambda key: text(key) + " => ", open_map="[", close_map="]", start=f"$app->call('{name}', ", end=");") if params else f"$app->call('{name}');"


def ruby(name, params):
    sign = lambda key: (key if re.fullmatch(r"[A-Za-z_]\w*", key) else quoted(key)) + ": "
    shown = lambda one: quoted(one).replace("#{", "\\#{")
    whole = lambda value, start: nested(value, shown, sign, open_map="{ ", close_map=" }", space="  ", start=start)
    return broken("app.call(", [quoted(name)] + [whole(value, sign(key)) for key, value in params.items()], ")", "  ", "")


def go(name, params):
    start, end = f'err = app.call("{name}", ', ", &result)"
    return nested(params, quoted, lambda key: quoted(key) + ": ", "[]any{", "}", "Params{", "}", "\t", start=start, end=end) if params else start + "Params{}" + end


def java(name, params):
    def whole(value, start="", end=""):
        if isinstance(value, dict):
            return broken(start + "Map.of(", [whole(one, f"{quoted(key)}, ") for key, one in value.items()], ")" + end, last="")
        if isinstance(value, list):
            return broken(start + "List.of(", [whole(one) for one in value], ")" + end, last="")
        return start + (f"{value}L" if isinstance(value, int) and not isinstance(value, bool) and abs(value) > 2 ** 31 else quoted(value)) + end
    return whole(params, f'app.call("{name}", ', ");")


def csharp(name, params):
    def whole(value, start="", end="", new="new JsonObject"):
        if isinstance(value, dict):
            return broken(start + new + " { ", [whole(one, f"[{quoted(key)}] = ") for key, one in value.items()], " }" + end)
        if isinstance(value, list):
            return broken(start + "new JsonArray(", [whole(one) for one in value], ")" + end, last="")
        return start + quoted(value) + end
    return whole(params, f'await Call("{name}", ', ");", "new()") if params else f'await Call("{name}");'


def rust(name, params):
    start, end = f'app.call("{name}", json!(', "))?;"
    return nested(params, quoted, lambda key: quoted(key) + ": ", open_map="{ ", close_map=" }", start=start, end=end) if params else start + "{}" + end


def json_text(value):
    return nested(value, quoted, lambda key: quoted(key) + ": ", space="  ", last="")


def json_line(name, params):
    whole = quoted({"id": 1, "method": name, "params": params})
    return whole if len(whole) <= WIDTH else '{"id": 1, "method": ' + quoted(name) + ', "params": ' + json_text(params) + "}"


def shell_word(text):
    text = str(text) if not isinstance(text, bool) else quoted(text)
    return text if re.fullmatch(r"[\w@./:=+-]+", text) else '"' + text + '"' if re.fullmatch(r"[^\"\\$`!]+", text) else shlex.quote(text)


def lines_of(parts):
    whole = " ".join(parts)
    if len(whole) <= WIDTH:
        return whole
    return " \\\n  ".join(parts)


def shell(name, params, raw=False):
    start = f"./userbot_api call my_data {'raw/' if raw else ''}{name}"
    if not params:
        return start
    if not raw and flat(params) and not any("\n" in str(value) for value in params.values()):
        return lines_of([start, *(f"{key}=" + shell_word(value.replace(FILE_PLACE, "file:") if isinstance(value, str) else value) for key, value in params.items())])
    return f"{start} {shlex.quote(json_text(params))}"


def http(name, params, raw=False):
    start = f"curl -s http://127.0.0.1:8090/user$TOKEN/{'raw/' if raw else ''}{name}"
    if not params:
        return start
    if not raw and flat(params) and not any("\n" in str(value) for value in params.values()):
        send = lambda key, value: ["-F", f"{key}=@{value[len(FILE_PLACE):]}"] if str(value).startswith(FILE_PLACE) else None
        files = any(send(*pair) for pair in params.items())
        sign = "--form-string" if files else "--data-urlencode"
        safe = lambda value: re.fullmatch(r"[\w@.:/,-]+", str(value))
        return lines_of([start, *(" ".join(send(key, value) or ["-d" if not files and safe(value) else sign, shell_word(f"{key}={quoted(value) if isinstance(value, bool) else value}")]) for key, value in params.items())])
    return f"{start} \\\n  -H 'Content-Type: application/json' \\\n  -d {shlex.quote(json_text(params))}"


OTHERS = {"php": php, "ruby": ruby, "go": go, "java": java, "csharp": csharp, "rust": rust}


def other(language, name, params, raw=False):
    params = with_files(params)
    if language in ("shell", "http"):
        return {"shell": shell, "http": http}[language](name, params, raw)
    name = f"raw/{name}" if raw else name
    if language == "bash":
        return f"call {name}" + (" " + shlex.quote(json_text(params)) if params else "")
    return json_line(name, params) if language == "json" else OTHERS[language](name, params)
