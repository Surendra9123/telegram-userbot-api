# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import asyncio
import io
import logging
import mimetypes
import ntpath
import os
import random
import re
import tempfile
from datetime import datetime
from pathlib import Path
from typing import Any, AsyncIterator, Callable, Dict, Iterable, List as Listing, Optional

from ..constants import PIECE
from ..program import place
from ..transfer import Pieces, piece_in
from . import calls, enums, errors, files, raw, types
from .calls import both
from .constants import ALL_PERMISSIONS, CHANNEL_BASE, FAR_FUTURE, FILE_ENDINGS, INVITE_LINK, MEDIA_FIELDS, OLD_PARTS, SEARCH_FILTERS, TOP_CHATS
from .extras import Extras
from .link import StopTransmission, Watch
from .objects import List

log = logging.getLogger(__name__)
WAYS = {enums.PhoneNumberCodeType.CHANGE: "sendChangePhoneCode", enums.PhoneNumberCodeType.VERIFY: "sendVerifyPhoneCode"}


def digits(phone: Any) -> str:
    return re.sub(r"\D", "", str(phone))


def is_one(value: Any) -> bool:
    return isinstance(value, (int, str))


def listed(value: Any) -> Listing[Any]:
    return [value] if is_one(value) else list(value)


def filter_of(value: Any) -> str:
    name = str(getattr(value, "value", value) or "")
    return SEARCH_FILTERS.get(name, name)


def photo_of(sizes: Any) -> Dict[str, Any]:
    small, big = sizes[0], sizes[-1]
    return {"small_file_id": small["file_id"], "small_file_unique_id": small["file_unique_id"], "big_file_id": big["file_id"], "big_file_unique_id": big["file_unique_id"], "added_date": big.get("date")}


def stubs(message: Optional[Dict[str, Any]]) -> Iterable[Dict[str, Any]]:
    reply = (message or {}).get("reply_to_message")
    if reply and not reply.get("date"):
        yield reply


class Special(Extras):
    @both
    async def get_me(self) -> Any:
        self.me = await self.run_method("getMe", {}, "User")
        self._is_bot = bool(self.me.is_bot)
        return self.me

    @both
    async def reset_session(self, id: int) -> bool:
        try:
            return await self.run_method("terminateSession", {"session_id": id})
        except errors.BadRequest as problem:
            if problem.is_unknown:
                return False
            raise

    @both
    async def get_users(self, user_ids: Any) -> Any:
        wanted = [await self._id(one) for one in listed(user_ids)]
        found = await self.request("getUsers", {"user_ids": wanted}) if wanted else []
        users = List(types.User._of(user, self) for user in found)
        return (users[0] if users else None) if is_one(user_ids) else users

    async def _id(self, who: Any) -> int:
        if isinstance(who, int):
            return who
        if isinstance(who, raw.TLObject):
            about = vars(who)
            if "channel_id" in about:
                return CHANNEL_BASE - about["channel_id"]
            return -about["chat_id"] if "chat_id" in about else about["user_id"] if "user_id" in about else await self._id("me")
        if str(who) in ("me", "self") and self.account:
            return self.account
        given = calls.Writer(self).value(str(who), "chat_id")
        if isinstance(given, int):
            return given
        return (await self.request("resolvePeer", {"phone_number" if given.startswith("+") else "chat_id": given}))["chat"]["id"]

    @both
    async def get_chat(self, chat_id: Any, force_full: bool = True) -> Any:
        link = INVITE_LINK.fullmatch(str(chat_id))
        if link:
            about = await self.request("getInviteLinkInfo", {"invite_link": chat_id})
            if about.get("chat") is None:
                return types.ChatPreview._of({**about, "members_count": about.get("member_count")}, self)
            chat_id = about["chat"]["id"]
        about = await self.run_method("getChat", {"chat_id": chat_id, "is_short": not force_full})
        return types.Chat._of({**about, "_whole": force_full}, self)

    @both
    async def get_chat_member(self, chat_id: Any, user_id: Any) -> Any:
        about = await self.run_method("getChatMember", {"chat_id": chat_id, "user_id": user_id})
        if about["status"] == "left":
            raise errors.UserNotParticipant(rpc_name="getChatMember")
        return types.ChatMember._of(about, self)

    async def _complete(self, about: Dict[str, Any]) -> None:
        inner = about.get("message") if isinstance(about.get("message"), dict) else about
        chat = (inner or {}).get("chat") or {}
        extra = {"business_connection_id": inner["business_connection_id"]} if inner.get("business_connection_id") else {}
        try:
            if inner is not about and inner and not inner.get("date"):
                found = await self.request("getMessages", {"chat_id": chat["id"], "message_ids": [inner["message_id"]], **extra})
                inner.update(found[0] if found else {})
            for reply in stubs(inner):
                found = await self.request("getMessages", {"chat_id": chat["id"], "replied_by": [inner["message_id"]], **extra})
                reply.update(found[0] if found else {})
        except (errors.RPCError, OSError, KeyError) as problem:
            log.debug("[%s] The replied message could not be loaded: %s", self.name, problem)

    @both
    async def get_messages(self, chat_id: Any = None, message_ids: Any = None, reply: Any = None, pinned: Any = None, replies: int = 1) -> Any:
        link = message_ids if isinstance(message_ids, str) and "/" in message_ids else chat_id if isinstance(chat_id, str) and "/" in chat_id and message_ids is None and not pinned else None
        if link:
            return await self.run_method("getMessageByLink", {"link": link}, "Message", "message")
        if chat_id is None or message_ids is None and not pinned:
            raise ValueError("Invalid chat_id." if chat_id is None else "Invalid message_ids.")
        if pinned:
            found = await self.run_method("getMessages", {"chat_id": chat_id, "pinned": True}, "[Message]")
            return found[0] if found else types.Message._of({"message_id": 0, "empty": True}, self)
        ids = [int(one) for one in listed(message_ids)]
        out = List()
        for at in range(0, len(ids), 100):
            part = ids[at : at + 100]
            if reply:
                out.extend(await self.run_method("getMessages", {"chat_id": chat_id, "replied_by": part}, "[Message]"))
                continue
            found = {one["message_id"]: one for one in await self.request("getMessages", calls.written(self, {"chat_id": chat_id, "message_ids": part}, calls.Writer(self)))}
            if replies and self.fetch_replies:
                await self._with_replies(chat_id, [one for one in found.values() if any(stubs(one))])
            out.extend(types.Message._of(found.get(one) or {"message_id": one, "empty": True}, self) for one in part)
        if not is_one(message_ids):
            return out
        return out[0] if out else types.Message._of({"message_id": ids[0], "empty": True}, self)

    async def _with_replies(self, chat_id: Any, messages: Listing[Dict[str, Any]]) -> None:
        wanted = {reply["message_id"] for one in messages for reply in stubs(one)}
        if not wanted:
            return
        try:
            found = await self.request("getMessages", calls.written(self, {"chat_id": chat_id, "message_ids": sorted(wanted)[:100]}, calls.Writer(self)))
        except errors.RPCError:
            return
        known = {one["message_id"]: one for one in found}
        for one in messages:
            for reply in stubs(one):
                reply.update(known.get(reply["message_id"], {}))

    async def _pages(self, method: str, params: Dict[str, Any], kind: str, path: str, limit: int = 0, step: int = 100, following: Optional[Callable[[Any, Listing[Any]], Any]] = None) -> AsyncIterator[Any]:
        left = abs(limit) or FAR_FUTURE
        params = calls.written(self, params, calls.Writer(self))
        while True:
            answer = await self.request(method, {**params, "limit": min(step, left)})
            items = calls.found_in(answer, path) or []
            for item in items:
                yield getattr(types, kind)._of(item, self)
                left -= 1
                if not left:
                    return
            more = following(answer, items) if following else answer.get("next_offset") and {"offset": answer["next_offset"]}
            if not items or not more:
                return
            params.update(more)

    def _counted(self, name: str = "offset", start: int = 0) -> Callable[[Any, Listing[Any]], Any]:
        at = start

        def following(_: Any, items: Listing[Any]) -> Dict[str, Any]:
            nonlocal at
            at += len(items)
            return {name: at}

        return following

    async def _count(self, method: str, **params: Any) -> int:
        return (await self.request(method, {**calls.written(self, params, calls.Writer(self)), "limit": 1}))["total_count"]

    async def _history(self, method: str, params: Dict[str, Any], limit: int, offset: int, offset_id: Any, offset_date: Any, min_id: int, max_id: int, reverse: bool, wider: int = 1) -> AsyncIterator[Any]:
        left, step = limit or FAR_FUTURE, min(100, limit or FAR_FUTURE)
        low, high = min_id - wider if min_id else 0, max_id + wider if max_id else 0
        at = offset_id or (low or 1 if reverse else high)
        shift = offset - step if reverse else offset
        fixed = {**params, "min_id": low, "max_id": high, "offset_date": offset_date or None}
        while True:
            answer = await self.request(method, calls.written(self, {**fixed, "offset_id": at, "add_offset": shift, "limit": step}, calls.Writer(self)))
            found = answer["messages"]
            if reverse:
                found.reverse()
            if not found:
                return
            if self.fetch_replies and params.get("chat_id") is not None:
                await self._with_replies(params["chat_id"], [one for one in found if any(stubs(one))])
            at, fixed["offset_date"] = found[-1]["message_id"] + (1 if reverse else 0), None
            for one in found:
                yield types.Message._of(one, self)
                left -= 1
                if not left:
                    return

    @both
    async def get_chat_history(self, chat_id: Any, limit: int = 0, offset: int = 0, offset_id: Any = None, offset_date: Any = None, min_id: int = 0, max_id: int = 0, reverse: bool = False) -> AsyncIterator[Any]:
        async for one in self._history("getChatHistory", {"chat_id": chat_id}, limit, offset, offset_id, offset_date, min_id, max_id, reverse):
            yield one

    @both
    async def get_direct_messages_chat_topic_history(self, chat_id: Any, topic_id: int, limit: int = 0, offset: int = 0, offset_id: int = 0, offset_date: Any = None, min_id: int = 0, max_id: int = 0, reverse: bool = False) -> AsyncIterator[Any]:
        async for one in self._history("getDirectMessagesTopicHistory", {"chat_id": chat_id, "topic_id": topic_id}, limit, offset, offset_id, offset_date, min_id, max_id, reverse, 0):
            yield one

    @both
    async def get_chat_history_count(self, chat_id: Any) -> int:
        return await self._count("getChatHistory", chat_id=chat_id)

    @both
    async def get_discussion_replies(self, chat_id: Any, message_id: int, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._pages("getChatHistory", {"chat_id": chat_id, "message_thread_id": message_id}, "Message", "messages", limit, following=self._counted("add_offset")):
            yield one

    @both
    async def get_discussion_replies_count(self, chat_id: Any, message_id: int) -> int:
        return await self._count("getChatHistory", chat_id=chat_id, message_thread_id=message_id)

    @both
    async def get_user_personal_chat_messages(self, user_id: Any, limit: int = 0, min_id: int = 0, max_id: int = 0) -> AsyncIterator[Any]:
        for one in await self.run_method("getUserPersonalChatMessages", {"user_id": user_id, "limit": min(limit or 20, 20), "min_id": min_id - 1 if min_id else None, "max_id": max_id + 1 if max_id else None}, "[Message]"):
            yield one

    def _search(self, chat_id: Any, query: str, filter: Any, from_user: Any = None, message_thread_id: Any = None, **more: Any) -> Dict[str, Any]:
        return {"chat_id": chat_id, "query": query or None, "filter": filter_of(filter) or None, "from_user_id": from_user, "message_thread_id": message_thread_id, **{name: value or None for name, value in more.items()}}

    @both
    async def search_messages(
        self, chat_id: Any, query: str = "", offset: int = 0, offset_id: int = 0, min_date: Any = None, max_date: Any = None, min_id: int = 0, max_id: int = 0, filter: Any = enums.MessagesFilter.EMPTY, limit: int = 0, from_user: Any = None,
        message_thread_id: Any = None,
    ) -> AsyncIterator[Any]:
        about = self._search(chat_id, query, filter, from_user, message_thread_id, add_offset=offset, offset_id=offset_id, min_date=min_date, max_date=max_date, min_id=min_id, max_id=max_id)
        async for one in self._pages("searchMessages", about, "Message", "messages", limit, following=self._counted("add_offset", offset)):
            yield one

    @both
    async def search_messages_count(self, chat_id: Any, query: str = "", filter: Any = enums.MessagesFilter.EMPTY, from_user: Any = None, message_thread_id: Any = None) -> int:
        return await self._count("searchMessages", **self._search(chat_id, query, filter, from_user, message_thread_id))

    @both
    async def search_global(self, query: str = "", filter: Any = enums.MessagesFilter.EMPTY, channels_only: Any = None, groups_only: Any = None, users_only: Any = None, limit: int = 0) -> AsyncIterator[Any]:
        about = {**self._search(None, query, filter), "channels_only": channels_only, "groups_only": groups_only, "users_only": users_only}
        async for one in self._pages("searchMessages", about, "Message", "messages", limit):
            yield one

    @both
    async def search_global_count(self, query: str = "", filter: Any = enums.MessagesFilter.EMPTY, channels_only: Any = None, groups_only: Any = None, users_only: Any = None) -> int:
        return await self._count("searchMessages", **self._search(None, query, filter), channels_only=channels_only, groups_only=groups_only, users_only=users_only)

    @both
    async def search_posts(self, hashtag: str, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._pages("searchPosts", {"hashtag": hashtag}, "Message", "messages", limit):
            yield one

    @both
    async def search_posts_count(self, hashtag: str) -> int:
        return await self._count("searchPosts", hashtag=hashtag)

    @both
    async def delete_messages(self, chat_id: Any, message_ids: Any, revoke: bool = True, is_scheduled: Any = None) -> int:
        ids, chat = [int(one) for one in listed(message_ids)], await self._id(chat_id)
        if is_scheduled:
            await self.request("deleteScheduledMessages", {"chat_id": chat, "message_ids": ids})
            return len(ids)
        done = 0
        for at in range(0, len(ids), 100):
            part = {"id": ids[at : at + 100]}
            if chat < CHANNEL_BASE:
                answer = await self.request("raw/channels.deleteMessages", {"channel": chat, **part})
            else:
                answer = await self.request("raw/messages.deleteMessages", {**({"revoke": True} if revoke else {}), **part})
            done += answer.get("pts_count", 0)
        return done

    @both
    async def delete_chat_history(self, chat_id: Any, max_id: int = 0, revoke: Any = None, just_clear: Any = None, min_date: Any = None, max_date: Any = None) -> int:
        chat = await self._id(chat_id)
        about = {"max_id": max_id, **({"for_everyone" if chat < CHANNEL_BASE else "revoke": True} if revoke else {})}
        if chat < CHANNEL_BASE:
            answer = await self.request("raw/channels.deleteHistory", {"channel": chat, **about})
            return next((len(one.get("messages", [])) for one in answer.get("updates", [])), 0)
        dates = {name: value for name, value in (("min_date", min_date), ("max_date", max_date)) if value}
        answer = await self.request("raw/messages.deleteHistory", calls.written(self, {"peer": chat, **about, **({"just_clear": True} if just_clear else {}), **dates}, calls.Writer(self)))
        return answer.get("pts_count", 0)

    @both
    async def delete_direct_messages_chat_topic_history(self, chat_id: Any, topic_id: Any = None, max_id: int = 0, min_date: Any = None, max_date: Any = None) -> int:
        await self.run_method("deleteDirectMessagesTopicHistory", {"chat_id": chat_id, "topic_id": topic_id, "max_id": max_id or None, "min_date": min_date, "max_date": max_date})
        return 0

    @both
    async def set_direct_messages_chat_topic_is_marked_as_unread(self, chat_id: Any, topic_id: int, is_marked_as_unread: bool = True) -> int:
        return int(await self.run_method("markDirectMessagesTopicUnread", {"chat_id": chat_id, "topic_id": topic_id, "is_unread": is_marked_as_unread}, "bool"))

    @both
    async def copy_message(
        self, chat_id: Any, from_chat_id: Any, message_id: int, caption: Any = None, parse_mode: Any = None, caption_entities: Any = None, disable_notification: Any = None, message_thread_id: Any = None, reply_parameters: Any = None,
        schedule_date: Any = None, protect_content: Any = None, has_spoiler: Any = None, show_caption_above_media: Any = None, business_connection_id: Any = None, allow_paid_broadcast: Any = None, paid_message_star_count: Any = None,
        reply_markup: Any = object, reply_to_chat_id: Any = None, reply_to_message_id: Any = None, quote_text: Any = None, quote_entities: Any = None, _known: Any = None,
    ) -> Any:
        given = dict(locals())
        del given["_known"]
        if reply_markup is object:
            del given["reply_markup"]
            if self._is_bot:
                known = _known or await self.get_messages(from_chat_id, message_id)
                given["reply_markup"] = known.reply_markup if isinstance(known.reply_markup, types.InlineKeyboardMarkup) else None
        return await self.run_method("copyMessage", {**given, "return_messages": True}, "Message")

    @both
    async def get_media_group(self, chat_id: Any, message_id: int) -> Any:
        if message_id <= 0:
            raise ValueError("Passed message_id is negative or equal to zero.")
        found = await self.run_method("getMediaGroup", {"chat_id": chat_id, "message_id": message_id}, "[Message]")
        if not found or not found[0].media_group_id:
            raise ValueError("The message doesn't belong to a media group")
        return found

    @both
    async def copy_media_group(
        self, chat_id: Any, from_chat_id: Any, message_id: int, captions: Any = None, has_spoilers: Any = None, disable_notification: Any = None, message_thread_id: Any = None, schedule_date: Any = None, protect_content: Any = None,
        show_caption_above_media: Any = None, allow_paid_broadcast: Any = None, paid_message_star_count: Any = None, reply_parameters: Any = None, reply_to_message_id: Any = None, reply_to_chat_id: Any = None, reply_to_story_id: Any = None,
        quote_text: Any = None, parse_mode: Any = None, quote_entities: Any = None, quote_offset: Any = None,
    ) -> Any:
        given = dict(locals())
        if captions is None and has_spoilers is None:
            for name in ("captions", "has_spoilers", "show_caption_above_media", "parse_mode"):
                del given[name]
            return await self.run_method("copyMediaGroup", {**given, "return_messages": True}, "[Message]")
        media = []
        for at, one in enumerate(await self.get_media_group(from_chat_id, message_id)):
            caption = captions[at] if isinstance(captions, list) and at < len(captions) else captions if isinstance(captions, str) and at == 0 else "" if captions is not None and not isinstance(captions, list) else one.caption
            spoiler = has_spoilers[at] if isinstance(has_spoilers, list) and at < len(has_spoilers) else has_spoilers
            kind = next(name for name in ("photo", "video", "audio", "document", "live_photo") if getattr(one, name, None))
            made = getattr(types, "InputMedia" + "".join(word.title() for word in kind.split("_")))(getattr(one, kind).file_id, caption=str(caption or ""), parse_mode=parse_mode)
            if caption is one.caption:
                made.caption_entities, made.parse_mode = one.caption_entities, enums.ParseMode.DISABLED
            if "has_spoiler" in made._fields:
                made.has_spoiler = spoiler
            media.append(made)
        for name in ("from_chat_id", "message_id", "captions", "has_spoilers"):
            del given[name]
        return await self.run_method("sendMediaGroup", {**given, "media": media}, "[Message]")

    @both
    async def forward_messages(
        self, chat_id: Any, from_chat_id: Any, message_ids: Any, message_thread_id: Any = None, disable_notification: Any = None, schedule_date: Any = None, repeat_period: Any = None, hide_sender_name: Any = None, hide_captions: Any = None,
        protect_content: Any = None, allow_paid_broadcast: Any = None, video_start_timestamp: Any = None, reply_parameters: Any = None, paid_message_star_count: Any = None,
    ) -> Any:
        given = dict(locals())
        hidden = given.pop("hide_sender_name")
        given["remove_caption"] = given.pop("hide_captions") or None
        found = await self.run_method("copyMessages" if hidden else "forwardMessages", {**given, "message_ids": listed(message_ids), "return_messages": True}, "[Message]", names={"video_start_timestamp": "video_start_timestamp"})
        return found if not is_one(message_ids) else found[0] if found else None

    @both
    async def forward_media_group(
        self, chat_id: Any, from_chat_id: Any, message_id: int, message_thread_id: Any = None, disable_notification: Any = None, schedule_date: Any = None, hide_sender_name: Any = None, hide_captions: Any = None, protect_content: Any = None,
        allow_paid_broadcast: Any = None, reply_parameters: Any = None, paid_message_star_count: Any = None,
    ) -> Any:
        given = dict(locals())
        hidden = given.pop("hide_sender_name")
        given["remove_caption"] = given.pop("hide_captions") or None
        return await self.run_method("copyMediaGroup" if hidden else "forwardMediaGroup", {**given, "return_messages": True}, "[Message]")

    @both
    async def send_cached_media(
        self, chat_id: Any, file_id: str, caption: str = "", parse_mode: Any = None, caption_entities: Any = None, disable_notification: Any = None, message_thread_id: Any = None, direct_messages_topic_id: Any = None, reply_parameters: Any = None,
        schedule_date: Any = None, protect_content: Any = None, has_spoiler: Any = None, effect_id: Any = None, show_caption_above_media: Any = None, business_connection_id: Any = None, allow_paid_broadcast: Any = None,
        paid_message_star_count: Any = None, suggested_post_parameters: Any = None, reply_markup: Any = None, reply_to_message_id: Any = None, reply_to_chat_id: Any = None, reply_to_story_id: Any = None, quote_text: Any = None,
        quote_offset: Any = None, quote_entities: Any = None,
    ) -> Any:
        return await self.run_method("sendCachedMedia", dict(locals()), "Message")

    @both
    async def send_web_page(
        self, chat_id: Any, text: str = "", url: Any = None, prefer_large_media: Any = None, prefer_small_media: Any = None, parse_mode: Any = None, entities: Any = None, link_preview_options: Any = None, disable_notification: Any = None,
        message_thread_id: Any = None, direct_messages_topic_id: Any = None, effect_id: Any = None, show_caption_above_media: Any = None, reply_parameters: Any = None, schedule_date: Any = None, repeat_period: Any = None, protect_content: Any = None,
        business_connection_id: Any = None, allow_paid_broadcast: Any = None, paid_message_star_count: Any = None, reply_markup: Any = None, reply_to_message_id: Any = None, reply_to_chat_id: Any = None, reply_to_story_id: Any = None,
        quote_text: Any = None, quote_entities: Any = None, quote_offset: Any = None,
    ) -> Any:
        given = dict(locals())
        about = {name: given.pop(name) for name in ("url", "prefer_large_media", "prefer_small_media", "show_caption_above_media")}
        if any(value is not None for value in about.values()):
            given["link_preview_options"] = types.LinkPreviewOptions(url=url, prefer_large_media=prefer_large_media, prefer_small_media=prefer_small_media, show_above_text=show_caption_above_media)
        del given["self"]
        return await self.send_message(**given)

    @both
    async def send_poll(
        self, chat_id: Any, question: Any, options: Any, description: Any = None, description_media: Any = None, message_thread_id: Any = None, business_connection_id: Any = None, is_anonymous: Any = True, type: Any = enums.PollType.REGULAR,
        allows_multiple_answers: Any = None, allows_revoting: Any = None, members_only: Any = None, country_codes: Any = None, shuffle_options: Any = None, allow_adding_options: Any = None, hide_results_until_closes: Any = None,
        correct_option_ids: Any = None, explanation: Any = None, explanation_media: Any = None, open_period: Any = None, close_date: Any = None, is_closed: Any = None, disable_notification: Any = None, protect_content: Any = None,
        allow_paid_broadcast: Any = None, effect_id: Any = None, reply_parameters: Any = None, schedule_date: Any = None, repeat_period: Any = None, paid_message_star_count: Any = None, reply_markup: Any = None,
    ) -> Any:
        given = dict(locals())
        writer = calls.Writer(self)

        def worded(name: str, value: Any, about: Dict[str, Any]) -> None:
            text = value if isinstance(value, str) else value.text
            entities = None if isinstance(value, str) else value.entities
            if entities:
                about[name], about[name + "_entities"] = text, entities
            else:
                about[name], found = writer.words(text, None if isinstance(value, str) else value.parse_mode)
                about[name + "_entities"] = found or None

        for name in ("question", "description", "explanation"):
            if given[name] is not None:
                worded(name, given[name], given)
        given["options"] = []
        for option in options:
            about: Dict[str, Any] = {}
            worded("text", option if isinstance(option, (str, types.FormattedText)) else option.text, about)
            if getattr(option, "media", None) is not None and not isinstance(option, str):
                about["media"] = option.media
            given["options"].append({key: value for key, value in about.items() if value is not None})
        return await self.run_method("sendPoll", {**given, "is_anonymous": bool(is_anonymous)}, "Message")

    @both
    async def vote_poll(self, chat_id: Any, message_id: int, options: Any) -> Any:
        return await self.run_method("votePoll", {"chat_id": chat_id, "message_id": message_id, "option_ids": listed(options)}, "Poll")

    @both
    async def retract_vote(self, chat_id: Any, message_id: int) -> Any:
        return await self.run_method("votePoll", {"chat_id": chat_id, "message_id": message_id, "option_ids": []}, "Poll")

    @both
    async def delete_poll_option(self, chat_id: Any, message_id: int, option: str) -> Any:
        return await self.run_method("deletePollOption", {"chat_id": chat_id, "message_id": message_id, "option_id": str(option).encode()}, "bool")

    @both
    async def answer_pre_checkout_query(self, pre_checkout_query_id: str, ok: Any = None, error_message: Any = None) -> bool:
        return await self.run_method("answerPreCheckoutQuery", {"pre_checkout_query_id": pre_checkout_query_id, "ok": bool(ok) if ok is not None else error_message is None, "error_message": error_message}, "bool")

    @both
    async def start_bot(self, chat_id: Any, param: str = "") -> Any:
        if not param:
            return await self.send_message(chat_id, "/start")
        return await self.run_method("startBot", {"chat_id": chat_id, "start_parameter": param}, "Message")

    @both
    async def send_reaction(self, chat_id: Any, message_id: Any = None, emoji: Any = None, story_id: Any = None, big: bool = False, business_connection_id: Any = None) -> bool:
        given = [] if emoji is None or emoji == "" else listed(emoji)
        reaction = [{"type": "custom_emoji", "custom_emoji_id": str(one)} if isinstance(one, int) or str(one).isdecimal() else {"type": "emoji", "emoji": str(one)} for one in given]
        if story_id:
            return await self.run_method("setStoryReaction", {"chat_id": chat_id, "story_id": story_id, "reaction": reaction}, "bool")
        return await self.run_method("setMessageReaction", {"chat_id": chat_id, "message_id": message_id, "reaction": reaction, "is_big": big or None, "business_connection_id": business_connection_id}, "bool")

    @both
    async def send_paid_reaction(self, chat_id: Any, message_id: int, amount: int, privacy: Any = None, send_as: Any = None) -> bool:
        given = send_as if privacy == enums.PaidReactionPrivacy.CHAT else privacy
        return await self.run_method("sendPaidReaction", {"chat_id": chat_id, "message_id": message_id, "star_count": amount, "privacy": given}, "bool")

    @both
    async def send_screenshot_notification(self, chat_id: Any, reply_parameters: Any = None) -> Any:
        return await self.run_method("sendScreenshotNotification", {"chat_id": chat_id, "message_id": getattr(reply_parameters, "message_id", None)}, "Message")

    @both
    async def view_messages(self, chat_id: Any, message_id: Any) -> bool:
        await self.run_method("viewMessages", {"chat_id": chat_id, "message_ids": listed(message_id)})
        return True

    @staticmethod
    def _text(text: Any) -> Dict[str, Any]:
        return {"text": text, "parse_mode": None} if isinstance(text, str) else {"text": text.text, "entities": text.entities, "parse_mode": text.parse_mode}

    @both
    async def compose_text_with_ai(self, text: Any, translate_to_language_code: Any = None, style_name: Any = None, add_emojis: Any = None) -> Any:
        return await self.run_method("composeText", {**self._text(text), "translate_to_language_code": translate_to_language_code or self.lang_code, "style": style_name, "add_emojis": add_emojis}, "FormattedText")

    @both
    async def fix_text_with_ai(self, text: Any) -> Any:
        return await self.run_method("fixText", self._text(text), "FormattedText")

    @both
    async def summarize_message(self, chat_id: Any, message_id: int, translate_to_language_code: Any = None, tone: Any = None) -> Any:
        return await self.run_method("summarizeMessage", {"chat_id": chat_id, "message_id": message_id, "to_language_code": translate_to_language_code or self.lang_code, "tone": tone}, "FormattedText")

    @both
    async def translate_text(self, text: Any, to_language_code: Any = None, tone: Any = None) -> Any:
        given = self._text(text)
        return await self.run_method("translateText", {**given, "to_language_code": to_language_code or self.lang_code, "tone": tone}, "FormattedText")

    @both
    async def translate_message_text(self, chat_id: Any, message_id: Any, to_language_code: Any = None, tone: Any = None) -> Any:
        found = await self.run_method("translateText", {"chat_id": chat_id, "message_ids": listed(message_id), "to_language_code": to_language_code or self.lang_code, "tone": tone}, "[FormattedText]", "texts")
        return found[0] if is_one(message_id) and found else found

    async def _page(self, about: Dict[str, Any], platform: Any) -> str:
        return (await self.run_method("getWebAppUrl", {**about, "platform": platform or self.client_platform}))["url"]

    @both
    async def open_web_app(self, chat_id: Any, bot_user_id: Any, url: Any = None, message_thread_id: Any = None, direct_messages_topic_id: Any = None, reply_parameters: Any = None, platform: Any = None) -> str:
        about = {"chat_id": chat_id, "url": url, "message_thread_id": message_thread_id, "direct_messages_topic_id": direct_messages_topic_id, "reply_parameters": reply_parameters}
        return await self._page({**about, "bot": bot_user_id, "from_menu": True if url is None else None}, platform)

    @both
    async def get_web_app_url(self, bot_user_id: Any, url: Any = None, platform: Any = None) -> str:
        return await self._page({"bot": bot_user_id, "url": url, "is_simple": True, "from_menu": True if url is None else None}, platform)

    @both
    async def get_main_web_app(self, chat_id: Any, bot_user_id: Any, start_parameter: str = "", platform: Any = None) -> str:
        return await self._page({"chat_id": chat_id, "bot": bot_user_id, "start_parameter": start_parameter}, platform)

    @both
    async def get_web_app_link_url(self, chat_id: Any, bot_user_id: Any, web_app_short_name: str, start_parameter: str = "", allow_write_access: bool = False, platform: Any = None) -> str:
        return await self._page({"chat_id": chat_id, "bot": bot_user_id, "name": web_app_short_name, "start_parameter": start_parameter or None, "allow_write_access": allow_write_access or None}, platform)

    @both
    async def get_inline_bot_results(self, bot: Any, query: str = "", offset: str = "", latitude: Any = None, longitude: Any = None) -> Any:
        about: Dict[str, Any] = {"bot": await self._id(bot), "peer": {"_": "inputPeerSelf"}, "query": query, "offset": offset}
        if latitude is not None and longitude is not None:
            about["geo_point"] = {"_": "inputGeoPoint", "lat": latitude, "long": longitude}
        try:
            return raw.read(await self.request("raw/messages.getInlineBotResults", about))
        except errors.BotResponseTimeout:
            raise TimeoutError("The inline bot didn't answer in time") from None

    @both
    async def request_callback_answer(self, chat_id: Any, message_id: int, callback_data: Any, password: Any = None, timeout: int = 10) -> Any:
        data = callback_data if isinstance(callback_data, bytes) else str(callback_data).encode()
        query = raw.functions.messages.GetBotCallbackAnswer(peer=await self.resolve_peer(chat_id), msg_id=message_id, data=data)
        if password is None:
            return await self.invoke(query, timeout=timeout)
        found = await self.request("clickButton", {"chat_id": await self._id(chat_id), "message_id": message_id, "callback_data_base64": raw.written(data), "password": password})
        return raw.types.messages.BotCallbackAnswer(cache_time=0, alert=found.get("show_alert"), message=found.get("text"), url=found.get("url"))

    @both
    async def set_game_score(self, user_id: Any, score: int, force: Any = None, disable_edit_message: Any = None, chat_id: Any = None, message_id: Any = None, inline_message_id: Any = None) -> Any:
        given = dict(locals())
        answer = await self.run_method("setGameScore", given)
        return answer if isinstance(answer, bool) else types.Message._of(answer, self)

    @both
    async def pin_chat_message(self, chat_id: Any, message_id: int, disable_notification: bool = False, both_sides: bool = False, business_connection_id: Any = None) -> Any:
        only_me = True if not both_sides and not self._is_bot and await self._id(chat_id) > 0 else None
        return await self.run_method("pinChatMessage", {"chat_id": chat_id, "message_id": message_id, "disable_notification": disable_notification or None, "only_for_me": only_me, "business_connection_id": business_connection_id, "return_message": True}, "Message")

    @both
    async def get_chat_members(self, chat_id: Any, query: str = "", limit: int = 0, filter: Any = enums.ChatMembersFilter.SEARCH) -> AsyncIterator[Any]:
        async for one in self._pages("getChatMembers", {"chat_id": chat_id, "query": query or None, "filter": filter}, "ChatMember", "members", limit, 200, self._counted()):
            yield one

    def _until(self, value: Any) -> Any:
        return None if value is None or isinstance(value, datetime) and value.timestamp() <= 0 else value

    @both
    async def ban_chat_member(self, chat_id: Any, user_id: Any, until_date: Any = None, revoke_messages: Any = None, revoke_reactions: Any = None) -> Any:
        chat, user = await self._id(chat_id), await self._id(user_id)
        await self.run_method("banChatMember" if user > 0 else "banChatSenderChat", {"chat_id": chat, "user_id" if user > 0 else "sender_chat_id": user, "until_date": self._until(until_date), "revoke_messages": revoke_messages})
        if revoke_reactions:
            await self.run_method("deleteAllMessageReactions", {"chat_id": chat, "actor_chat_id": user})
        return True

    @both
    async def restrict_chat_member(self, chat_id: Any, user_id: Any, permissions: Any, until_date: Any = None) -> Any:
        about = {"chat_id": await self._id(chat_id), "user_id": user_id, "permissions": self._permissions(permissions), "use_independent_chat_permissions": True, "until_date": self._until(until_date)}
        await self.run_method("restrictChatMember", about)
        return await self.get_chat(about["chat_id"], force_full=False)

    def _permissions(self, given: Any) -> Dict[str, Any]:
        names = given._fields if given is not None else {}
        out = {name: getattr(given, name) for name in names if getattr(given, name) is not None}
        if out.pop("can_send_media_messages", None):
            for name in ALL_PERMISSIONS.split()[1:7]:
                out.setdefault(name, True)
        return {**{name: False for name in ALL_PERMISSIONS.split()}, **out}

    @both
    async def set_chat_permissions(self, chat_id: Any, permissions: Any = None) -> Any:
        await self.run_method("setChatPermissions", {"chat_id": chat_id, "permissions": self._permissions(permissions), "use_independent_chat_permissions": True})
        return await self.get_chat(chat_id, force_full=False)

    @both
    async def promote_chat_member(self, chat_id: Any, user_id: Any, privileges: Any = None) -> bool:
        given = {name: getattr(privileges, name) for name in privileges._fields} if privileges is not None else {"can_manage_chat": True}
        return await self.run_method("promoteChatMember", {"chat_id": chat_id, "user_id": user_id, **given}, "bool")

    @both
    async def join_chat(self, chat_id: Any) -> Any:
        link = INVITE_LINK.fullmatch(str(chat_id))
        answer = await self.run_method("joinChat", {"invite_link": chat_id} if link else {"chat_id": chat_id})
        if answer["status"] == "requested":
            return types.ChatJoinResultRequestSent()
        kind = types.ChatJoinResultSuccess if answer["status"] == "joined" else types.ChatJoinResultGuardBotApprovalRequired
        return kind._of(answer, self)

    @both
    async def leave_chat(self, chat_id: Any, delete: bool = False) -> Any:
        await self.run_method("leaveChat", {"chat_id": chat_id})
        if delete and CHANNEL_BASE < await self._id(chat_id) < 0:
            await self.run_method("deleteChatHistory", {"chat_id": chat_id})
        return True

    @both
    async def archive_chats(self, chat_ids: Any) -> bool:
        for one in listed(chat_ids):
            await self.run_method("archiveChat", {"chat_id": one})
        return True

    @both
    async def unarchive_chats(self, chat_ids: Any) -> bool:
        for one in listed(chat_ids):
            await self.run_method("unarchiveChat", {"chat_id": one})
        return True

    @both
    async def get_dialogs(self, limit: int = 0, exclude_pinned: Any = None, from_archive: Any = None) -> AsyncIterator[Any]:
        left = abs(limit) or FAR_FUTURE
        async for one in self._pages("getChats", {"archived": True if from_archive else None, "exclude_pinned": True if exclude_pinned else None}, "Dialog", "chats"):
            if exclude_pinned and one.is_pinned:
                continue
            yield one
            left -= 1
            if not left:
                return

    @both
    async def get_dialogs_count(self, pinned_only: bool = False, from_archive: Any = None) -> int:
        folder = 1 if from_archive else 0
        if pinned_only:
            return len((await self.request("raw/messages.getPinnedDialogs", {"folder_id": folder}))["dialogs"])
        return await self._count("getChats", archived=True if from_archive else None)

    @both
    async def get_forum_topics(self, chat_id: Any, limit: int = 0) -> AsyncIterator[Any]:
        def following(_: Any, items: Listing[Any]) -> Any:
            last = (items or [{}])[-1].get("last_message")
            return last and {"offset_date": last["date"], "offset_id": last["message_id"], "offset_topic": items[-1]["message_thread_id"]}

        async for one in self._pages("getForumTopics", {"chat_id": chat_id}, "ForumTopic", "topics", limit, following=following):
            yield one

    @both
    async def get_forum_topics_by_id(self, chat_id: Any, topic_ids: Any) -> Any:
        found = await self.run_method("getForumTopicsById", {"chat_id": chat_id, "message_thread_ids": listed(topic_ids)}, "[ForumTopic]", "topics")
        return (found[0] if found else None) if is_one(topic_ids) else found

    @both
    async def get_direct_messages_topics(self, chat_id: Any, limit: int = 0, exclude_pinned: Any = None) -> AsyncIterator[Any]:
        def following(_: Any, items: Listing[Any]) -> Any:
            last = (items or [{}])[-1].get("last_message")
            return last and {"offset_date": last["date"], "offset_message_id": last["message_id"], "offset_topic_id": items[-1]["topic_id"], "exclude_pinned": True}

        async for one in self._pages("getDirectMessagesTopics", {"chat_id": chat_id, "exclude_pinned": exclude_pinned}, "DirectMessagesTopic", "topics", limit, following=following):
            yield one

    @both
    async def get_direct_messages_topics_by_id(self, chat_id: Any, topic_ids: Any) -> Any:
        found = await self.run_method("getDirectMessagesTopicsById", {"chat_id": chat_id, "topic_ids": listed(topic_ids)}, "[DirectMessagesTopic]", "topics")
        return (found[0] if found else None) if is_one(topic_ids) else found

    @both
    async def get_top_chats(self, category: Any, limit: int = 0) -> AsyncIterator[Any]:
        name, at, left = str(getattr(category, "value", category)), 0, abs(limit) or FAR_FUTURE
        while left > 0:
            found = await self.run_method("getTopChats", {"filter": TOP_CHATS.get(name, name), "offset": at, "limit": min(100, left)}, "[Chat]")
            for one in found:
                yield one
            at, left = at + len(found), left - len(found)
            if len(found) < 100:
                return

    @both
    async def get_chat_event_log(self, chat_id: Any, query: str = "", offset_id: int = 0, limit: int = 0, filters: Any = None, user_ids: Any = None) -> AsyncIterator[Any]:
        kinds = [name for name in filters._fields if getattr(filters, name)] if filters is not None else None
        about = {"chat_id": chat_id, "query": query or None, "offset": offset_id or None, "event_types": self._event_kinds(kinds) if kinds else None, "user_ids": user_ids and [await self._id(one) for one in listed(user_ids)]}
        async for one in self._pages("getChatEventLog", about, "ChatEvent", "events", limit):
            yield one

    @staticmethod
    def _event_kinds(names: Listing[str]) -> Listing[str]:
        words = {
            "message_edits": ("edit",), "message_deletions": ("delete",), "message_pins": ("pin",), "member_joins": ("join",), "member_leaves": ("leave",), "member_invites": ("invite",), "member_promotions": ("promote", "demote"),
            "member_restrictions": ("ban", "unban", "restrict", "unrestrict"), "member_tag_changes": ("tag",), "info_changes": ("info",), "setting_changes": ("settings",), "invite_link_changes": ("invite_link",),
            "video_chat_changes": ("video_chat",), "forum_changes": ("topic",), "subscription_extensions": ("subscription",),
        }
        return sorted({word for name in names for word in words.get(name, ())})

    @both
    async def set_chat_photo(self, chat_id: Any, photo: Any = None, video: Any = None, video_start_ts: Any = None) -> Any:
        return await self.run_method("setChatPhoto", {"chat_id": chat_id, "photo": photo, "animation": video, "main_frame_timestamp": video_start_ts, "return_message": True}, "Message")

    @both
    async def update_chat_notifications(self, chat_id: Any, mute: Any = None, mute_until: Any = None, stories_muted: Any = None, stories_hide_sender: Any = None, show_previews: Any = None) -> bool:
        until = mute_until or (FAR_FUTURE if mute else 0)
        about = {"mute_until": until, "silent": mute, "stories_muted": stories_muted, "stories_hide_sender": stories_hide_sender, "show_previews": show_previews}
        settings = {"_": "inputPeerNotifySettings", **calls.written(self, about, calls.Writer(self))}
        return bool(await self.request("raw/account.updateNotifySettings", {"peer": {"_": "inputNotifyPeer", "peer": await self._id(chat_id)}, "settings": settings}))

    @both
    async def reorder_active_usernames(self, chat_id: Any, usernames: Any) -> bool:
        if await self._id(chat_id) == self.account:
            return await self.run_method("setMyUsernamesOrder", {"usernames": list(usernames)}, "bool")
        return await self.run_method("setChatUsernamesOrder", {"chat_id": chat_id, "usernames": list(usernames)}, "bool")

    async def _mine(self, chat_id: Any, mine: str, other: str, **params: Any) -> bool:
        chat = await self._id(chat_id)
        return await self.run_method(mine if chat == self.account else other, params if chat == self.account else {"chat_id": chat, **params}, "bool")

    @both
    async def set_chat_accent_color(self, chat_id: Any, accent_color_id: Any = None, background_custom_emoji_id: Any = None) -> bool:
        return await self._mine(chat_id, "setMyAccentColor", "setChatAccentColor", accent_color_id=accent_color_id, background_custom_emoji_id=background_custom_emoji_id)

    @both
    async def set_chat_profile_accent_color(self, chat_id: Any, profile_accent_color_id: Any = None, profile_background_custom_emoji_id: Any = None) -> bool:
        return await self._mine(chat_id, "setMyProfileAccentColor", "setChatProfileAccentColor", accent_color_id=profile_accent_color_id, background_custom_emoji_id=profile_background_custom_emoji_id)

    @both
    async def set_upgraded_gift_colors(self, upgraded_gift_colors_id: Any) -> bool:
        return await self.run_method("setMyAccentColor", {"collectible_id": str(upgraded_gift_colors_id)}, "bool")

    @both
    async def set_main_profile_tab(self, chat_id: Any, main_profile_tab: Any) -> bool:
        return await self._mine(chat_id, "setMyMainProfileTab", "setChatMainProfileTab", main_profile_tab=main_profile_tab)

    @both
    async def set_emoji_status(self, chat_id: Any = None, emoji_status: Any = None) -> bool:
        chat = self.account if chat_id is None else await self._id(chat_id)
        if emoji_status is not None and emoji_status.gift_id:
            status: Dict[str, Any] = {"_": "inputEmojiStatusCollectible", "collectible_id": str(emoji_status.gift_id)}
        elif emoji_status is not None:
            status = {"_": "emojiStatus", "document_id": str(emoji_status.custom_emoji_id)}
        else:
            status = {"_": "emojiStatusEmpty"}
        if emoji_status is not None and emoji_status.until_date:
            status["until"] = calls.Writer(self).value(emoji_status.until_date)
        await self.request("raw/account.updateEmojiStatus" if chat == self.account else "raw/channels.updateEmojiStatus", {"emoji_status": status, **({} if chat == self.account else {"channel": chat})})
        return True

    @both
    async def get_contacts_count(self) -> int:
        return len((await self.request("raw/contacts.getContactIDs", {"hash": "0"})))

    @both
    async def import_contacts(self, contacts: Any) -> Any:
        given = [raw.written(one) if isinstance(one, raw.TLObject) else {"_": "inputPhoneContact", "client_id": str(at), "phone": one.phone, "first_name": one.first_name, "last_name": one.last_name or ""} for at, one in enumerate(contacts)]
        return raw.read(await self.request("raw/contacts.importContacts", {"contacts": given}))

    @both
    async def delete_contacts(self, user_ids: Any) -> Any:
        ids = [await self._id(one) for one in listed(user_ids)]
        await self.request("deleteContacts", {"user_ids": ids})
        return await self.get_users(ids[0] if is_one(user_ids) else ids)

    def _note(self, note: Any) -> Dict[str, Any]:
        if note is None:
            return {}
        entities = None if isinstance(note, str) else note.entities
        text, found = (note.text, entities) if entities else calls.Writer(self).words(note if isinstance(note, str) else note.text, None if isinstance(note, str) else note.parse_mode)
        return {"note": text, "note_entities": found or None}

    @both
    async def add_contact(self, user_id: Any, first_name: str, last_name: str = "", phone_number: str = "", share_phone_number: bool = False, note: Any = None) -> Any:
        about = {"user_id": user_id, "first_name": first_name, "last_name": last_name or None, "phone_number": phone_number or None, "share_phone_number": share_phone_number or None}
        return await self.run_method("addContact", {**about, **self._note(note)}, "User")

    @both
    async def set_contact_note(self, user_id: Any, note: Any = None) -> bool:
        return await self.run_method("setContactNote", {"user_id": user_id, **self._note(note)}, "bool")

    async def _bot_info(self, field: str, language_code: str, bot: Any, value: Any = None) -> Any:
        about = {"lang_code": language_code, **({"bot": await self._id(bot)} if bot else {})}
        if value is None:
            return (await self.request("raw/bots.getBotInfo", about)).get(field, "")
        return bool(await self.request("raw/bots.setBotInfo", {**about, field: str(value)}))

    @both
    async def get_bot_name(self, language_code: str = "", for_my_bot: Any = None) -> str:
        return await self._bot_info("name", language_code, for_my_bot)

    @both
    async def set_bot_name(self, name: str, language_code: str = "", for_my_bot: Any = None) -> bool:
        return await self._bot_info("name", language_code, for_my_bot, name)

    @both
    async def get_bot_info_description(self, language_code: str = "", for_my_bot: Any = None) -> str:
        return await self._bot_info("description", language_code, for_my_bot)

    @both
    async def set_bot_info_description(self, description: str, language_code: str = "", for_my_bot: Any = None) -> bool:
        return await self._bot_info("description", language_code, for_my_bot, description)

    @both
    async def get_bot_info_short_description(self, language_code: str = "", for_my_bot: Any = None) -> str:
        return await self._bot_info("about", language_code, for_my_bot)

    @both
    async def set_bot_info_short_description(self, short_description: str, language_code: str = "", for_my_bot: Any = None) -> bool:
        return await self._bot_info("about", language_code, for_my_bot, short_description)

    @both
    async def get_blocked_message_senders(self, block_list: Any = enums.BlockList.MAIN, offset: int = 0, limit: int = 0) -> AsyncIterator[Any]:
        about = {"offset": offset, "my_stories_only": True if block_list == enums.BlockList.STORIES else None}
        async for one in self._pages("getBlockedUsers", about, "BlockedUser", "blocked", limit, following=self._counted("offset", offset)):
            yield types.Chat._of(one._raw.get("user") or one._raw.get("chat"), self)

    @both
    async def get_chat_admin_invite_links(self, chat_id: Any, admin_id: Any, revoked: bool = False, limit: int = 0) -> AsyncIterator[Any]:
        def following(_: Any, items: Listing[Any]) -> Any:
            return items and {"offset_date": items[-1].get("date"), "offset_link": items[-1]["invite_link"]}

        async for one in self._pages("getChatInviteLinks", {"chat_id": chat_id, "user_id": admin_id, "revoked": revoked}, "ChatInviteLink", "invite_links", limit, following=following):
            yield one

    @both
    async def get_chat_admin_invite_links_count(self, chat_id: Any, admin_id: Any, revoked: bool = False) -> int:
        return await self._count("getChatInviteLinks", chat_id=chat_id, user_id=admin_id, revoked=revoked)

    @both
    async def delete_chat_admin_invite_links(self, chat_id: Any, admin_id: Any) -> bool:
        return await self.run_method("deleteRevokedChatInviteLinks", {"chat_id": chat_id, "user_id": admin_id}, "bool")

    async def _joiners(self, method: str, path: str, params: Dict[str, Any], limit: int, pending: bool) -> AsyncIterator[Any]:
        def following(_: Any, items: Listing[Any]) -> Any:
            return items and {"offset_date": items[-1]["date"], "offset_user_id": items[-1]["user"]["id"]}

        async for one in self._pages(method, params, "ChatJoiner", path, limit, following=following):
            one._raw["pending"] = pending
            yield one

    @both
    async def get_chat_invite_link_joiners(self, chat_id: Any, invite_link: str, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._joiners("getChatInviteLinkMembers", "members", {"chat_id": chat_id, "invite_link": invite_link}, limit, False):
            yield one

    @both
    async def get_chat_invite_link_joiners_count(self, chat_id: Any, invite_link: str) -> int:
        return await self._count("getChatInviteLinkMembers", chat_id=chat_id, invite_link=invite_link)

    @both
    async def get_chat_join_requests(self, chat_id: Any, limit: int = 0, query: str = "") -> AsyncIterator[Any]:
        async for one in self._joiners("getChatJoinRequests", "requests", {"chat_id": chat_id, "query": query or None}, limit, True):
            yield one

    @both
    async def get_call_members(self, chat_id: Any, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._pages("getVideoChatMembers", {"chat_id": chat_id}, "GroupCallMember", "members", limit):
            yield one

    @both
    async def get_chat_photos(self, chat_id: Any, limit: int = 0) -> AsyncIterator[Any]:
        chat, left, now_id = await self._id(chat_id), abs(limit) or FAR_FUTURE, None
        if chat > 0:
            at = 0
            while left > 0:
                found = (await self.request("getUserProfilePhotos", {"user_id": chat, "offset": at, "limit": min(100, left)}))["photos"]
                for one in found:
                    yield types.ChatPhoto._of(photo_of(one), self)
                at, left = at + len(found), left - len(found)
                if not found:
                    return
            return
        now_photo = (await self.request("getChat", {"chat_id": chat})).get("photo")
        if now_photo:
            now_id = now_photo["big_file_unique_id"]
            yield types.ChatPhoto._of(now_photo, self)
            left -= 1
        if left <= 0 or self._is_bot:
            return
        async for one in self.search_messages(chat, filter=enums.MessagesFilter.CHAT_PHOTO):
            sizes = (one._raw or {}).get("new_chat_photo")
            if not sizes or sizes[-1]["file_unique_id"] == now_id:
                continue
            yield types.ChatPhoto._of(photo_of(sizes), self)
            left -= 1
            if not left:
                return

    @both
    async def get_chat_photos_count(self, chat_id: Any) -> int:
        chat = await self._id(chat_id)
        if chat > 0:
            return await self._count("getUserProfilePhotos", user_id=chat)
        return await self._count("searchMessages", chat_id=chat, filter="chat_photo")

    @both
    async def get_chat_audios(self, chat_id: Any, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._pages("getUserProfileAudios", {"user_id": chat_id}, "Audio", "audios", limit, following=self._counted()):
            yield one

    @both
    async def get_chat_audios_count(self, chat_id: Any) -> int:
        return await self._count("getUserProfileAudios", user_id=chat_id)

    def _picture(self, photo: Any, video: Any = None) -> Dict[str, Any]:
        if video is not None:
            return {"type": "animated", "animation": video}
        if isinstance(photo, types.InputChatPhotoAnimation):
            return {"type": "animated", "animation": photo.animation, "main_frame_timestamp": photo.main_frame_timestamp}
        if isinstance(photo, types.InputChatPhotoPrevious):
            return {"type": "previous", "photo": photo.chat_photo_file_id}
        return {"type": "static", "photo": photo.photo if isinstance(photo, types.InputChatPhotoStatic) else photo}

    @both
    async def set_profile_photo(self, photo: Any = None, is_public: Any = None, video: Any = None) -> bool:
        return await self.run_method("setMyProfilePhoto", {"photo": self._picture(photo, video), "is_public": is_public}, "bool")

    @both
    async def set_bot_profile_photo(self, bot_user_id: Any, photo: Any = None) -> bool:
        return await self.run_method("setMyProfilePhoto", {"photo": None if photo is None else self._picture(photo), "bot_user_id": bot_user_id}, "bool")

    @both
    async def update_profile(self, first_name: Any = None, last_name: Any = None, bio: Any = None) -> bool:
        given = {name: value for name, value in (("first_name", first_name), ("last_name", last_name), ("about", bio)) if value is not None}
        return bool(await self.request("raw/account.updateProfile", given))

    @both
    async def update_status(self, offline: bool = False) -> bool:
        return await self.run_method("setOnlineStatus", {"online": not offline}, "bool")

    @both
    async def add_to_gifs(self, file_id: str, unsave: bool = False) -> bool:
        return await self.run_method("removeGif" if unsave else "addGif", {"animation": file_id}, "bool")

    def _wanted(self, message: Any) -> Any:
        if isinstance(message, str):
            return "document", message
        if isinstance(message, types.ChatPhoto):
            return ("video", message.animation.animation) if message.animation else ("photo", files.own_id(message, "big_file_id"))
        if isinstance(message, (types.Message, types.Story)):
            home = getattr(message, "story", None) or getattr(message, "reply_to_story", None) or message
            for name in MEDIA_FIELDS:
                found = getattr(home, name, None)
                if found is not None:
                    return name, found
        elif getattr(message, "file_id", None):
            return re.sub(r"(?<=[a-z])(?=[A-Z])", "_", type(message).__name__).lower(), message
        raise ValueError("This message doesn't contain any downloadable media")

    async def _fetched(self, file_id: str, path: str, watch: Optional[Watch] = None) -> None:
        await self.request("downloadFile", {"file_id": file_id, "path": path}, progress=watch)

    async def _parts(self, file_id: str, offset: int = 0, limit: int = 0) -> AsyncIterator[bytes]:
        async def part(at: int, size: int) -> Any:
            return piece_in(await self.request("downloadPart", {"file_id": file_id, "offset": at, "limit": size}))

        try:
            async for one in Pieces(lambda at, size: asyncio.ensure_future(part(at, size)), offset, limit):  # type: ignore[arg-type,return-value]
                yield one
        except errors.RPCError as problem:
            if OLD_PARTS not in str(problem):
                raise
            async for one in self._saved_parts(file_id, offset, limit):
                yield one

    async def _saved_parts(self, file_id: str, offset: int, limit: int) -> AsyncIterator[bytes]:
        with tempfile.TemporaryDirectory(prefix="telegram_userbot_api_") as folder:
            path = os.path.join(folder, "file")
            await self._fetched(file_id, path)
            size = os.path.getsize(path)
            end = min(size, offset + limit) if limit else size
            with open(path, "rb") as file:
                file.seek(offset)
                for at in range(offset, end, PIECE):
                    yield await asyncio.to_thread(file.read, min(PIECE, end - at))

    async def _held(self, file_id: str, name: str, size: int, watch: Optional[Watch]) -> io.BytesIO:
        held = io.BytesIO()
        held.name = name
        async for part in self._parts(file_id):
            held.write(part)
            if watch is not None:
                watch.tell(held.tell(), size)
                if watch.problem is not None:
                    raise watch.problem
        if watch is not None:
            if not size:
                watch.tell(held.tell(), held.tell())
            await watch.end()
            if watch.is_stopped:
                raise StopTransmission
        held.seek(0)
        return held

    def _download_folder(self, wanted: str) -> Path:
        usual = self.DEFAULT_DOWNLOAD_DIR
        if self.download_dir is None:
            return self.workdir / place(wanted or usual)
        return self.download_dir if wanted in ("", usual.rstrip("/")) else self.download_dir / place(wanted)

    async def _download(self, media: Any, kind: str, file_name: str, in_memory: bool, progress: Any, more: Any) -> Any:
        file_id, size = files.own_id(media), getattr(media, "file_size", None) or 0
        known = ntpath.basename(files.own_value(media, "file_name") or "")
        folder, name = os.path.split(str(file_name))
        name = name or (known if known.strip(".") else "")
        if not name:
            ending = mimetypes.guess_extension(getattr(media, "mime_type", None) or "") or FILE_ENDINGS.get(kind, "")
            when = getattr(media, "date", None) or datetime.now()
            name = f"{kind}_{when:%Y-%m-%d_%H-%M-%S}_{random.getrandbits(63)}{ending}"
        watch = Watch.of({"progress": progress, "progress_args": more}, size)
        try:
            if in_memory:
                return await self._held(file_id, name, size, watch)
            where = self._download_folder(folder)
            where.mkdir(parents=True, exist_ok=True)
            path = str((where / name).absolute())
            await self._fetched(file_id, path, watch)
            if watch is not None and watch.is_stopped:
                Path(path).unlink(missing_ok=True)
                return None
            return path
        except StopTransmission:
            return None

    @both
    async def download_media(self, message: Any, file_name: str = "downloads/", in_memory: bool = False, block: bool = True, progress: Any = None, progress_args: Any = ()) -> Any:
        paid = message if isinstance(message, types.PaidMediaInfo) else getattr(message, "paid_media", None) if isinstance(message, types.Message) else None
        if paid is not None:
            found = [await self.download_media(one, file_name, in_memory, block, progress, progress_args) for one in paid.media if hasattr(one, "file_id")]
            return [one for one in found if one] or None
        kind, media = self._wanted(message)
        work = self._download(media, kind, file_name, in_memory, progress, progress_args)
        if block:
            return await work
        self.background(work)
        return None

    @both
    async def stream_media(self, message: Any, limit: int = 0, offset: int = 0) -> AsyncIterator[bytes]:
        _, media = self._wanted(message)
        file_id = files.own_id(media)
        if offset < 0:
            size = getattr(media, "file_size", None) or (await self.request("downloadPart", {"file_id": file_id, "limit": 1})).get("file_size")
            if not size:
                raise ValueError("The size of this file is not known, so it cannot be read from its end.")
            offset = max(-(-size // PIECE) + offset, 0)
        async for part in self._parts(file_id, offset * PIECE, abs(limit) * PIECE):
            yield part

    @both
    async def save_file(self, path: Any, file_id: Any = None, file_part: int = 0, progress: Any = None, progress_args: Any = ()) -> Any:
        if path is None:
            return None
        writer = calls.Writer(self)
        try:
            answer = await self.request("uploadFile", {"file": await asyncio.to_thread(writer.file, path)}, progress=Watch.of({"progress": progress, "progress_args": progress_args}))
        finally:
            writer.clean()
        return raw.read(answer["input_file"])

    @both
    async def export_session_string(self, remove: bool = False) -> str:
        text = await self.request("exportSessionString", {"remove": remove})
        if remove:
            await self._left()
        return text

    async def _step(self, about: Dict[str, Any]) -> Any:
        answer = await self._login(about)
        if answer["state"] == "password":
            self._hint = answer.get("hint") or ""
            self._open = answer["login"]
            raise errors.SessionPasswordNeeded("auth.signIn")
        if answer["state"] == "ready":
            user = await self._entered(answer)
            self.me = await self.get_me()
            return self.me or user
        return self._sent(answer)

    def _sent(self, answer: Dict[str, Any]) -> Any:
        self._open = answer["login"]
        known = lambda kinds, name: next((one.value for one in kinds if one.value.replace("_", "") == name), name)
        about = {"type": known(enums.SentCodeType, answer.get("sent_by")), "phone_code_hash": answer["login"], "next_type": known(enums.NextCodeType, answer.get("resend_by")), "timeout": answer.get("resend_after")}
        return types.SentCode._of({name: value for name, value in about.items() if value is not None}, self)

    @both
    async def send_code(self, phone_number: str, settings: Any = None, type: Any = enums.PhoneNumberCodeType.AUTHENTICATION, *_: Any, **__: Any) -> Any:
        return await self._step({"phone_number": str(phone_number)})

    @both
    async def resend_code(self, phone_number: str, phone_code_hash: str) -> Any:
        return await self._step({"login": phone_code_hash, "resend": True})

    @both
    async def sign_in(self, phone_number: str, phone_code_hash: str, phone_code: str) -> Any:
        return await self._step({"login": phone_code_hash, "code": str(phone_code)})

    @both
    async def sign_in_bot(self, bot_token: str) -> Any:
        self.bot_token = bot_token
        return await self._step({"bot_token": bot_token})

    @both
    async def check_password(self, password: str) -> Any:
        return await self._step({"login": self._open, "password": password})

    @both
    async def get_password_hint(self) -> Any:
        if self.account is None:
            return getattr(self, "_hint", None)
        return (await self.request("getMyPasswordState")).get("hint")

    @both
    async def send_recovery_code(self) -> str:
        return (await self.request("raw/auth.requestPasswordRecovery"))["email_pattern"]

    @both
    async def recover_password(self, recovery_code: str) -> Any:
        await self.request("raw/auth.recoverPassword", {"code": recovery_code})
        return await self.get_me()

    @both
    async def accept_terms_of_service(self, terms_of_service_id: Any) -> bool:
        return bool(await self.request("raw/help.acceptTermsOfService", {"id": {"_": "dataJSON", "data": str(getattr(terms_of_service_id, "data", terms_of_service_id))}}))

    @both
    async def send_phone_number_code(self, phone_number: str, settings: Any = None, type: Any = enums.PhoneNumberCodeType.AUTHENTICATION, *_: Any, **__: Any) -> Any:
        if type not in WAYS:
            return await self.send_code(phone_number)
        return self._code(await self.request("raw/account." + WAYS[type], {"phone_number": digits(phone_number), "settings": {"_": "codeSettings"}}))

    @both
    async def resend_phone_number_code(self, phone_number: str, phone_code_hash: str) -> Any:
        return self._code(await self.request("raw/auth.resendCode", {"phone_number": digits(phone_number), "phone_code_hash": phone_code_hash}))

    def _code(self, answer: Dict[str, Any]) -> Any:
        short = lambda kind: re.sub(r"(?<!^)(?=[A-Z])", "_", re.sub(r"auth\.(?:sentCodeType|codeType)", "", kind["_"])).lower() if kind else None
        return types.SentCode._of({"type": short(answer.get("type")), "phone_code_hash": answer.get("phone_code_hash"), "next_type": short(answer.get("next_type")), "timeout": answer.get("timeout")}, self)

    @both
    async def change_phone_number(self, phone_number: str, phone_code_hash: str, phone_code: str) -> Any:
        await self.request("raw/account.changePhone", {"phone_number": digits(phone_number), "phone_code_hash": phone_code_hash, "phone_code": str(phone_code)})
        return await self.get_me()

    @both
    async def log_out(self) -> bool:
        await self.request("logOut")
        await self._left()
        return True

    async def _left(self) -> None:
        self.names.forget()
        self.account = self.me = None
        if self.is_initialized:
            await self.terminate()
        await self.disconnect()

    @both
    async def get_active_sessions(self) -> Any:
        found, lifetime = await asyncio.gather(self.request("getMySessions"), self.request("raw/account.getAuthorizations"))
        return types.ActiveSessions._of({"inactive_session_ttl_days": lifetime.get("authorization_ttl_days"), "active_sessions": found}, self)
