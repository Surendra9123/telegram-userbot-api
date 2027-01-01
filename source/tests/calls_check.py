# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import asyncio, importlib, inspect, json, os, pkgutil, signal, sys, typing
from concurrent.futures import Future

import telegram_userbot_api as package
from telegram_userbot_api import ApiError, Client, OutcomeUnknown, client, objects, types

LOOSE = {"name": "a", "gives": "b", "more": "c", "method": "d", "kind": "e", "limit": 7, "step": "g", "go_on": "h", "params": "i"}


def note(name, value=None):
    print("NOTE " + json.dumps([name, value]) + "\n", end="", flush=True)


def hints():
    wrong, count = [], 0
    modules = [package] + [importlib.import_module(m.name) for m in pkgutil.walk_packages(package.__path__, package.__name__ + ".") if not m.name.endswith("__main__")]
    for module in modules:
        found = [thing for thing in vars(module).values() if getattr(thing, "__module__", None) == module.__name__ and (inspect.isclass(thing) or inspect.isfunction(thing))]
        found += [thing for one in found if inspect.isclass(one) for thing in vars(one).values() if inspect.isfunction(thing) or isinstance(thing, property)]
        for thing in found:
            thing, count = thing.fget if isinstance(thing, property) else thing, count + 1
            try:
                typing.get_type_hints(thing)
            except Exception as problem:
                wrong.append(f"{module.__name__}.{getattr(thing, '__qualname__', thing)}: {problem}")
    return wrong, count


class Quiet(Client):
    def _request(self, method, params, kind=""):
        self.asked = (method, params)
        done = Future()
        done.set_result(objects.shaped({"messages": [], "chats": [], "members": [], "total_count": 0}, kind, self))
        return done


def called(app, thing, name, wrong):
    needed, more = {}, {}
    for one in list(inspect.signature(thing).parameters.values()):
        if one.kind is one.VAR_KEYWORD:
            more = {key: value for key, value in LOOSE.items() if key not in needed}
        elif one.kind is not one.VAR_POSITIONAL:
            needed[one.name] = f"<{one.name}>"
    app.asked = None
    try:
        thing(**needed, **more)
        method, params = app.asked
        lost = [value for value in (*needed.values(), *more.values()) if value not in params.values()]
        if lost or method.lower() != method.lower().strip("_"):
            wrong.append(f"{name}: {method} does not get {lost}")
    except Exception as problem:
        wrong.append(f"{name}: {type(problem).__name__}: {problem}")


def data_for(kind, depth=2):
    fields = objects.KINDS[kind]._fields if kind in objects.KINDS else {}
    return {name: data_for(inside, depth - 1) if inside in objects.KINDS and depth else [] if inside.endswith("[]") else f"[{name}]" for name, inside in fields.items()}


def calls():
    app, wrong, count = Quiet("quiet"), [], 0
    for name, thing in vars(client.Methods).items():
        if inspect.isfunction(thing) and not name.startswith("_"):
            called(app, getattr(app, name), name, wrong)
            count += 1
    for kind, owner in objects.KINDS.items():
        if owner.__module__ == types.__name__:
            one = objects.shaped(data_for(kind), kind, app)
            for name, thing in vars(owner).items():
                if inspect.isfunction(thing):
                    called(app, getattr(one, name), f"{kind}.{name}", wrong)
                    count += 1
    rich, message = {"html": "<h1>x</h1>"}, objects.shaped({"message_id": 5, "chat": {"id": 7}}, "Message", app)
    for name, thing in (("edit_message_text", lambda: app.edit_message_text(7, 5, rich_message=rich)), ("Message.edit", lambda: message.edit(rich_message=rich)), ("Message.edit_text", lambda: message.edit_text(rich_message=rich))):
        thing()
        given = {key: value for key, value in app.asked[1].items() if value is not None}
        if given != {"chat_id": 7, "message_id": 5, "rich_message": rich}:
            wrong.append(f"{name} without text: {app.asked}")
    for method in ("call", "invoke"):
        getattr(app, method)("some.method", **LOOSE)
        if app.asked[1] != LOOSE:
            wrong.append(f"{method}: {app.asked}")
    pages = {name: value for name, value in LOOSE.items() if name != "limit"}
    for name, thing in (("history", lambda: app.history("me", **pages)), ("search", lambda: app.search("me", **pages)), ("chats", lambda: app.chats(**pages)), ("members", lambda: app.members("me", **pages))):
        try:
            list(thing())
            if not pages.items() <= app.asked[1].items():
                wrong.append(f"{name}: {app.asked}")
        except Exception as problem:
            wrong.append(f"{name}: {type(problem).__name__}: {problem}")
    return wrong, count


async def killed(text):
    async with Client("killed", session_string=text) as app:
        await app.send_message("me", "before")
        note("slow")
        await asyncio.to_thread(sys.stdin.readline)
        work = [asyncio.ensure_future(app.send_message("me", f"in between {n}")) for n in range(3)]
        await asyncio.sleep(0.3)
        os.kill(app._engine.process.pid, signal.SIGKILL)
        found = await asyncio.gather(*work, return_exceptions=True)
        note("killed", [[type(one) is OutcomeUnknown, isinstance(one, ApiError), str(one)] for one in found])
        await asyncio.to_thread(sys.stdin.readline)
        for _ in range(100):
            try:
                note("after", (await app.send_message("me", "after")).text)
                break
            except OutcomeUnknown:
                raise
            except ApiError:
                await asyncio.sleep(0.1)
        note("slow")
        await asyncio.to_thread(sys.stdin.readline)
        try:
            note("cut", (await app.create_chat_invite_link("@team_room")).invite_link)
        except ApiError as problem:
            note("cut", [type(problem) is OutcomeUnknown, isinstance(problem, ApiError), str(problem)])


if len(sys.argv) > 1:
    asyncio.run(killed(sys.argv[1]))
else:
    note("hints", hints())
    note("calls", calls())
