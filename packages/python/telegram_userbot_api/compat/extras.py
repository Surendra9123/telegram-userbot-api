# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import base64
import mimetypes
import os
import re
from typing import Any, AsyncIterator, Dict, List as Listing, Optional

from . import calls, enums, raw, types
from .calls import both
from .objects import List

AUDIENCE = {"public": "everybody", "contacts": "contacts", "close_friends": "close_friends", "selected_users": "nobody"}
PLACES = {"post": "message", "reaction": "suggested_reaction", "url": "link", "gift": "unique_gift", "venue": "location"}
SPOTS = {"x": "x_percentage", "y": "y_percentage", "width": "width_percentage", "height": "height_percentage", "rotation": "rotation_angle", "radius": "corner_radius_percentage"}
KEYS = {
    "about": "bio", "added_by_phone": "find_by_phone_number", "birthday": "birthday", "chat_invite": "invites", "forwards": "forwards", "phone_call": "calls", "phone_number": "phone_number", "phone_p2p": "peer_to_peer_calls",
    "profile_photo": "profile_photo", "status": "last_seen", "voice_messages": "voice_messages", "gifts": "gifts", "no_paid_messages": "messages", "saved_music": "music",
}
RAW_KEYS = {"about": "About", "added_by_phone": "AddedByPhone", "chat_invite": "ChatInvite", "status": "StatusTimestamp", "gifts": "StarGiftsAutoSave", "phone_p2p": "PhoneP2P"}
GIFT_FLAGS = {
    "exclude_unsaved": "exclude_unsaved", "exclude_saved": "exclude_saved", "exclude_unlimited": "exclude_unlimited", "exclude_upgradable": "exclude_limited_upgradable", "exclude_non_upgradable": "exclude_limited_non_upgradable",
    "exclude_upgraded": "exclude_unique", "exclude_without_colors": "exclude_without_colors", "exclude_hosted": "exclude_from_blockchain", "sort_by_price": "sort_by_price",
}
STORY = re.compile(r"(?:https?://)?(?:www\.)?(?:t|telegram)\.(?:org|me|dog)/(\w+)/s/(\d+)/?")
FAR = 2147483647
FOLDER = ("exclude_muted", "exclude_read", "exclude_archived", "include_contacts", "include_non_contacts", "include_bots", "include_groups", "include_channels")


def many(value: Any) -> Listing[Any]:
    return [value] if isinstance(value, (int, str)) else list(value)


def shown_rule(rule: Dict[str, Any], people: Dict[int, Any], chats: Dict[int, Any]) -> Dict[str, Any]:
    name = re.sub(r"(?<!^)(?=[A-Z])", "_", rule["_"].replace("privacyValue", "")).lower()
    return {"type": name, "users": [people[one] for one in rule.get("users", ()) if one in people], "chats": [chats[one] for one in rule.get("chats", ()) if one in chats]}


class Extras:
    def _story(self, given: Dict[str, Any], media: Any = None) -> Dict[str, Any]:
        for name in ("self", "media", "media_areas", "width", "height", "thumb", "supports_streaming", "file_name", "period", "privacy", "allowed_users", "disallowed_users", "pinned"):
            about = given.pop(name, None)
            if about is None:
                continue
            if name == "media_areas":
                given["areas"] = [self._area(one) for one in about]
            elif name == "period":
                given["active_period"] = about
            elif name == "pinned":
                given["post_to_chat_page"] = about or None
            elif name in ("allowed_users", "disallowed_users"):
                given["allowed_chat_ids" if name[0] == "a" else "forbidden_chat_ids"] = [getattr(one, "id", one) for one in about]
            elif name == "privacy":
                given["privacy"] = AUDIENCE[about.value]
        if media is not None:
            given[self._story_kind(media)] = media
        return {name: value for name, value in given.items() if value is not None and not (name == "duration" and not value)}

    @staticmethod
    def _story_kind(media: Any) -> str:
        name = media if isinstance(media, (str, os.PathLike)) else getattr(media, "name", "") or ""
        kind = mimetypes.guess_type(str(name))[0] or ""
        if isinstance(media, str) and not kind:
            try:
                kind = "video" if base64.urlsafe_b64decode(media[:4])[:2] == b"\x01\x01" else ""
            except ValueError:
                pass
        return "video" if kind.startswith("video") else "photo"

    def _area(self, area: Any) -> Dict[str, Any]:
        kind = area.type.value
        about: Dict[str, Any] = {"type": PLACES.get(kind, kind)}
        if kind == "post":
            about.update(chat_id=area.sender_chat.id, message_id=area.message_id)
        elif kind in ("location", "venue"):
            place = area.location or area.venue.location
            about.update(latitude=place.latitude, longitude=place.longitude)
        elif kind == "reaction":
            about.update(reaction_type=area.reaction, is_dark=bool(area.is_dark), is_flipped=bool(area.is_flipped))
        elif kind == "weather":
            about.update(emoji=area.emoji, temperature=area.temperature, background_color=area.color)
        elif kind == "url":
            about["url"] = area.url
        else:
            about["name"] = area.gift.name
        return {"position": {there: getattr(area, name) or 0 for name, there in SPOTS.items()}, "type": about}

    @both
    async def send_story(
        self, chat_id: Any, media: Any, caption: Any = None, period: Any = None, media_areas: Any = None, duration: int = 0, width: int = 0, height: int = 0, thumb: Any = None, supports_streaming: bool = True, file_name: Any = None,
        privacy: Any = None, allowed_users: Any = None, disallowed_users: Any = None, pinned: Any = None, protect_content: Any = None, parse_mode: Any = None, caption_entities: Any = None, progress: Any = None, progress_args: Any = (),
    ) -> Any:
        return await self.run_method("sendStory", {"parse_mode": None, **self._story(dict(locals()), media)}, "Story")

    @both
    async def edit_story_media(
        self, chat_id: Any, story_id: int, media: Any = None, media_areas: Any = None, duration: int = 0, width: int = 0, height: int = 0, thumb: Any = None, supports_streaming: bool = True, file_name: Any = None, progress: Any = None,
        progress_args: Any = (),
    ) -> Any:
        return await self.run_method("editStory", self._story(dict(locals()), media), "Story")

    @both
    async def edit_story_caption(self, chat_id: Any, story_id: int, caption: str, parse_mode: Any = None, caption_entities: Any = None) -> Any:
        return await self.run_method("editStory", dict(locals()), "Story")

    @both
    async def edit_story_privacy(self, chat_id: Any, story_id: int, privacy: Any = enums.StoriesPrivacyRules.PUBLIC, allowed_users: Any = None, disallowed_users: Any = None) -> Any:
        return await self.run_method("editStory", self._story({**locals(), "privacy": privacy or enums.StoriesPrivacyRules.PUBLIC}), "Story")

    @both
    async def copy_story(
        self, chat_id: Any, from_chat_id: Any, story_id: int, caption: Any = None, parse_mode: Any = None, caption_entities: Any = None, period: Any = None, privacy: Any = None, allowed_users: Any = None, disallowed_users: Any = None,
        protect_content: Any = None,
    ) -> Any:
        given = {"parse_mode": None, **self._story(dict(locals()))}
        story = await self.get_stories(from_chat_id, story_id)
        kind = "video" if story.video else "photo"
        for name in ("from_chat_id", "story_id"):
            del given[name]
        if caption is None and story.caption:
            given.update(caption=str(story.caption), caption_entities=story.caption_entities)
        return await self.run_method("sendStory", {**given, kind: getattr(story, kind).file_id}, "Story")

    @both
    async def delete_stories(self, chat_id: Any, story_ids: Any) -> Any:
        ids = many(story_ids)
        await self.run_method("deleteStories", {"chat_id": chat_id, "story_ids": ids})
        return List(ids)

    @both
    async def forward_story(
        self, chat_id: Any, from_chat_id: Any, story_id: int, disable_notification: Any = None, message_thread_id: Any = None, schedule_date: Any = None, repeat_period: Any = None, paid_message_star_count: Any = None, protect_content: Any = None,
        allow_paid_broadcast: Any = None, reply_parameters: Any = None, reply_markup: Any = None, message_effect_id: Any = None,
    ) -> Any:
        return await self.run_method("forwardStory", dict(locals()), "Message")

    @both
    async def get_stories(self, chat_id: Any = None, story_ids: Any = None) -> Any:
        link = STORY.fullmatch(story_ids) if isinstance(story_ids, str) else None
        if link is None and (chat_id is None or not isinstance(story_ids, (int, list, tuple, set, range))):
            raise ValueError("Invalid chat_id." if chat_id is None else "Invalid story link" if isinstance(story_ids, str) else "Invalid story_ids.")
        chat, ids = (link[1], [int(link[2])]) if link else (chat_id, many(story_ids))
        found = await self.run_method("getStories", {"chat_id": chat, "story_ids": ids}, "[Story]")
        return found if not isinstance(story_ids, (int, str)) else found[0] if found else None

    async def _stories(self, chat_id: Any, kind: str, limit: int, offset_id: int) -> AsyncIterator[Any]:
        following = lambda _, items: items and {"offset_id": items[-1]["story_id"]}
        async for one in self._pages("getChatStories", {"chat_id": chat_id, "filter": kind, "offset_id": offset_id or None}, "Story", "stories", limit, following=following):
            yield one

    @both
    async def get_archived_stories(self, chat_id: Any, limit: int = 0, offset_id: int = 0) -> AsyncIterator[Any]:
        async for one in self._stories(chat_id, "archived", limit, offset_id):
            yield one

    @both
    async def get_pinned_stories(self, chat_id: Any, offset_id: int = 0, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._stories(chat_id, "pinned", limit, offset_id):
            yield one

    @both
    async def get_chat_stories(self, chat_id: Any) -> AsyncIterator[Any]:
        for one in await self.run_method("getChatStories", {"chat_id": chat_id}, "[Story]", "stories"):
            yield one

    @both
    async def read_chat_stories(self, chat_id: Any, max_id: int = 0) -> Any:
        return List(await self.request("raw/stories.readStories", {"peer": await self._id(chat_id), "max_id": max_id or FAR}))

    async def _pin_stories(self, chat_id: Any, ids: Any, pinned: bool) -> Any:
        return List(await self.request("raw/stories.togglePinned", {"peer": await self._id(chat_id), "id": many(ids), "pinned": pinned}))

    @both
    async def pin_chat_stories(self, chat_id: Any, stories_ids: Any) -> Any:
        return await self._pin_stories(chat_id, stories_ids, True)

    @both
    async def unpin_chat_stories(self, chat_id: Any, stories_ids: Any) -> Any:
        return await self._pin_stories(chat_id, stories_ids, False)

    @both
    async def get_all_stories(self, next: Any = None, hidden: Any = None, state: Any = None) -> AsyncIterator[Any]:
        for chat in (await self.run_method("getActiveStories", {"archived": True if hidden else None, "offset" if next else "state": state}))["chats"]:
            for one in chat["stories"]:
                yield types.Story._of(one, self)

    @both
    async def get_story_views(self, chat_id: Any, story_id: int, offset: str = "", limit: int = 0, contacts_only: Any = None, reactions_first: Any = None, forwards_first: Any = None, query: Any = None) -> AsyncIterator[Any]:
        about = {"chat_id": chat_id, "story_id": story_id, "offset": offset or None, "contacts_only": contacts_only, "reactions_first": reactions_first, "forwards_first": forwards_first, "query": query}
        async for one in self._pages("getStoryViewers", about, "StoryView", "viewers", limit):
            yield one

    async def _gifts(self, given: Dict[str, Any], method: str, whose: Dict[str, Any]) -> AsyncIterator[Any]:
        about = {**whose, "collection_id": given["collection_id"], "offset": given["offset"] or None, **{there: given[name] or None for name, there in GIFT_FLAGS.items()}}
        async for one in self._pages(method, about, "Gift", "gifts", given["limit"]):
            yield one

    @both
    async def get_chat_gifts(
        self, chat_id: Any, collection_id: Any = None, exclude_unsaved: Any = None, exclude_saved: Any = None, exclude_unlimited: Any = None, exclude_upgradable: Any = None, exclude_non_upgradable: Any = None, exclude_upgraded: Any = None,
        exclude_without_colors: Any = None, exclude_hosted: Any = None, sort_by_price: Any = None, limit: int = 0, offset: str = "",
    ) -> AsyncIterator[Any]:
        given, chat = dict(locals()), await self._id(chat_id)
        async for one in self._gifts(given, "getUserGifts" if chat > 0 else "getChatGifts", {"user_id" if chat > 0 else "chat_id": chat}):
            yield one

    get_received_gifts = get_chat_gifts

    @both
    async def get_business_account_gifts(
        self, business_connection_id: str, collection_id: Any = None, exclude_unsaved: Any = None, exclude_saved: Any = None, exclude_unlimited: Any = None, exclude_upgradable: Any = None, exclude_non_upgradable: Any = None,
        exclude_upgraded: Any = None, exclude_without_colors: Any = None, exclude_hosted: Any = None, sort_by_price: Any = None, limit: int = 0, offset: str = "",
    ) -> AsyncIterator[Any]:
        async for one in self._gifts(dict(locals()), "getBusinessAccountGifts", {"business_connection_id": business_connection_id}):
            yield one

    @both
    async def get_chat_gifts_count(self, chat_id: Any) -> int:
        chat = await self._id(chat_id)
        return await self._count("getUserGifts", user_id=chat) if chat > 0 else await self._count("getChatGifts", chat_id=chat)

    get_received_gifts_count = get_chat_gifts_count

    @both
    async def get_gifts_for_crafting(self, regular_gift_id: int, limit: int = 0) -> AsyncIterator[Any]:
        async for one in self._pages("getGiftsForCrafting", {"gift_id": regular_gift_id}, "Gift", "gifts", limit):
            yield one

    @both
    async def search_gifts_for_resale(self, gift_id: int, order: Any = enums.GiftForResaleOrder.CHANGE_DATE, for_crafting: Any = None, for_stars: Any = None, attributes: Any = None, limit: int = 0, offset: str = "") -> AsyncIterator[Any]:
        wanted = [{"type": type(one).__name__.replace("UpgradedGiftAttributeId", "").lower(), **{name: getattr(one, name) for name in one._fields}} for one in attributes or ()]
        about = {"gift_id": gift_id, "order": "date" if order == enums.GiftForResaleOrder.CHANGE_DATE else order, "for_crafting": for_crafting, "for_stars": for_stars, "attributes": wanted or None, "offset": offset or None}
        async for one in self._pages("searchResaleGifts", about, "Gift", "gifts", limit):
            yield one

    @both
    async def get_gift_auction_state(self, auction_id: Any) -> Any:
        return await self.run_method("getGiftAuction", {"gift_id" if isinstance(auction_id, int) else "auction_name": auction_id}, "GiftAuctionState")

    @both
    async def craft_gift(self, owned_gift_ids: Any) -> Any:
        found = await self.run_method("craftGift", {"owned_gift_ids": list(owned_gift_ids), "return_message": True})
        return types.CraftGiftResultSuccess(gift=types.Message._of(found, self).gift) if isinstance(found, dict) else types.CraftGiftResultFail()

    async def _collection(self, method: str, owner_id: Any, **params: Any) -> Any:
        return await self.run_method(method, {"chat_id": owner_id, **params}, "GiftCollection")

    @both
    async def create_gift_collection(self, owner_id: Any, name: str, gift_ids: Any) -> Any:
        return await self._collection("createGiftCollection", owner_id, name=name, owned_gift_ids=list(gift_ids))

    @both
    async def add_collection_gifts(self, owner_id: Any, collection_id: int, gift_ids: Any) -> Any:
        return await self._collection("editGiftCollection", owner_id, collection_id=collection_id, added_gift_ids=list(gift_ids))

    @both
    async def remove_collection_gifts(self, owner_id: Any, collection_id: int, gift_ids: Any) -> Any:
        return await self._collection("editGiftCollection", owner_id, collection_id=collection_id, removed_gift_ids=list(gift_ids))

    @both
    async def reorder_collection_gifts(self, owner_id: Any, collection_id: int, gift_ids: Any) -> Any:
        return await self._collection("editGiftCollection", owner_id, collection_id=collection_id, owned_gift_ids=list(gift_ids))

    @both
    async def set_gift_collection_name(self, owner_id: Any, collection_id: int, name: str) -> Any:
        return await self._collection("editGiftCollection", owner_id, collection_id=collection_id, name=name)

    @both
    async def delete_gift_collection(self, owner_id: Any, collection_id: int) -> bool:
        return await self.run_method("deleteGiftCollection", {"chat_id": owner_id, "collection_id": collection_id}, "bool")

    @both
    async def reorder_gift_collections(self, owner_id: Any, collection_ids: Any) -> bool:
        return await self.run_method("setGiftCollectionOrder", {"chat_id": owner_id, "collection_ids": list(collection_ids)}, "bool")

    @both
    async def set_pinned_gifts(self, owner_id: Any, owned_gift_ids: Any) -> bool:
        return await self.run_method("setPinnedGifts", {"chat_id": owner_id, "owned_gift_ids": list(owned_gift_ids)}, "bool")

    @staticmethod
    def _price(price: Any) -> Optional[Dict[str, Any]]:
        if price is None:
            return None
        stars = getattr(price, "star_count", None)
        return {"currency": "XTR", "amount": stars} if stars is not None else {"currency": "TON", "amount": price.toncoin_cent_count * 10**7}

    @both
    async def set_gift_resale_price(self, owned_gift_id: str, price: Any = None) -> bool:
        return await self.run_method("setGiftResalePrice", {"owned_gift_id": owned_gift_id, "price": self._price(price)}, "bool")

    @both
    async def send_gift_purchase_offer(self, owner_id: Any, gift_name: str, price: Any, duration: int, paid_message_star_count: Any = None) -> Any:
        return await self.run_method("sendGiftPurchaseOffer", {"return_message": True, "chat_id": owner_id, "gift_name": gift_name, "price": self._price(price), "duration": duration, "paid_message_star_count": paid_message_star_count}, "Message")

    @both
    async def send_resold_gift(self, gift_link: str, new_owner_chat_id: Any, price: Any) -> Any:
        chat = await self._id(new_owner_chat_id)
        return await self.run_method("buyResaleGift", {"gift_name": gift_link, "user_id" if chat > 0 else "chat_id": chat, "price": self._price(price), "return_message": True}, "Message")

    @staticmethod
    def _invoice(given: Any) -> Dict[str, Any]:
        return {"invoice_link": given.name} if isinstance(given, types.InputInvoiceName) else {"chat_id": given.chat_id, "message_id": given.message_id}

    @both
    async def get_payment_form(self, input_invoice: Any) -> Any:
        return await self.run_method("getPaymentForm", {**self._invoice(input_invoice), "is_full": True}, "PaymentForm")

    @both
    async def send_payment_form(self, payment_form_id: int, input_invoice: Any, credentials: Any = None) -> Any:
        about: Dict[str, Any] = {**self._invoice(input_invoice), "payment_form_id": payment_form_id}
        if credentials is not None:
            name = type(credentials).__name__.replace("InputCredentials", "")
            about["credentials"] = {"type": re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower(), **{key: value for key, value in vars(credentials).items() if key[0] != "_" and value is not None}}
        answer = await self.run_method("payInvoice", about)
        link = answer.get("verification_url") if isinstance(answer, dict) else None
        return types.PaymentResult(success=not link, verification_url=link)

    @both
    async def edit_star_subscription(self, subscription_id: str, is_canceled: bool) -> bool:
        return await self.run_method("editStarSubscription", {"subscription_id": subscription_id, "is_canceled": is_canceled}, "bool")

    @both
    async def reuse_star_subscription(self, subscription_id: str) -> bool:
        return await self.run_method("reuseStarSubscription", {"subscription_id": subscription_id}, "bool")

    @both
    async def apply_boost(self, chat_id: Any) -> Any:
        return (await self.run_method("boostChat", {"chat_id": chat_id}, "[MyBoost]"))[0]

    async def _folder(self, given: Dict[str, Any]) -> Dict[str, Any]:
        out = {name: given[name] for name in ("name", "parse_mode", "entities", "color", *FOLDER)}
        out.update(icon_emoji=given["icon"], animate_custom_emoji=bool(given["animate_custom_emoji"]))
        for name in ("pinned", "included", "excluded"):
            chats = given[name + "_chats"]
            out[name + "_chat_ids"] = None if chats is None else [await self._id(getattr(one, "id", one)) for one in many(chats)]
        return out

    @both
    async def create_folder(
        self, name: str, parse_mode: Any = None, entities: Any = None, animate_custom_emoji: Any = None, icon: Any = None, color: Any = None, pinned_chats: Any = None, included_chats: Any = None, excluded_chats: Any = None, exclude_muted: Any = None,
        exclude_read: Any = None, exclude_archived: Any = None, include_contacts: Any = None, include_non_contacts: Any = None, include_bots: Any = None, include_groups: Any = None, include_channels: Any = None,
    ) -> int:
        return await self.run_method("createChatFolder", await self._folder(dict(locals())), "int", "folder_id")

    @both
    async def edit_folder(
        self, folder_id: int, name: Any = None, parse_mode: Any = None, entities: Any = None, animate_custom_emoji: Any = None, icon: Any = None, color: Any = None, pinned_chats: Any = None, included_chats: Any = None, excluded_chats: Any = None,
        exclude_muted: Any = None, exclude_read: Any = None, exclude_archived: Any = None, include_contacts: Any = None, include_non_contacts: Any = None, include_bots: Any = None, include_groups: Any = None, include_channels: Any = None,
    ) -> bool:
        await self.run_method("editChatFolder", {"folder_id": folder_id, **await self._folder(dict(locals()))})
        return True

    @both
    async def reorder_folders(self, folder_ids: Any, main_chat_list_position: int = 0) -> bool:
        order = list(folder_ids)
        order.insert(main_chat_list_position, 0)
        return await self.run_method("setChatFolderOrder", {"folder_ids": order}, "bool")

    @both
    async def join_folder(self, link: str) -> bool:
        about = await self.request("getChatFolderInviteLinkInfo", {"invite_link": link})
        ids = [one["id"] for one in about["added_chats"] + about["new_chats"]]
        return await self.run_method("joinChatFolder", {"invite_link": link, "chat_ids": ids}, "bool")

    @both
    async def leave_folder(self, link: str, keep_chats: bool = True) -> bool:
        about = await self.request("getChatFolderInviteLinkInfo", {"invite_link": link})
        ids = [] if keep_chats else [one["id"] for one in about["added_chats"]]
        return await self.run_method("leaveChatFolder", {"folder_id": about["folder_id"], "chat_ids": ids}, "bool")

    async def _rules(self, key: Any, rules: Any = None) -> Any:
        name = getattr(key, "value", key)
        ask: Dict[str, Any] = {"key": {"_": "inputPrivacyKey" + (RAW_KEYS.get(name) or "".join(word.title() for word in name.split("_")))}}
        if rules is not None:
            ask["rules"] = [await self._rule(one) for one in rules]
        answer = await self.request("raw/account." + ("getPrivacy" if rules is None else "setPrivacy"), ask)
        found = await self.request("getUsers", {"user_ids": [one["id"] for one in answer["users"]][:200]}) if answer["users"] else []
        people, chats = {one["id"]: one for one in found}, {}
        for one in answer["chats"]:
            about = await self.request("getChat", {"chat_id": -one["id"] if one["_"].startswith("chat") else -1000000000000 - one["id"], "is_short": True})
            chats[one["id"]] = about
        return List(types.PrivacyRule._of(shown_rule(rule, people, chats), self) for rule in answer["rules"])

    async def _rule(self, rule: Any) -> Dict[str, Any]:
        name = type(rule).__name__.replace("InputPrivacyRule", "").replace("Chats", "ChatParticipants")
        out: Dict[str, Any] = {"_": "inputPrivacyValue" + name}
        ids = [await self._id(one) for one in many(getattr(rule, "chat_ids", None) or [])]
        if name.endswith("Users"):
            out["users"] = ids
        elif name.endswith("ChatParticipants"):
            out["chats"] = [-1000000000000 - one if one < -1000000000000 else abs(one) for one in ids]
        return out

    @both
    async def get_privacy(self, key: Any) -> Any:
        return await self._rules(key)

    @both
    async def set_privacy(self, key: Any, rules: Any) -> Any:
        return await self._rules(key, rules)

    @both
    async def set_sticker_keywords(self, sticker: str, keywords: Any = None) -> Any:
        return await self.run_method("setStickerKeywords", {"sticker": sticker, "keywords": keywords}, "bool")

    @both
    async def set_sticker_mask_position(self, sticker: str, mask_position: Any = None) -> Any:
        return await self.run_method("setStickerMaskPosition", {"sticker": sticker, "mask_position": mask_position}, "bool")

    @both
    async def change_sticker_set(self, name: str, is_installed: bool, is_archived: bool) -> bool:
        return await self.run_method("archiveStickerSet" if is_installed and is_archived else "addStickerSet" if is_installed else "removeStickerSet", {"name": name}, "bool")

    @both
    async def get_owned_sticker_sets(self, limit: int = 0, offset_sticker_set_id: int = 0) -> AsyncIterator[Any]:
        following = lambda _, items: items and items[-1].get("sticker_set_id") and {"offset_sticker_set_id": items[-1]["sticker_set_id"]}
        async for one in self._pages("getOwnedStickerSets", {"offset_sticker_set_id": offset_sticker_set_id or None}, "StickerSet", "sticker_sets", limit, following=following):
            yield one

    @both
    async def search_stickers(self, sticker_type: Any, emojis: str, query: str = "", input_languages_codes: Any = None, offset: int = 0, limit: int = 0) -> AsyncIterator[Any]:
        about = {"is_custom_emoji": True if sticker_type == enums.StickerType.CUSTOM_EMOJI else None, "emojis": list(emojis.split()) if isinstance(emojis, str) else emojis, "query": query or None, "language_codes": input_languages_codes, "offset": offset or None}
        async for one in self._pages("searchStickers", about, "Sticker", "stickers", limit, following=self._counted("offset", offset)):
            yield one

    @both
    async def get_newsfeed(self, chat_folder_id: int = 0, from_position: Any = None, from_read_position: bool = False, offset: int = 0, limit: int = 0) -> AsyncIterator[Any]:
        about = {"folder_id": chat_folder_id or None, "position": from_position, "from_read_position": from_read_position or None, "offset": offset or None}
        following = lambda answer, _: answer.get("next_position") and {"position": answer["next_position"], "from_read_position": False, "offset": 0}
        async for one in self._pages("getNewsfeed", about, "Message", "messages", limit, following=following):
            yield one

    @both
    async def report_newsfeed_sponsored_message(self, message_id: Any, option_id: Any = None) -> Any:
        return types.SponsoredMessageReportResult._of(await self.request("reportSponsoredMessage", {name: raw.written(value) if isinstance(value, bytes) else value for name, value in (("sponsored_message_id", message_id), ("option_id", option_id)) if value}), self)

    @both
    async def get_user_ton_wallet_addresses(self, user_ids: Any) -> Any:
        return await self.run_method("getWalletAddresses", {"user_ids": many(user_ids)}, "[UserTonWalletAddress]")

    @both
    async def get_address_ton_wallet(self, address: str) -> Any:
        found = await self.run_method("getWalletAddresses", {"addresses": [address]}, "[UserTonWalletAddress]")
        return found[0] if found else None

    @both
    async def create_user_wallet(self, user_id: Any) -> Any:
        return await self.run_method("createWallet", {"user_id": user_id}, "UserTonWalletAddress")

    @both
    async def get_ton_wallet_stake_transaction(self, amount: int = 0, stake_all: bool = False) -> Any:
        return await self.run_method("stakeWallet", {"amount": amount or None, "all": stake_all or None}, "TonWalletStakingTransaction")

    @both
    async def get_ton_wallet_unstake_transaction(self, amount: int = 0, withdraw_all: bool = False) -> Any:
        return await self.run_method("unstakeWallet", {"amount": amount or None, "all": withdraw_all or None}, "TonWalletStakingTransaction")

    @both
    async def replace_ton_wallet(self, proof: Any, password: Any = None, anchor_public_key: Any = None) -> Any:
        about = {"public_key": bytes(proof.public_key).hex(), "proof": {"timestamp": proof.timestamp, "signature": raw.written(bytes(proof.signature))}, "anchor_public_key": anchor_public_key and bytes(anchor_public_key).hex()}
        return await self.run_method("replaceWallet", {**about, "password": password, "confirm": True}, "TonWalletState")

    @both
    async def delete_ton_wallet(self, password: Any = None) -> Any:
        return await self.run_method("replaceWallet", {"password": password, "confirm": True}, "TonWalletState")
