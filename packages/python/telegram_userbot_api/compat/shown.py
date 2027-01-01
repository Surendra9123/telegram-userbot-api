# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT
from __future__ import annotations

import base64
from datetime import datetime
from typing import Any, Callable, Dict, List as Listing, Optional

from . import enums, types
from .constants import ASKED_RIGHTS, BIG_BLOCKS, CHANNEL_BASE, JOINED_HOW, NOT_SERVICES, OWNED_GIFT, PLAIN_PHOTO_SIDE, PREVIEW_SIZES, REGULAR_GIFT, SERVICES, STICKER_KINDS, UNIQUE_GIFT, VIDEO_KIND
from .objects import List, Object, Str, dated


def big(name: str) -> str:
    return BIG_BLOCKS.get(name) or "".join(part.capitalize() for part in name.split("_"))


def one(name: str, raw: Optional[Dict[str, Any]], owner: Object) -> Any:
    return getattr(types, name)._of(raw, owner._client)


def many(name: str, raw: Any, owner: Object) -> Any:
    return None if raw is None else List(one(name, item, owner) for item in raw)


def words_in(owner: Object, text: Any, entities: str) -> Optional[Str]:
    return Str(text).init(many("MessageEntity", owner._raw.get(entities) or [], owner)) if text else None


def text(owner: Object, value: Any) -> Any:
    return words_in(owner, value, "entities")


def caption(owner: Object, value: Any) -> Any:
    return words_in(owner, value, "caption_entities")


def entities(owner: Object, value: Any) -> Any:
    return many("MessageEntity", value, owner) if value else None


def formatted(value: Any, others: Any, owner: Object) -> Any:
    return None if value is None else one("FormattedText", {"text": value, "entities": others or []}, owner)


def words(owner: Object, value: Any) -> Any:
    name = next((name for name in ("question", "explanation", "description", "text", "note") if owner._raw.get(name) is value), "text")
    return formatted(value, owner._raw.get(name + "_entities") or owner._raw.get("entities"), owner)


def options(owner: Object, value: Any) -> Any:
    counts = [item.get("voter_count") or 0 for item in value or []]
    return many("PollOption", [{**item, "vote_percentage": part} for item, part in zip(value or [], percentages(counts, owner._raw.get("total_voter_count") or 0))], owner)


def percentages(counts: Listing[int], voters: int) -> Listing[int]:
    votes = sum(counts)
    voters = min(voters, votes)
    if not voters:
        return [0] * len(counts)
    if voters != votes:
        return [(count * 200 + voters) // voters // 2 for count in counts]
    parts = [count * 100 // voters for count in counts]
    missing = 100 - sum(parts)
    lacks = lambda count: voters - count * 100 % voters
    for count in sorted(set(counts), key=lambda count: (lacks(count), -counts.count(count), counts.index(count))):
        same = counts.count(count)
        if same <= missing and lacks(count) * 2 < voters + (count * 2 < voters):
            missing -= same
            parts = [part + (one == count) for part, one in zip(parts, counts)]
    return parts


def option_id(_: Object, value: Any) -> Any:
    try:
        return base64.b64decode(value).decode() if value is not None else None
    except ValueError:
        return value


def option_words(owner: Object, _: Any) -> Any:
    return formatted(owner._raw.get("option_text"), owner._raw.get("option_text_entities"), owner)


def entity_type(owner: Object, value: Any) -> Any:
    return enums.MessageEntityType.BLOCKQUOTE if value == "expandable_blockquote" else enums.known("MessageEntityType").get(value, enums.MessageEntityType.UNKNOWN)


def expandable(owner: Object, _: Any) -> Any:
    kind = owner._raw.get("type")
    return kind == "expandable_blockquote" if kind in ("blockquote", "expandable_blockquote") else None


def put_entity_type(out: Dict[str, Any], value: Any) -> None:
    if value is not None and out.get("type") != "expandable_blockquote":
        out["type"] = getattr(value, "value", value)
    if out.get("type") == "text_link":
        out["is_exact"] = True


def put_expandable(out: Dict[str, Any], value: Any) -> None:
    if value:
        out["type"] = "expandable_blockquote"


def topic(owner: Object, _: Any) -> Any:
    return None


def thread(owner: Object, value: Any) -> Any:
    return value if owner._raw.get("is_topic_message") else None


def replied_to(owner: Object) -> Any:
    raw = owner._raw
    return (raw.get("reply_to_message") or raw.get("external_reply") or {}).get("message_id")


def reply_id(owner: Object, _: Any) -> Any:
    return replied_to(owner) or (owner._raw.get("message_thread_id") if owner._raw.get("is_topic_message") else None)


def top_id(owner: Object, _: Any) -> Any:
    return owner._raw.get("message_thread_id") if replied_to(owner) else None


def reply(owner: Object, value: Any) -> Any:
    return one("Message", value, owner) if value and value.get("date") else None


def origin(owner: Object, value: Any) -> Any:
    return one("MessageOrigin" + big(value["type"]), value, owner) if value else None


def service(owner: Object, _: Any) -> Any:
    raw = owner._raw
    if "service_type" not in raw:
        return None
    known = enums.MessageServiceType.__members__
    if "phone_call" in raw:
        return known["PHONE_CALL_ENDED" if has_ended(raw["phone_call"]) else "PHONE_CALL_STARTED"]
    for name in raw:
        found = None if name in NOT_SERVICES else known.get(SERVICES.get(name) or name.upper())
        if found is not None:
            return found
    return enums.MessageServiceType.UNSUPPORTED


def media(owner: Object, _: Any) -> Any:
    kind = owner._raw.get("media_type") or ("web_page" if "web_page" in owner._raw else None)
    return enums.known("MessageMediaType").get(kind, enums.MessageMediaType.UNSUPPORTED) if kind else None


def photo(owner: Object, value: Any) -> Any:
    if isinstance(value, dict):
        return one("Photo", value, owner)
    if not value:
        return None
    main = value[-1]
    left_out = 1 if max(main["width"], main["height"]) <= PLAIN_PHOTO_SIDE else 2
    return one("Photo", {"date": owner._raw.get("date"), **main, "thumbs": value[:-left_out] or None}, owner)


def dated_file(name: str) -> Callable[[Object, Any], Any]:
    return lambda owner, value: one(name, {"date": owner._raw.get("date"), **value}, owner) if value else None


animation, audio, sticker, video, video_note, voice = map(dated_file, ("Animation", "Audio", "Sticker", "Video", "VideoNote", "Voice"))
any_document = dated_file("Document")


def document(owner: Object, value: Any) -> Any:
    return None if owner._raw.get("animation") else any_document(owner, value)


def sticker_kind(owner: Object, value: Any) -> str:
    return value or STICKER_KINDS[1 if owner._raw.get("is_animated") else 2 if owner._raw.get("is_video") else 0]


def video_kind(_: Object, value: Any) -> str:
    return value or VIDEO_KIND


def video_name(owner: Object, value: Any) -> str:
    return value or f"video_{dated(owner._raw.get('date')) or datetime.now():%Y-%m-%d_%H-%M-%S}.mp4"


def web_page(owner: Object, value: Any) -> Any:
    if not value:
        return None
    about = owner._raw.get("link_preview_options") or {}
    return one("WebPage", {"date": owner._raw.get("date"), **{name: about.get(name) for name in PREVIEW_SIZES}, **value}, owner)


def link_preview(owner: Object, value: Any) -> Any:
    page = owner._raw.get("web_page")
    if page:
        return one("LinkPreviewOptions", {**(value or {}), "url": page.get("url")}, owner)
    link = first_link(owner._raw)
    return one("LinkPreviewOptions", {"is_disabled": True, "url": link} if link and not value else value, owner)


def first_link(raw: Dict[str, Any]) -> Optional[str]:
    text = raw.get("text") or raw.get("caption") or ""
    if "://" not in text:
        return None
    units = text.encode("utf-16-le", "surrogatepass")
    for about in raw.get("entities") or raw.get("caption_entities") or []:
        if about["type"] == "url":
            link = units[about["offset"] * 2:(about["offset"] + about["length"]) * 2].decode("utf-16-le", "surrogatepass")
            if link.startswith(("http://", "https://")):
                return link
    return None


def place_id(owner: Object, value: Any) -> Any:
    return value or owner._raw.get("google_place_id")


def place_type(owner: Object, value: Any) -> Any:
    return value or owner._raw.get("google_place_type")


def thumbs(owner: Object, _: Any) -> Any:
    found = owner._raw.get("thumbnail")
    return many("Thumbnail", [found], owner) if found else None


def join_type(owner: Object, _: Any) -> Any:
    name = JOINED_HOW.get(owner._raw.get("service_type", ""))
    return enums.ChatJoinType[name] if name else None


def has_ended(call: Dict[str, Any]) -> bool:
    return "reason" in call or "duration" in call


def call(owner: Object, name: str, ended: bool) -> Any:
    found = owner._raw.get("phone_call")
    return one(name, {**found, "id": int(found["call_id"])}, owner) if found and has_ended(found) == ended else None


def phone_started(owner: Object, _: Any) -> Any:
    return call(owner, "PhoneCallStarted", False)


def phone_ended(owner: Object, _: Any) -> Any:
    return call(owner, "PhoneCallEnded", True)


def gifted(owner: Object, value: Any) -> Any:
    if not value:
        return None
    raw = owner._raw
    is_premium = value is raw.get("gifted_premium")
    receiver = raw.get("chat") if raw.get("outgoing") else getattr(owner._client, "me", None)
    about = {"gifter": raw.get("from"), "receiver": receiver, **value}
    if is_premium and "day_count" in value:
        about["month_count"] = value["day_count"] // 30
    return one("GiftedPremium" if is_premium else "GiftedStars", about, owner)


def flat(about: Dict[str, Any]) -> Dict[str, Any]:
    if "_flat" in about:
        return about
    inner = about["gift"] if isinstance(about.get("gift"), dict) else about
    is_unique = "base_name" in inner or "gift_id" in inner
    out: Dict[str, Any] = {"type": "upgraded" if is_unique else "regular", "_flat": True}
    for part in (inner, about):
        for name, value in part.items():
            if name not in ("gift", "type", "text", "entities"):
                out[OWNED_GIFT.get(name) or (UNIQUE_GIFT if is_unique else REGULAR_GIFT).get(name) or name] = value
    if about.get("text"):
        out["text"] = {"text": about["text"], "entities": about.get("entities") or []}
    for name in ("sender", "receiver", "owner"):
        found = out.pop(name + "_user", None) or out.pop(name + "_chat", None)
        if found:
            out[name] = found
    if not is_unique and "total_count" in inner:
        out["overall_limits"] = {name: inner.get(name) for name in ("total_count", "remaining_count")}
        out["is_limited"] = True
    if "personal_total_count" in inner:
        out["user_limits"] = {name: inner.get("personal_" + name) for name in ("total_count", "remaining_count")}
        out["is_limited_per_user"] = True
    for price in inner.get("resale_prices") or []:
        out.setdefault("resale_parameters", {})["star_count" if price["currency"] == "XTR" else "toncoin_cent_count"] = price["amount"] if price["currency"] == "XTR" else price["amount"] // 10_000_000
    for kind in ("model", "symbol", "backdrop"):
        if kind in out:
            out[kind] = {"type": kind, **out[kind], **{("pattern_color" if name == "symbol_color" else name): color for name, color in out[kind].get("colors", {}).items()}, "rarity": {"per_mille": out[kind].get("rarity_per_mille", 0)}}
    return out


def gift(owner: Object, _: Any) -> Any:
    raw = owner._raw
    found = raw.get("gift") or raw.get("unique_gift") or raw.get("gift_upgrade_sent")
    return one("Gift", flat({"sender": raw.get("from"), "date": raw.get("date"), **found}), owner) if found else None


def prepaid(owner: Object, _: Any) -> Any:
    return True if "gift_upgrade_sent" in owner._raw else None


def chat_theme(owner: Object, value: Any) -> Any:
    if not value:
        return None
    given = value.get("gift")
    return one("ChatTheme", {"name": value.get("emoji"), "gift": flat(given) if given else None}, owner)


def background(owner: Object, value: Any) -> Any:
    if not value:
        return None
    fill = value.get("fill") or {}
    colors = fill.get("colors") or [fill[name] for name in ("color", "top_color", "bottom_color") if name in fill]
    names = ("background_color", "second_background_color", "third_background_color", "fourth_background_color")
    return one("ChatBackground", {**value, **dict(zip(names, colors)), "is_pattern": value.get("type") == "pattern", "rotation_angle": fill.get("rotation_angle"), "emoji": value.get("theme_name")}, owner)


def markup(owner: Object, value: Any) -> Any:
    if value:
        return one("InlineKeyboardMarkup", value, owner)
    keyboard = owner._raw.get("reply_keyboard") or {}
    kind = next((name for word, name in (("keyboard", "ReplyKeyboardMarkup"), ("remove_keyboard", "ReplyKeyboardRemove"), ("force_reply", "ForceReply")) if word in keyboard), "")
    return one(kind, keyboard, owner) if kind else None


def reactions(owner: Object, value: Any) -> Any:
    return one("MessageReactions", {"reactions": value}, owner) if value else None


def kind_of(owner: Object) -> Dict[str, Any]:
    kind = owner._raw.get("type")
    return kind if isinstance(kind, dict) else owner._raw


def emoji(owner: Object, _: Any) -> Any:
    return kind_of(owner).get("emoji")


def custom_emoji(owner: Object, _: Any) -> Any:
    found = kind_of(owner).get("custom_emoji_id")
    return int(found) if found else None


def is_paid(owner: Object, _: Any) -> Any:
    return True if "paid" in (owner._raw.get("type"), kind_of(owner).get("type")) else None


def is_post(owner: Object, _: Any) -> Any:
    return (owner._raw.get("chat") or {}).get("type") == "channel"


def data(owner: Object, value: Any) -> Any:
    return base64.b64decode(owner._raw["data_base64"]) if value is None and "data_base64" in owner._raw else value


def button_data(owner: Object, value: Any) -> Any:
    return base64.b64decode(owner._raw["callback_data_base64"]) if value is None and "callback_data_base64" in owner._raw else value


def put_button_data(out: Dict[str, Any], value: Any) -> None:
    out.pop("callback_data", None)
    out.pop("callback_data_base64", None)
    if isinstance(value, bytes):
        try:
            out["callback_data"] = value.decode()
        except UnicodeDecodeError:
            out["callback_data_base64"] = base64.b64encode(value).decode()
    elif value is not None:
        out["callback_data"] = str(value)


def style(owner: Object, value: Any) -> Any:
    return enums.known("ButtonStyle").get(value, enums.ButtonStyle.DEFAULT)


def put_style(out: Dict[str, Any], value: Any) -> None:
    name = str(getattr(value, "value", value) or "default").lower()
    out.pop("style", None)
    if name != "default":
        out["style"] = name


def button_user(owner: Object, _: Any) -> Any:
    start, _, number = str(owner._raw.get("url", "")).partition("tg://user?id=")
    return int(number) if not start and number.isdecimal() else None


def put_button_user(out: Dict[str, Any], value: Any) -> None:
    if value is not None and "url" not in out:
        out["url"] = f"tg://user?id={value}"


def asked_in(owner: Object, value: Any) -> Any:
    return enums.ChatType.BOT if value == "sender" else enums.known("ChatType").get(value)


def query_type(owner: Object, value: Any) -> Any:
    return one("WidgetQueryType" + big(value["type"]), value, owner) if value else None


def boost_gift(owner: Object, _: Any) -> Any:
    return (owner._raw.get("source") or {}).get("source") == "gift_code"


def boost_giveaway(owner: Object, _: Any) -> Any:
    return (owner._raw.get("source") or {}).get("source") == "giveaway"


def shared_chat(owner: Object, _: Any) -> Any:
    raw = owner._raw
    return one("Chat", {"id": raw.get("chat_id"), "title": raw.get("title"), "username": raw.get("username")}, owner)


def shared_users(owner: Object, value: Any) -> Any:
    return many("User", [{**user, "id": user.get("user_id")} for user in value or []], owner)


def is_self(owner: Object, _: Any) -> Any:
    me = getattr(owner._client, "me", None)
    return me is not None and owner._raw.get("id") == me.id


def verified(owner: Object, _: Any) -> Any:
    raw = owner._raw
    return one("VerificationStatus", {name: bool(raw.get(name)) for name in ("is_verified", "is_scam", "is_fake")}, owner)


def user_status(owner: Object, value: Any) -> Any:
    return enums.known("UserStatus").get(value)


def usernames(owner: Object, value: Any) -> Any:
    names = owner._raw.get("active_usernames")
    if not isinstance(names, list) or len(names) < 2:
        return None
    return many("Username", [{"username": name, "editable": number == 0, "active": True} for number, name in enumerate(names)], owner)


def emoji_status(owner: Object, value: Any) -> Any:
    raw = owner._raw
    found = raw.get("emoji_status_custom_emoji_id")
    return one("EmojiStatus", {"custom_emoji_id": int(found), "until_date": raw.get("emoji_status_expiration_date")}, owner) if found else None


def chat_type(owner: Object, value: Any) -> Any:
    raw = owner._raw
    if raw.get("is_direct_messages"):
        return enums.ChatType.DIRECT
    if raw.get("is_forum") and value == "supergroup":
        return enums.ChatType.FORUM
    return enums.ChatType.BOT if raw.get("is_bot") else enums.known("ChatType").get(value)


def linked_chat(owner: Object, value: Any) -> Any:
    found = value or owner._raw.get("linked_chat_id")
    return one("Chat", found if isinstance(found, dict) else {"id": found}, owner) if found else None


def available(owner: Object, value: Any) -> Any:
    if value is None:
        return one("ChatReactions", {"all_are_enabled": True}, owner) if "max_reaction_count" in owner._raw else None
    return one("ChatReactions", {"reactions": value}, owner) if value else None


def no(value: Any, known: Any) -> Any:
    return value if value is not None else False if known else None


def in_channels(owner: Object, value: Any) -> Any:
    return no(value, (owner._raw.get("id") or 0) < CHANNEL_BASE)


def in_groups(owner: Object, value: Any) -> Any:
    return no(value, (owner._raw.get("id") or 0) < 0)


def of_people(owner: Object, value: Any) -> Any:
    return no(value, (owner._raw.get("id") or 0) > 0)


def of_bots(owner: Object, value: Any) -> Any:
    return no(value, not owner._raw.get("is_bot") or "can_join_groups" in owner._raw)


def whole(owner: Object, value: Any) -> Any:
    return no(value, owner._raw.get("_whole"))


def whole_chat(owner: Object, value: Any) -> Any:
    return no(value, owner._raw.get("_whole") and owner._raw["id"] < CHANNEL_BASE)


def whole_user(owner: Object, value: Any) -> Any:
    return no(value, owner._raw.get("_whole") and owner._raw["id"] > 0)


def open_dates(owner: Object, _: Any) -> Any:
    return not owner._raw.get("has_private_read_dates") if whole_user(owner, None) is False else None


def open_voice(owner: Object, _: Any) -> Any:
    return not owner._raw.get("has_restricted_voice_and_video_messages") if whole_user(owner, None) is False else None


def settings(owner: Object, value: Any) -> Any:
    return one("ChatSettings", value or {}, owner) if whole_user(owner, None) is False else None


def placeholder(_: Object, value: Any) -> Any:
    return value or None


def filled(_: Object, value: Any) -> Any:
    return value or None


def is_member(owner: Object, value: Any) -> Any:
    return no(value, owner._raw.get("status") == "kicked")


def spoiler(owner: Object, value: Any) -> Any:
    return no(value, any(name in owner._raw for name in ("photo", "video", "animation", "document", "audio", "voice", "video_note", "sticker")))


def with_password(owner: Object, value: Any) -> Any:
    return no(value, "callback_data" in owner._raw or "callback_data_base64" in owner._raw)


def privileges(owner: Object, _: Any) -> Any:
    raw = owner._raw
    if raw.get("status") not in ("creator", "administrator"):
        return None
    names = types.ChatAdministratorRights._fields
    return one("ChatAdministratorRights", {name: raw.get(name, raw["status"] == "creator" and name != "is_anonymous") for name in names}, owner)


def permissions(owner: Object, value: Any) -> Any:
    status = owner._raw.get("status")
    if status == "kicked":
        return one("ChatPermissions", dict.fromkeys(types.ChatPermissions._fields, False), owner)
    return one("ChatPermissions", owner._raw, owner) if status == "restricted" else None


def default_permissions(owner: Object, value: Any) -> Any:
    denied = owner._raw.get("denied_permissions")
    if value is None and denied is not None:
        value = {name: name not in denied for name in types.ChatPermissions._fields if name != "can_send_media_messages"}
    return one("ChatPermissions", value, owner)


def completed_by(owner: Object, _: Any) -> Any:
    raw = owner._raw
    return one("Chat", raw.get("completed_by_chat") or raw.get("completed_by_user"), owner)


def paid_media(owner: Object, value: Any) -> Any:
    out = List()
    for item in value or []:
        kind = item.get("type")
        about = one("Object", {**item, "date": None}, owner)
        out.append(one("PaidMediaPreview", item, owner) if kind == "preview" else photo(about, item["photo"]) if kind == "photo" else one("Video", item.get("video"), owner))
    return out


def connect_state(owner: Object, value: Any) -> Any:
    if not value:
        return None
    name = value if isinstance(value, str) else value.get("type")
    return one("TonConnectRequestState" + big(name), owner._raw, owner)


def money(name: str, value: Any, owner: Object, part: int) -> Any:
    if not value:
        return None
    in_stars = value["currency"] == "XTR"
    fields = {"GiftResalePrice": "toncoin_cent_count", "SuggestedPostPrice": "toncoin_nano_count"}
    return one(name + ("Star" if in_stars else "Ton"), {"star_count" if in_stars else fields[name]: value["amount"] if in_stars else value["amount"] // part}, owner)


def gift_price(owner: Object, value: Any) -> Any:
    return money("GiftResalePrice", value, owner, 10_000_000)


def post_price(owner: Object, value: Any) -> Any:
    return money("SuggestedPostPrice", value, owner, 1)


def put_post_price(out: Dict[str, Any], value: Any) -> None:
    out.pop("price", None)
    if value is not None:
        stars = getattr(value, "star_count", None)
        out["price"] = {"currency": "XTR", "amount": stars} if stars is not None else {"currency": "TON", "amount": value.toncoin_nano_count}


def ids_of(owner: Object, value: Any) -> Any:
    return [chat["id"] for chat in value or []]


def session_id(owner: Object, _: Any) -> Any:
    return int(owner._raw.get("session_id") or 0)


def blocks(owner: Object, value: Any) -> Any:
    return many("RichBlock", value, owner)


def rich(owner: Object, value: Any) -> Any:
    return types.RichText._of(value, owner._client)


def date_in(owner: Object, value: Any) -> Any:
    return dated(value)


def form_invoice(owner: Object, _: Any) -> Any:
    raw = owner._raw
    return one("Invoice", {name: raw[there] for name, there in ASKED_RIGHTS.items() if there in raw}, owner)


def who(owner: Object, _: Any) -> Any:
    raw = owner._raw
    return one("Chat", raw.get("sender_chat") or raw.get("chat") or raw.get("user"), owner)
