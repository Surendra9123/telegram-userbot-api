# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import logging
import uuid
from typing import Any, Dict, List as Listing, Optional

from . import calls, enums, types
from .constants import OLD_FIELDS
from .objects import Link, List, Object, Str

log = logging.getLogger(__name__)


class StopPropagation(StopAsyncIteration):
    pass


class ContinuePropagation(StopAsyncIteration):
    pass


def first(owner: Any, names: Any) -> Any:
    return next((getattr(owner, name) for name in names if owner is not None and name in owner._fields), None)


def older(name: str) -> Any:
    return property(lambda self: first(self.forward_origin, OLD_FIELDS[name]), doc=f"The field {OLD_FIELDS[name][0]} of forward_origin.")


def flag_of(name: str) -> Any:
    return property(lambda self: getattr(self.verification_status, name, None), doc=f"The field {name} of verification_status.")


def ids(chats: Any) -> Listing[int]:
    return [chat.id for chat in chats or []]


def by_kind(base: str, value: Any, client: Any) -> Any:
    from .shown import big

    kind = value.get("type", "") if isinstance(value, dict) else ""
    try:
        chosen = getattr(types, base + big(kind))
    except AttributeError:
        chosen = getattr(types, base)
    return Object._of.__func__(chosen, value, client)  # type: ignore[attr-defined]


class ByKind:
    _family = ""

    @classmethod
    def _of(cls, raw: Any, client: Any = None) -> Any:
        return raw if raw is None or isinstance(raw, Object) else by_kind(cls._family, raw, client)


class RichBlock(ByKind):
    _family = "RichBlock"


class MenuButton(ByKind):
    _family = "MenuButton"


class EmojiType(ByKind):
    _family = "EmojiType"


class ReactionType(ByKind):
    _family = "ReactionType"


class RichText(ByKind):
    _family = "RichText"

    @classmethod
    def _of(cls, raw: Any, client: Any = None) -> Any:
        if isinstance(raw, list):
            return List(cls._of(item, client) for item in raw)
        return super()._of(raw, client) if isinstance(raw, dict) else raw


class InlineQueryResult:
    def _put(self, writer: Any) -> Dict[str, Any]:
        out = super()._put(writer)  # type: ignore[misc]
        if out.get("id") is None:
            out["id"] = str(uuid.uuid4())
        return out


class Update:
    def stop_propagation(self) -> None:
        raise StopPropagation

    def continue_propagation(self) -> None:
        raise ContinuePropagation


class CallbackQuery:
    @property
    def chat(self) -> Any:
        return self.message.chat if self.message else None

    def answer(self, text: Any = None, show_alert: Any = None, url: Any = None, cache_time: int = 0) -> Any:
        return self._client.answer_callback_query(callback_query_id=self.id, text=text, show_alert=show_alert, url=url, cache_time=cache_time)

    def _edit(self, what: str, inline: str, **given: Any) -> Any:
        if self.inline_message_id is None:
            return getattr(self._client, "edit_message_" + what)(chat_id=self.message.chat.id, message_id=self.message.id, **given)
        return getattr(self._client, "edit_inline_" + inline)(inline_message_id=self.inline_message_id, **given)

    def edit_message_text(self, text: Any = None, parse_mode: Any = None, link_preview_options: Any = None, rich_message: Any = None, reply_markup: Any = None, disable_web_page_preview: Any = None) -> Any:
        return self._edit("text", "text", text=text, parse_mode=parse_mode, link_preview_options=link_preview_options, rich_message=rich_message, reply_markup=reply_markup, disable_web_page_preview=disable_web_page_preview)

    def edit_message_caption(self, caption: Any, parse_mode: Any = None, reply_markup: Any = None) -> Any:
        return self._edit("caption", "caption", caption=caption, parse_mode=parse_mode, reply_markup=reply_markup)

    def edit_message_media(self, media: Any, reply_markup: Any = None) -> Any:
        return self._edit("media", "media", media=media, reply_markup=reply_markup)

    def edit_message_reply_markup(self, reply_markup: Any = None) -> Any:
        return self._edit("reply_markup", "reply_markup", reply_markup=reply_markup)


class InlineQuery:
    def answer(self, results: Any, cache_time: int = 300, is_gallery: bool = False, is_personal: bool = False, next_offset: str = "", switch_pm_text: str = "", switch_pm_parameter: str = "") -> Any:
        return self._client.answer_inline_query(self.id, results, cache_time, is_gallery, is_personal, next_offset, switch_pm_text, switch_pm_parameter)


class PreCheckoutQuery:
    def answer(self, ok: Any = None, error_message: Any = None) -> Any:
        return self._client.answer_pre_checkout_query(self.id, ok, error_message)


class ShippingQuery:
    def answer(self, ok: Any, shipping_options: Any = None, error_message: Any = None) -> Any:
        return self._client.answer_shipping_query(self.id, ok, shipping_options, error_message)


class ChatJoinRequest:
    def approve(self) -> Any:
        return self._client.approve_chat_join_request(self.chat.id, self.from_user.id)

    def decline(self) -> Any:
        return self._client.decline_chat_join_request(self.chat.id, self.from_user.id)


class VideoChatMessage:
    def answer(self, text: str, **more: Any) -> Any:
        return self._client.send_video_chat_message(self.chat.id, text, **more)

    def delete(self, report_spam: Any = None) -> Any:
        return self._client.delete_video_chat_messages(self.chat.id, self.id, report_spam=report_spam)


class ActiveSession:
    def reset(self) -> Any:
        return self._client.reset_session(self.id)


class Animation:
    def add_to_gifs(self, unsave: bool = False) -> Any:
        return self._client.add_to_gifs(self.file_id, unsave)


class StickerSet:
    @property
    def link(self) -> str:
        return f"https://t.me/addstickers/{self.name}"


class PremiumGiftCode:
    @property
    def link(self) -> str:
        return f"https://t.me/giftcode/{self.code}"


class TonWalletTransfer:
    @property
    def link(self) -> str:
        return f"https://tonviewer.com/transaction/{self.transaction_id}"


class ChatMemberUpdated:
    @classmethod
    def _of(cls, raw: Any, client: Any = None) -> Any:
        if not isinstance(raw, dict):
            return raw
        gone = {name: None for name in ("old_chat_member", "new_chat_member") if (raw.get(name) or {}).get("status") == "left"}
        return super()._of({**raw, **gone}, client)  # type: ignore[misc]


class Person:
    is_verified = flag_of("is_verified")
    is_scam = flag_of("is_scam")
    is_fake = flag_of("is_fake")

    def archive(self) -> Any:
        return self._client.archive_chats(self.id)

    def unarchive(self) -> Any:
        return self._client.unarchive_chats(self.id)


class User(Person):
    @property
    def full_name(self) -> Optional[str]:
        return " ".join(filter(None, (self.first_name, self.last_name))) or None

    @property
    def mention(self) -> Link:
        return Link(f"tg://user?id={self.id}", self.first_name or "Deleted Account", getattr(self._client, "parse_mode", None))

    def block(self) -> Any:
        return self._client.block_user(self.id)

    def unblock(self) -> Any:
        return self._client.unblock_user(self.id)

    def get_common_chats(self) -> Any:
        return self._client.get_common_chats(self.id)


class Chat(Person):
    @property
    def full_name(self) -> Optional[str]:
        return " ".join(filter(None, (self.first_name, self.last_name))) or self.title or None

    def set_title(self, title: str) -> Any:
        return self._client.set_chat_title(self.id, title)

    def set_description(self, description: str) -> Any:
        return self._client.set_chat_description(self.id, description)

    def set_photo(self, *, photo: Any = None, video: Any = None, video_start_ts: Any = None) -> Any:
        return self._client.set_chat_photo(self.id, photo=photo, video=video, video_start_ts=video_start_ts)

    def set_ttl(self, ttl_seconds: int) -> Any:
        return self._client.set_chat_ttl(self.id, ttl_seconds)

    def ban_member(self, user_id: Any, until_date: Any = None, revoke_messages: Any = None) -> Any:
        return self._client.ban_chat_member(self.id, user_id, until_date=until_date, revoke_messages=revoke_messages)

    def unban_member(self, user_id: Any) -> Any:
        return self._client.unban_chat_member(self.id, user_id)

    def restrict_member(self, user_id: Any, permissions: Any, until_date: Any = None) -> Any:
        return self._client.restrict_chat_member(self.id, user_id, permissions, until_date=until_date)

    def promote_member(self, user_id: Any, privileges: Any = None) -> Any:
        return self._client.promote_chat_member(self.id, user_id, privileges=privileges)

    def join(self) -> Any:
        return self._client.join_chat(self.username or self.id)

    def leave(self) -> Any:
        return self._client.leave_chat(self.id)

    def export_invite_link(self) -> Any:
        return self._client.export_chat_invite_link(self.id)

    def get_member(self, user_id: Any) -> Any:
        return self._client.get_chat_member(self.id, user_id)

    def get_members(self, query: str = "", limit: int = 0, filter: Any = None) -> Any:
        return self._client.get_chat_members(self.id, query=query, limit=limit, filter=filter or enums.ChatMembersFilter.SEARCH)

    def add_members(self, user_ids: Any, forward_limit: int = 100) -> Any:
        return self._client.add_chat_members(self.id, user_ids, forward_limit=forward_limit)

    def mark_unread(self) -> Any:
        return self._client.mark_chat_unread(self.id)

    def set_protected_content(self, enabled: bool) -> Any:
        return self._client.set_chat_protected_content(self.id, enabled)

    def unpin_all_messages(self) -> Any:
        return self._client.unpin_all_chat_messages(self.id)

    def mute(self, mute_until: Any = None) -> Any:
        return self._client.update_chat_notifications(self.id, mute=True, mute_until=mute_until)

    def unmute(self) -> Any:
        return self._client.update_chat_notifications(self.id, mute=False)


class Folder:
    def delete(self) -> Any:
        return self._client.delete_folder(self.id)

    def edit(self, name: Any = None, parse_mode: Any = None, entities: Any = None, **changes: Any) -> Any:
        given = {field: getattr(self, field) for field in self._fields if field not in ("id", "name", "entities", "is_shareable", "raw")}
        given.update((field, value) for field, value in changes.items() if value is not None)
        for field in ("pinned_chats", "included_chats", "excluded_chats"):
            given[field] = [getattr(chat, "id", chat) for chat in given[field] or []]
        return self._client.edit_folder(self.id, name=name or self.name, parse_mode=parse_mode, entities=entities if name else self.entities, **given)

    def include_chat(self, chat_id: Any) -> Any:
        return self.edit(included_chats=[*ids(self.included_chats), chat_id])

    def exclude_chat(self, chat_id: Any) -> Any:
        return self.edit(excluded_chats=[*ids(self.excluded_chats), chat_id])

    def pin_chat(self, chat_id: Any) -> Any:
        return self.edit(included_chats=[*ids(self.included_chats), chat_id], pinned_chats=[*ids(self.pinned_chats), chat_id])

    @calls.both
    async def remove_chat(self, chat_id: Any) -> Any:
        gone = chat_id if isinstance(chat_id, int) else (await self._client.get_chat(chat_id, force_full=False)).id
        return await self.edit(**{name: [one for one in ids(getattr(self, name)) if one != gone] for name in ("pinned_chats", "included_chats", "excluded_chats")})

    def update_color(self, color: Any) -> Any:
        return self.edit(color=color)

    def create_invite_link(self, name: Any = None, chat_ids: Any = None) -> Any:
        return self._client.create_folder_invite_link(self.id, ids(self.included_chats) if chat_ids is None else chat_ids, name=name)


class Gift:
    @classmethod
    def _of(cls, raw: Any, client: Any = None) -> Any:
        from .shown import flat

        return super()._of(flat(raw) if isinstance(raw, dict) else raw, client)  # type: ignore[misc]

    @property
    def link(self) -> Optional[str]:
        return f"https://t.me/nft/{self.name}" if self.name else None

    @property
    def owned_gift_id(self) -> Optional[str]:
        if not self.received_gift_id:
            return None
        to_chat = self.receiver and self.receiver.type not in (None, enums.ChatType.PRIVATE, enums.ChatType.BOT)
        return f"{self.receiver.id}_{self.received_gift_id}" if to_chat and "_" not in str(self.received_gift_id) else str(self.received_gift_id)

    def show(self) -> Any:
        return self._client.show_gift(self.owned_gift_id)

    def hide(self) -> Any:
        return self._client.hide_gift(self.owned_gift_id)

    def convert(self) -> Any:
        return self._client.convert_gift_to_stars(self.owned_gift_id)

    def upgrade(self, keep_original_details: Any = None, star_count: Any = None) -> Any:
        return self._client.upgrade_gift(self.owned_gift_id, keep_original_details=keep_original_details, star_count=star_count)

    def transfer(self, to_chat_id: Any) -> Any:
        if self.type != enums.GiftType.UPGRADED:
            raise ValueError("Only upgraded gifts can be transferred.")
        return self._client.transfer_gift(self.owned_gift_id or self.link, to_chat_id)

    def wear(self) -> Any:
        return self._client.set_emoji_status(emoji_status=types.EmojiStatus(gift_id=self.id))

    def buy(self, new_owner_chat_id: Any = None, price: Any = None) -> Any:
        if price is None:
            known = self.resale_parameters
            price = types.GiftResalePriceTon(toncoin_cent_count=known.toncoin_cent_count) if known.toncoin_only else types.GiftResalePriceStar(star_count=known.star_count)
        return self._client.send_resold_gift(self.link, "me" if new_owner_chat_id is None else new_owner_chat_id, price)

    def send(self, chat_id: Any, text: Any = None, parse_mode: Any = None, entities: Any = None, is_private: Any = None, pay_for_upgrade: Any = None) -> Any:
        return self._client.send_gift(chat_id, self.id, text=text, parse_mode=parse_mode, entities=entities, is_private=is_private, pay_for_upgrade=pay_for_upgrade)

    def get_auction_state(self) -> Any:
        return self._client.get_gift_auction_state(self.id)

    def send_purchase_offer(self, price: Any, duration: int, paid_message_star_count: Any = None) -> Any:
        if not self.can_send_purchase_offer:
            raise ValueError("This gift cannot be purchased via offer.")
        if not self.owner:
            raise ValueError("Gift owner not found.")
        return self._client.send_gift_purchase_offer(self.owner.id, self.name, price, duration, paid_message_star_count=paid_message_star_count)


class Poll:
    @staticmethod
    def get_vote_percentage(votes: int, total_votes: int) -> int:
        return round(votes / total_votes * 100) if total_votes else 0


class Loaded:
    def download(self, file_name: str = "", in_memory: bool = False, block: bool = True, progress: Any = None, progress_args: Any = ()) -> Any:
        return self._client.download_media(self, file_name=file_name, in_memory=in_memory, block=block, progress=progress, progress_args=progress_args)


class Story(Loaded):
    locals().update(calls.of_type("Story"))

    def _answered(self, _: bool) -> Dict[str, Any]:
        return {"chat_id": self.chat.id, "reply_parameters": types.ReplyParameters(chat_id=self.chat.id, story_id=self.id)}

    @property
    def link(self) -> Optional[str]:
        return f"https://t.me/{self.chat.username}/s/{self.id}" if self.chat.username else None

    def copy(self, chat_id: Any, caption: Any = None, parse_mode: Any = None, caption_entities: Any = None, **more: Any) -> Any:
        return self._client.copy_story(chat_id, self.chat.id, self.id, caption=caption, parse_mode=parse_mode, caption_entities=caption_entities, **more)

    def delete(self) -> Any:
        return self._client.delete_stories(self.chat.id, self.id)

    def edit_media(self, media: Any = None) -> Any:
        return self._client.edit_story_media(self.chat.id, self.id, media=media)

    def edit_caption(self, caption: Any, parse_mode: Any = None, caption_entities: Any = None) -> Any:
        return self._client.edit_story_caption(self.chat.id, self.id, caption, parse_mode=parse_mode, caption_entities=caption_entities)

    def edit_privacy(self, privacy: Any = None, allowed_users: Any = None, disallowed_users: Any = None) -> Any:
        return self._client.edit_story_privacy(self.chat.id, self.id, privacy=privacy or enums.StoriesPrivacyRules.PUBLIC, allowed_users=allowed_users, disallowed_users=disallowed_users)

    def react(self, emoji: Any = None) -> Any:
        return self._client.send_reaction(self.chat.id, story_id=self.id, emoji=emoji)

    def forward(self, chat_id: Any, **more: Any) -> Any:
        return self._client.forward_story(chat_id, self.chat.id, self.id, **more)

    def read(self) -> Any:
        return self._client.read_chat_stories(self.chat.id, self.id)

    def view(self) -> Any:
        return self._client.view_stories(self.chat.id, self.id)


class Message(Loaded):
    locals().update(calls.of_type("Message"))
    locals().update((name, older(name)) for name in OLD_FIELDS)

    def _answered(self, is_reply: bool) -> Dict[str, Any]:
        hidden = self.ephemeral_message_id
        return {
            "chat_id": self.chat.id,
            "message_thread_id": self.message_thread_id,
            "direct_messages_topic_id": self.direct_messages_topic_id,
            "business_connection_id": self.business_connection_id,
            "ephemeral_message_parameters": types.EphemeralMessageParameters(receiver_user_id=self.from_user.id) if hidden else None,
            "reply_parameters": (types.ReplyParameters(ephemeral_message_id=hidden) if hidden else types.ReplyParameters(message_id=self.id)) if is_reply else None,
        }

    @property
    def link(self) -> str:
        thread = f"{self.message_thread_id}/" if self.message_thread_id else ""
        if self.chat.type in (enums.ChatType.PRIVATE, enums.ChatType.BOT):
            is_topic = thread and self.chat.type == enums.ChatType.BOT and self.chat.username
            return f"https://t.me/{self.chat.username}/{self.message_thread_id}" if is_topic else ""
        place = self.chat.username or f"c/{str(self.chat.id).removeprefix('-100')}"
        return f"https://t.me/{place}/{thread}{self.id}"

    @property
    def sender(self) -> Any:
        return self.from_user or self.sender_chat

    @property
    def content(self) -> Str:
        return self.text or self.caption or Str("").init([])

    @property
    def md_text(self) -> str:
        return self.content.markdown

    @property
    def html_text(self) -> str:
        return self.content.html

    def get_media_group(self) -> Any:
        return self._client.get_media_group(self.chat.id, self.id)

    def edit_text(self, text: Any = None, parse_mode: Any = None, entities: Any = None, link_preview_options: Any = None, reply_markup: Any = None, rich_message: Any = None, disable_web_page_preview: Any = None) -> Any:
        return self._client.edit_message_text(
            self.chat.id, self.id, text, parse_mode=parse_mode, entities=entities, link_preview_options=link_preview_options, business_connection_id=self.business_connection_id, reply_markup=reply_markup,
            rich_message=rich_message, disable_web_page_preview=disable_web_page_preview,
        )

    edit = edit_text

    def edit_caption(self, caption: Any, parse_mode: Any = None, caption_entities: Any = None, reply_markup: Any = None, show_caption_above_media: Any = None) -> Any:
        return self._client.edit_message_caption(
            self.chat.id, self.id, caption, parse_mode=parse_mode, caption_entities=caption_entities, business_connection_id=self.business_connection_id, show_caption_above_media=show_caption_above_media,
            reply_markup=reply_markup,
        )

    def edit_media(self, media: Any, reply_markup: Any = None) -> Any:
        return self._client.edit_message_media(self.chat.id, self.id, media, business_connection_id=self.business_connection_id, reply_markup=reply_markup)

    def edit_checklist(self, checklist: Any, reply_markup: Any = None) -> Any:
        return self._client.edit_message_checklist(self.chat.id, self.id, checklist, business_connection_id=self.business_connection_id, reply_markup=reply_markup)

    def edit_reply_markup(self, reply_markup: Any = None) -> Any:
        return self._client.edit_message_reply_markup(self.chat.id, self.id, reply_markup=reply_markup)

    def edit_live_location(self, latitude: float, longitude: float, horizontal_accuracy: Any = None, live_period: Any = None, heading: Any = None, proximity_alert_radius: Any = None) -> Any:
        given = {"latitude": latitude, "longitude": longitude, "horizontal_accuracy": horizontal_accuracy, "live_period": live_period, "heading": heading, "proximity_alert_radius": proximity_alert_radius}
        return self._client.run_method("editMessageLiveLocation", {"chat_id": self.chat.id, "message_id": self.id, **given}, "Message")

    def stop_live_location(self) -> Any:
        return self._client.run_method("stopMessageLiveLocation", {"chat_id": self.chat.id, "message_id": self.id}, "Message")

    def forward(self, chat_id: Any, **more: Any) -> Any:
        return self._client.forward_messages(chat_id, self.chat.id, self.id, **more)

    @calls.both
    async def copy(self, chat_id: Any, caption: Any = None, parse_mode: Any = None, caption_entities: Any = None, reply_markup: Any = object, **more: Any) -> Any:
        if self.service or self.empty:
            log.warning("Service messages and empty messages cannot be copied. chat_id: %s, message_id: %s", self.chat and self.chat.id, self.id)
            return None
        return await self._client.copy_message(chat_id, self.chat.id, self.id, caption=caption, parse_mode=parse_mode, caption_entities=caption_entities, reply_markup=reply_markup, _known=self, **more)

    def copy_media_group(self, chat_id: Any, captions: Any = None, has_spoilers: Any = None, **more: Any) -> Any:
        return self._client.copy_media_group(chat_id, self.chat.id, self.id, captions=captions, has_spoilers=has_spoilers, **more)

    @calls.both
    async def delete(self, revoke: bool = True) -> bool:
        if self.ephemeral_message_id:
            return bool(await self._client.delete_ephemeral_message(self.chat.id, self.from_user.id, self.ephemeral_message_id))
        return bool(await self._client.delete_messages(self.chat.id, self.id, revoke=revoke))

    def _button(self, x: Any, y: Any) -> Any:
        keyboard = getattr(self.reply_markup, "inline_keyboard", None) or getattr(self.reply_markup, "keyboard", None)
        if not keyboard:
            raise ValueError("The message doesn't contain any keyboard")
        every = [button for row in keyboard for button in row]
        try:
            if isinstance(x, str) and y is None:
                return next(button for button in every if getattr(button, "text", button) == x)
            if isinstance(x, int) and (y is None or isinstance(y, int)):
                return every[x] if y is None else keyboard[y][x]
        except (IndexError, StopIteration):
            raise ValueError(f"The button {x!r}{'' if y is None else f' in row {y}'} doesn't exist") from None
        raise ValueError("Invalid arguments")

    @calls.both
    async def click(self, x: Any = 0, y: Any = None, quote: Any = None, timeout: float = 10, password: Any = None) -> Any:
        button = self._button(x, y)
        client, about = self._client, vars(button) if isinstance(button, Object) else {}
        if not isinstance(self.reply_markup, types.InlineKeyboardMarkup):
            return await self.reply(getattr(button, "text", button), quote=quote)
        if button.callback_data is not None:
            return await client.request_callback_answer(self.chat.id, self.id, button.callback_data, password=password, timeout=timeout)
        if button.web_app:
            sender = self.via_bot or self.from_user
            if sender is None or not sender.is_bot:
                raise ValueError("This button requires a bot as the sender")
            return await client.open_web_app(self.chat.id, sender.id, url=button.web_app.url, message_thread_id=self.message_thread_id, direct_messages_topic_id=self.direct_messages_topic_id)
        if button.user_id:
            return await client.get_chat(button.user_id, force_full=False)
        for name in ("url", "switch_inline_query", "switch_inline_query_current_chat", "copy_text"):
            if getattr(button, name, None) is not None:
                return getattr(button, name)
        raise ValueError(f"This button is not supported yet: {about.get('text', '')}")

    def react(self, emoji: Any = None, big: bool = False) -> Any:
        return self._client.send_reaction(self.chat.id, message_id=self.id, emoji=emoji, big=big, business_connection_id=self.business_connection_id)

    def retract_vote(self) -> Any:
        return self._client.retract_vote(self.chat.id, self.id)

    def vote(self, option: Any) -> Any:
        return self._client.vote_poll(self.chat.id, self.id, option)

    def pin(self, disable_notification: bool = False, both_sides: bool = False) -> Any:
        return self._client.pin_chat_message(self.chat.id, self.id, disable_notification=disable_notification, both_sides=both_sides, business_connection_id=self.business_connection_id)

    def unpin(self) -> Any:
        return self._client.unpin_chat_message(self.chat.id, self.id, business_connection_id=self.business_connection_id)

    def read(self) -> Any:
        return self._client.read_chat_history(self.chat.id, self.id)

    def view(self) -> Any:
        return self._client.view_messages(self.chat.id, self.id)

    @calls.both
    async def pay(self) -> Any:
        invoice = types.InputInvoiceMessage(chat_id=self.chat.id, message_id=self.id)
        form = await self._client.get_payment_form(invoice)
        return await self._client.send_payment_form(form.id, invoice)

    def accept_gift_purchase_offer(self) -> Any:
        return self._client.process_gift_purchase_offer(self.id, True)

    def reject_gift_purchase_offer(self) -> Any:
        return self._client.process_gift_purchase_offer(self.id, False)

    def summarize(self, translate_to_language_code: Any = None) -> Any:
        if not self.summary_language_code:
            raise ValueError("This message can't be summarized.")
        return self._client.summarize_message(self.chat.id, self.id, translate_to_language_code=translate_to_language_code or self._client.lang_code)
