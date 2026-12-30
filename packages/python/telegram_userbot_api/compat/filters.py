# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import re
from typing import Any, Callable, Dict, List, Optional, Tuple, Union

from . import enums, types
from .constants import COMMAND_WORDS, ESCAPED_MARKS, FIELD_FILTERS, GROUP_TYPES, MYSELF
from .handlers import is_async, run


Step = Tuple[Callable[[Any, Any], Any], Any, bool]


class Filter:
    fast: Optional[Callable[[Any, Any], Any]] = None
    _is_async = True
    _only_looks = False

    def __init_subclass__(cls, **more: Any) -> None:
        super().__init_subclass__(**more)
        cls._is_async = is_async(cls.__call__)

    async def __call__(self, client: Any, update: Any) -> bool:
        if self.fast is None:
            raise NotImplementedError
        return bool(self.fast(client, update))

    def __invert__(self) -> "InvertFilter":
        return InvertFilter(self)

    def __and__(self, other: "Filter") -> "AndFilter":
        return AndFilter(self, other)

    def __or__(self, other: "Filter") -> "OrFilter":
        return OrFilter(self, other)


def steps_of(one: Any) -> Optional[Tuple[Step, ...]]:
    if isinstance(one, AndFilter):
        return one.steps
    fast = getattr(one, "fast", None)
    if fast is None:
        return None
    if isinstance(one, InvertFilter) and one._only_looks:
        return ((one.base.fast, one.base, False),)
    return ((fast, one if getattr(one, "_only_looks", False) else None, True),)


async def asked(one: Any, client: Any, update: Any) -> bool:
    fast = getattr(one, "fast", None)
    return bool(fast(client, update) if fast is not None else await run(client, one, client, update))


class InvertFilter(Filter):
    def __init__(self, base: Any) -> None:
        self.base = base
        fast = getattr(base, "fast", None)
        self._only_looks = getattr(base, "_only_looks", False)
        if fast is not None:
            self.fast = lambda client, update: not fast(client, update)

    async def __call__(self, client: Any, update: Any) -> bool:
        return not await asked(self.base, client, update)


class PairFilter(Filter):
    stops_at = False

    def __init__(self, base: Any, other: Any) -> None:
        self.base, self.other = base, other
        one, two, stops_at = getattr(base, "fast", None), getattr(other, "fast", None), self.stops_at
        self._only_looks = getattr(base, "_only_looks", False) and getattr(other, "_only_looks", False)
        if one is not None and two is not None:
            self.fast = lambda client, update: stops_at if bool(one(client, update)) is stops_at else bool(two(client, update))

    async def __call__(self, client: Any, update: Any) -> bool:
        return self.stops_at if await asked(self.base, client, update) is self.stops_at else await asked(self.other, client, update)


class AndFilter(PairFilter):
    steps: Optional[Tuple[Step, ...]] = None

    def __init__(self, base: Any, other: Any) -> None:
        super().__init__(base, other)
        before, after = steps_of(base), steps_of(other)
        self.steps = before + after if before and after else None


class OrFilter(PairFilter):
    stops_at = True


def create(func: Callable[..., Any], name: Optional[str] = None, **kwargs: Any) -> Filter:
    return type(name or func.__name__ or "CustomFilter", (Filter,), {"__call__": func, "fast": None, **kwargs})()


def quick(name: str, func: Callable[[Any, Any], Any]) -> Filter:
    made = type(name.title().replace("_", "") + "Filter", (Filter,), {"_only_looks": True})()
    made.fast = func
    return made


def present(field: str) -> Callable[[Any, Any], bool]:
    return lambda _, update: bool(getattr(update, field, None))


def sender_of(update: Any) -> Any:
    if isinstance(update, types.User):
        return update
    if isinstance(update, types.ChatBoostUpdated):
        return update.boost.from_user if update.boost else None
    return getattr(update, "from_user", None) or getattr(update, "user", None)


def chat_of(update: Any) -> Any:
    return getattr(update, "chat", None)


def message_of(update: Any) -> Any:
    return update if isinstance(update, types.Message) else update.message if isinstance(update, types.CallbackQuery) else None


def sender_chat_of(update: Any) -> Any:
    for name in ("sender_chat", "actor_chat"):
        if name in getattr(update, "_fields", ()):
            return getattr(update, name)
    message = message_of(update)
    return message.sender_chat if message else None


def in_chat(*kinds: str) -> Callable[[Any, Any], bool]:
    known = [getattr(enums.ChatType, kind) for kind in kinds]
    return lambda _, update: getattr(chat_of(update), "type", None) in known


def offer(state: str) -> Callable[[Any, Any], bool]:
    known = getattr(enums.GiftPurchaseOfferState, state)
    return lambda _, message: getattr(message.upgraded_gift_purchase_offer, "state", None) == known


def is_mine(_: Any, update: Any) -> bool:
    return bool(getattr(sender_of(update), "is_self", False) or getattr(update, "outgoing", False))


def is_linked(_: Any, update: Any) -> bool:
    message = message_of(update)
    origin = message and message.forward_origin
    return bool(origin and origin.type == enums.MessageOriginType.CHANNEL and origin.chat.id == getattr(message.sender_chat, "id", None))


def is_place(live: bool) -> Callable[[Any, Any], bool]:
    return lambda _, message: bool(message.location) and bool(message.location.live_period) is live


SPECIAL: Dict[str, Callable[[Any, Any], Any]] = {
    "all": lambda _, __: True,
    "me": is_mine,
    "bot": lambda _, update: getattr(sender_of(update), "is_bot", False),
    "sender_chat": lambda _, update: sender_chat_of(update),
    "incoming": lambda _, update: not getattr(update, "outgoing", False),
    "outgoing": lambda _, update: getattr(update, "outgoing", False),
    "reply": lambda _, message: message.reply_to_message_id or message.reply_to_story_id,
    "self_destruction": lambda _, message: next((True for name in ("photo", "voice", "video", "video_note") if getattr(getattr(message, name), "ttl_seconds", None)), False),
    "location": is_place(False),
    "live_location": is_place(True),
    "private": in_chat("PRIVATE", "BOT"),
    "group": in_chat(*GROUP_TYPES),
    "channel": in_chat("CHANNEL"),
    "direct": in_chat("DIRECT"),
    "forum": lambda _, update: getattr(chat_of(update), "is_forum", False),
    "reply_keyboard": lambda _, message: isinstance(message.reply_markup, types.ReplyKeyboardMarkup),
    "inline_keyboard": lambda _, message: isinstance(message.reply_markup, types.InlineKeyboardMarkup),
    "admin": lambda _, update: getattr(chat_of(update), "is_admin", False),
    "business": lambda _, update: getattr(message_of(update), "business_connection_id", None),
    "linked_channel": is_linked,
    "gift_offer": offer("PENDING"),
    "gift_offer_accepted": offer("ACCEPTED"),
    "gift_offer_rejected": lambda _, message: offer("REJECTED")(_, message) or bool(message.upgraded_gift_purchase_offer_rejected),
    "ephemeral": lambda _, message: message.ephemeral_message_id is not None,
}

globals().update((name, quick(name, func)) for name, func in SPECIAL.items())
globals().update((name, quick(name, present(field))) for name, field in FIELD_FILTERS.items())


_last: Tuple[Any, str, Optional[str]] = (None, "", None)


def words_of(given: Any) -> Tuple[Any, str, Optional[str]]:
    global _last
    known = _last
    if known[0] is not given:
        text = str(given)
        _last = known = (given, text, text.lower() if text.isascii() else None)
    return known


class CommandFilter(Filter):
    def __init__(self, commands: List[str], prefixes: List[str], case_sensitive: bool) -> None:
        self.commands, self.prefixes, self.case_sensitive = commands, prefixes, case_sensitive
        self.known: Dict[str, "re.Pattern[str]"] = {}
        starts = [prefix + command for prefix in prefixes for command in commands]
        self.starts = tuple(start.lower() for start in starts) if "".join(starts).isascii() else None
        self.fast = self.found

    def pattern(self, username: str) -> "re.Pattern[str]":
        if username not in self.known:
            every = "|".join(f"({re.escape(command)})" for command in self.commands)
            self.known[username] = re.compile(rf"(?:{every})(?:@?{re.escape(username)})?(?:\s|$)", 0 if self.case_sensitive else re.IGNORECASE)
        return self.known[username]

    def found(self, client: Any, message: Any) -> bool:
        text = message.text or message.caption
        message.command = None
        if not text:
            return False
        _, text, small = words_of(text)
        if small is not None and self.starts is not None and not small.startswith(self.starts):
            return False
        pattern = self.pattern(getattr(client.me, "username", None) or "")
        for prefix in self.prefixes:
            found = pattern.match(text, len(prefix)) if text.startswith(prefix) else None
            if found:
                rest = COMMAND_WORDS.finditer(text, found.end())
                message.command = [self.commands[(found.lastindex or 1) - 1], *(ESCAPED_MARKS.sub(r"\1", word["inner"] or word["word"] or "") for word in rest)]
                return True
        return False


def command(commands: Union[str, List[str]], prefixes: Union[str, List[str], None] = "/", case_sensitive: bool = False) -> Filter:
    names = [commands] if isinstance(commands, str) else list(commands)
    starts = [""] if not prefixes else [prefixes] if isinstance(prefixes, str) else list(prefixes)
    return CommandFilter(list(dict.fromkeys(name if case_sensitive else name.lower() for name in names)), starts, case_sensitive)


class RegexFilter(Filter):
    def __init__(self, pattern: "re.Pattern[str]") -> None:
        self.p = pattern
        self.fast = self.found

    def found(self, _: Any, update: Any) -> bool:
        if isinstance(update, types.Message):
            value = update.text or update.caption
        elif isinstance(update, types.CallbackQuery):
            value = update.data
        elif isinstance(update, (types.ChosenInlineResult, types.InlineQuery)):
            value = update.query
        elif isinstance(update, types.PreCheckoutQuery):
            value = update.invoice_payload
        else:
            raise ValueError(f"Regex filter doesn't work with {type(update)}")
        if value:
            update.matches = list(self.p.finditer(str(value) if isinstance(value, str) else value)) or None
        return bool(update.matches)


def regex(pattern: Union[str, "re.Pattern[str]"], flags: int = 0) -> Filter:
    return RegexFilter(re.compile(pattern, flags) if isinstance(pattern, str) else pattern)


class SetFilter(Filter, set):  # type: ignore[type-arg]
    __hash__ = object.__hash__  # type: ignore[assignment]
    _only_looks = True

    def __init__(self, given: Any = None) -> None:
        every = [] if given is None else list(given) if isinstance(given, (list, tuple, set, frozenset, range)) else [given]
        super().__init__("me" if one in MYSELF else one.lower().strip("@") if isinstance(one, str) else one for one in every)
        self.fast = self.found

    def names(self, one: Any) -> bool:
        username = getattr(one, "username", None)
        return one.id in self or bool(username and username.lower() in self)

    def found(self, client: Any, update: Any) -> bool:
        raise NotImplementedError


class user(SetFilter):
    def found(self, client: Any, update: Any) -> bool:
        sender = sender_of(update)
        return bool(sender) and (self.names(sender) or "me" in self and bool(sender.is_self))


class chat(SetFilter):
    def found(self, client: Any, update: Any) -> bool:
        place, sender = chat_of(update), sender_of(update)
        return bool(place) and (self.names(place) or "me" in self and bool(sender and sender.is_self and place.id == sender.id))


class topic(SetFilter):
    def found(self, client: Any, update: Any) -> bool:
        message = message_of(update)
        return bool(message) and message.message_thread_id in self and message.message_thread_id is not None
