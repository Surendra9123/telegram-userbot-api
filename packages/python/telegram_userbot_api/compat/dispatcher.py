# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import logging
from typing import Any, Dict, List as Listing, Optional, Tuple

from . import errors, types
from .bound import ContinuePropagation, StopPropagation
from .handlers import ALL, Handler, run

log = logging.getLogger(__name__)
LINK, RAW = "connection", "raw_update"
SHAPES = {
    "message": "Message", "channel_post": "Message", "edited_message": "Message", "edited_channel_post": "Message", "business_message": "Message", "edited_business_message": "Message", "guest_message": "Message",
    "callback_query": "CallbackQuery", "inline_query": "InlineQuery", "chosen_inline_result": "ChosenInlineResult", "pre_checkout_query": "PreCheckoutQuery", "shipping_query": "ShippingQuery",
    "chat_member": "ChatMemberUpdated", "my_chat_member": "ChatMemberUpdated", "chat_join_request": "ChatJoinRequest", "poll": "Poll", "poll_answer": "Poll", "user_status": "User", "story": "Story",
    "message_reaction": "MessageReactionUpdated", "message_reaction_count": "MessageReactionCountUpdated", "chat_boost": "ChatBoostUpdated", "removed_chat_boost": "ChatBoostUpdated",
    "purchased_paid_media": "PurchasedPaidMedia", "business_connection": "BusinessConnection", "managed_bot": "ManagedBotUpdated", "widget_query": "WidgetQuery", "shared_widget_query": "SharedWidgetQuery",
    "stopped_message_generation": "MessageGenerationStopped",
}
WITH_MESSAGE = ("callback_query",)


def deleted(raw: Dict[str, Any], client: Any) -> Any:
    about = {"chat": raw.get("chat"), "business_connection_id": raw.get("business_connection_id")}
    return types.List(types.Message._of({"message_id": number, **about}, client) for number in raw.get("message_ids", []))


def poll_answer(raw: Dict[str, Any]) -> Dict[str, Any]:
    return {"id": raw.get("poll_id"), "voter": raw.get("user") or raw.get("voter_chat"), "chosen_option_ids": raw.get("option_ids")}


def user_status(raw: Dict[str, Any]) -> Dict[str, Any]:
    return {**raw.get("user", {}), **{name: value for name, value in raw.items() if name != "user"}}


class Named:
    def __init__(self, handler: Any) -> None:
        self.handler = handler

    def __str__(self) -> str:
        return f"{type(self.handler).__name__} {getattr(self.handler.callback, '__qualname__', self.handler.callback)}"


class Dispatcher:
    def __init__(self, client: Any) -> None:
        self.client = client
        self.groups: Dict[int, Listing[Any]] = {}
        self.updates_queue: "asyncio.Queue[Optional[Dict[str, Any]]]" = asyncio.Queue()
        self.handler_worker_tasks: Listing["asyncio.Task[None]"] = []
        self.kinds: Tuple[str, ...] = ()
        self.is_open = False
        self.was_up: Optional[bool] = None
        self.again: Any = None

    def wanted(self) -> Tuple[str, ...]:
        kinds = {kind for group in self.groups.values() for handler in group for kind in getattr(handler, "kinds", ())}
        return (*sorted(kinds), LINK)

    async def told(self, work: Any) -> None:
        if work is not None:
            try:
                await run(self.client, work, self.client)
            except Exception as problem:
                log.exception(problem)

    async def start(self) -> None:
        self.updates_queue = asyncio.Queue()
        self.is_open = not self.client.no_updates
        if self.is_open:
            await self.listen(self.client.skip_updates)
        await self.told(self.client.start_handler)
        if self.is_open:
            self.handler_worker_tasks = [asyncio.get_running_loop().create_task(self.handler_worker()) for _ in range(self.client.workers)]

    async def listen(self, skip: bool = False) -> None:
        self.kinds = self.wanted()
        log.debug("[%s] Wants the updates %s", self.client.name, ", ".join(self.kinds))
        few = self.client.raw_updates
        which = {"allowed_updates": list(self.kinds)} if few is None or RAW not in self.kinds else {"handlers": [
            {"id": 1, "kinds": [kind for kind in self.kinds if kind != RAW]},
            {"id": 2, "kinds": [RAW], "filter": ["or", ["in", "update._", *few], ["in", "update.message._", *few]]},
        ]}
        await self.client.engine.ask("receiveUpdates", {**which, "skip_waiting": skip}, self.client.account)

    async def stop(self, clear_handlers: bool = True) -> None:
        await self.told(self.client.stop_handler)
        self.is_open = False
        tasks, self.handler_worker_tasks = self.handler_worker_tasks, []
        for _ in tasks:
            self.updates_queue.put_nowait(None)
        mine = asyncio.current_task()
        await asyncio.gather(*(task for task in tasks if task is not mine), return_exceptions=True)
        if clear_handlers:
            self.groups = {}

    async def renew(self) -> None:
        tasks, mine = self.handler_worker_tasks, asyncio.current_task()
        for task in tasks:
            if task is not mine:
                task.cancel()
        kept = [task for task in tasks if task is mine]
        loop = asyncio.get_running_loop()
        self.handler_worker_tasks = kept + [loop.create_task(self.handler_worker()) for _ in range(self.client.workers - len(kept))]

    def add_handler(self, handler: Any, group: int = 0) -> None:
        groups = {**self.groups, group: [*self.groups.get(group, []), handler]}
        self.groups = dict(sorted(groups.items()))
        self.changed()

    def remove_handler(self, handler: Any, group: int = 0) -> None:
        if group not in self.groups:
            raise ValueError(f"Group {group} does not exist. Handler was not removed.")
        left = list(self.groups[group])
        left.remove(handler)
        self.groups = {place: left if place == group else others for place, others in self.groups.items() if place != group or left}
        self.changed()

    def changed(self) -> None:
        if self.is_open and self.again is None and set(self.wanted()) - set(self.kinds):
            loop = self.client.loop
            self.again = True
            loop.call_soon_threadsafe(lambda: loop.create_task(self.relisten()))

    async def relisten(self) -> None:
        self.again = None
        try:
            if self.is_open:
                await self.listen()
        except (OSError, errors.RPCError) as problem:
            log.warning("The new handlers cannot get updates yet: %s", problem)

    def take(self, update: Dict[str, Any]) -> None:
        if LINK in update:
            self.linked(bool(update[LINK].get("is_connected")))
        elif self.is_open and update.get("my_chat_member", {}).get("chat", {}).get("type") != "private":
            self.updates_queue.put_nowait(update)

    def linked(self, is_up: bool) -> None:
        before, self.was_up = self.was_up, is_up
        log.info("[%s] %s", self.client.name, "Connected to Telegram" if is_up else "No connection to Telegram")
        work = self.client.connect_handler if is_up else self.client.disconnect_handler
        if work is not None and before is not is_up:
            self.client.background(run(self.client, work, self.client))

    async def handler_worker(self) -> None:
        while True:
            update = await self.updates_queue.get()
            if update is None:
                return
            for kind, raw in update.items():
                if kind == "update_id" or not isinstance(raw, dict):
                    continue
                try:
                    await self.handle(kind, raw)
                except StopPropagation:
                    pass
                except Exception as problem:
                    log.exception(problem)

    async def parsed(self, kind: str, raw: Dict[str, Any]) -> Tuple[Any, ...]:
        client = self.client
        if kind == RAW:
            from .raw import read

            users, chats = ({one["id"]: read(one) for one in raw.get(name, [])} for name in ("users", "chats"))
            return read(raw["update"]), users, chats
        if kind in ("deleted_messages", "deleted_business_messages"):
            return (deleted(raw, client),)
        if client.fetch_replies:
            message = raw.get("message") if kind in WITH_MESSAGE else raw if SHAPES.get(kind) == "Message" else None
            if message:
                await client._complete(message)
        raw = poll_answer(raw) if kind == "poll_answer" else user_status(raw) if kind == "user_status" else raw
        return (getattr(types, SHAPES[kind])._of(raw, client),)

    async def handle(self, kind: str, raw: Dict[str, Any]) -> None:
        given: Tuple[Any, ...] = ()
        for group in self.groups.values():
            for handler in group:
                if kind not in getattr(handler, "kinds", ()):
                    continue
                given = given or await self.parsed(kind, raw)
                try:
                    if not await handler.check(self.client, given[0]):
                        log.debug("[%s] The filters of %s do not fit", self.client.name, Named(handler))
                        continue
                except Exception as problem:
                    log.exception(problem)
                    continue
                try:
                    log.debug("[%s] %s is called for %s", self.client.name, Named(handler), kind)
                    await run(self.client, handler.callback, self.client, *given)
                except StopPropagation:
                    raise
                except ContinuePropagation:
                    continue
                except Exception as problem:
                    await self.failed(problem, handler, given)
                break

    async def failed(self, problem: Exception, handler: Handler, given: Tuple[Any, ...]) -> None:
        is_handled = False
        for group in self.groups.values():
            for one in group:
                if not hasattr(one, "exceptions") or not isinstance(problem, one.exceptions):
                    continue
                is_handled = True
                try:
                    await run(self.client, one.callback, self.client, problem, handler, given[0], *(given[1:] or ({}, {})))
                except StopPropagation:
                    return
                except ContinuePropagation:
                    continue
                except Exception:
                    log.exception("Error handler raised an exception:")
                break
        if not is_handled:
            log.error("Unexpected exception raised in %s:", type(handler).__name__, exc_info=(type(problem), problem, problem.__traceback__))


def decorator(name: str) -> Any:
    from . import handlers

    kind = getattr(handlers, name + "Handler")

    def on(self: Any = None, filters: Any = None, group: int = 0) -> Any:
        def keep(func: Any) -> Any:
            if hasattr(self, "add_handler"):
                self.add_handler(kind(func, filters), group)
            else:
                place = filters if self is not None and isinstance(filters, int) else group
                func.handlers = [*getattr(func, "handlers", []), (kind(func, self if self is not None else filters), place)]
            return func

        return keep

    on.__doc__ = f"Registers a function for {name}."
    return on


def decorators() -> Dict[str, Any]:
    names = {"PurchasedPaidMedia": "purchased_paid_media", "ManagedBotUpdated": "managed_bot"}
    out = {}
    for name, kinds in ALL.items():
        if kinds:
            word = names.get(name) or "".join("_" + letter.lower() if letter.isupper() else letter for letter in name)[1:]
            out["on_" + word] = decorator(name)
    return out
