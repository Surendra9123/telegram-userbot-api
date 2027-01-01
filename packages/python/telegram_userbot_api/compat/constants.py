# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

from __future__ import annotations

import re
import struct
from typing import Dict, Tuple

FIELD_WORD = re.compile(r"(\w+)(?::([^<=]+))?(?:<([\w.]+))?(?:=(.*))?")
TEXT_FIELDS = ("message_text", "caption", "text", "title")
UNUSED_VALUES = ("", 0, None)
HIDDEN_FIELD = "raw"
FILE_FIELDS = ("animation", "audio", "cover", "document", "live_photo", "media", "photo", "sticker", "thumbnail", "video", "video_note", "voice")
OWN_FILE = struct.Struct("<4B6q")
OWN_FILE_VERSION = 1
OWN_UNIQUE_SIZE = 9
FILE_NUMBERS = (2, 4, 5, 10, 9, 3, 13, 8, 0, 1)
FILE_FORMAT = bytes((30, 4))
HAS_REFERENCE = 1 << 25
BIG_CHAT_PHOTO = b"c"
SAME_FILE = 2
PLACE_MARK = b"tu1"
ZEROS = re.compile(rb"\0{1,255}")
CHAT_FIELDS = ("chat_id", "from_chat_id", "user_id", "chat_ids", "user_ids", "sender_chat_id", "to_chat_id", "new_owner_chat_id", "actor_chat_id", "linked_chat_id", "receiver_user_id", "manager_bot_id")
CHAT_LINK = re.compile(r"(?:(?:https?://)?(?:www\.)?(?:t|telegram)\.(?:me|dog)/|@)?([A-Za-z]\w{3,31})/?")

RENAMED_PARAMS = {"thumb": "thumbnail", "effect_id": "message_effect_id", "video_cover": "cover", "video_start_timestamp": "start_timestamp"}
ENTITIES_OF = {"text": "entities", "caption": "caption_entities"}
OLD_REPLY = {"reply_to_message_id": "message_id", "reply_to_chat_id": "chat_id", "reply_to_story_id": "story_id", "quote_text": "quote", "quote_entities": "quote_entities", "quote_offset": "quote_position"}
NOT_SENT = ("self", "progress", "progress_args", "disable_web_page_preview", *OLD_REPLY)
EMPTY_VALUES = ("", 0, None, ())
CODED_FIELDS = ("waveform", "option_id")
ALWAYS_SENT = "!"
OLD_ENGINE = "no field progress"
OLD_PARTS = "method not found"

RETRIES = 10
TRANSPORTS = {
    "TCPAbridged": "abridged", "TCPAbridgedO": "obfuscated_abridged", "TCPFull": "full", "TCPIntermediate": "intermediate", "TCPIntermediateO": "obfuscated_intermediate", "TCPIntermediatePadded": "padded",
    "TCPIntermediatePaddedO": "obfuscated_padded",
}
UNUSED_PARAMS = {
    "app_version", "connection_factory", "device_model", "fetch_stickers", "fetch_stories", "fetch_topics", "in_memory", "init_connection_params", "ipv6", "lang_pack", "max_concurrent_transmissions", "max_message_cache_size",
    "max_sticker_set_name_cache_size", "max_topic_cache_size", "retries", "retry_delay", "storage_engine", "system_lang_code", "system_version", "takeout", "timeout",
}
TOO_MANY_LOGINS = "too many logins are open"

LINK_UPDATE = "connection"
RAW_UPDATE = "raw_update"
UPDATE_SHAPES = {
    "message": "Message", "channel_post": "Message", "edited_message": "Message", "edited_channel_post": "Message", "business_message": "Message", "edited_business_message": "Message", "guest_message": "Message",
    "callback_query": "CallbackQuery", "inline_query": "InlineQuery", "chosen_inline_result": "ChosenInlineResult", "pre_checkout_query": "PreCheckoutQuery", "shipping_query": "ShippingQuery",
    "chat_member": "ChatMemberUpdated", "my_chat_member": "ChatMemberUpdated", "chat_join_request": "ChatJoinRequest", "poll": "Poll", "poll_answer": "Poll", "user_status": "User", "story": "Story",
    "message_reaction": "MessageReactionUpdated", "message_reaction_count": "MessageReactionCountUpdated", "chat_boost": "ChatBoostUpdated", "removed_chat_boost": "ChatBoostUpdated",
    "purchased_paid_media": "PurchasedPaidMedia", "business_connection": "BusinessConnection", "managed_bot": "ManagedBotUpdated", "widget_query": "WidgetQuery", "shared_widget_query": "SharedWidgetQuery",
    "stopped_message_generation": "MessageGenerationStopped", "video_chat_message": "VideoChatMessage", "video_chat_member": "VideoChatMember", "deleted_video_chat_messages": "DeletedVideoChatMessages",
}
WITH_MESSAGE = ("callback_query",)

ERRORS_WITH_TEXT = ("APNS_VERIFY_CHECK_", "INTEGRITY_CHECK_CLASSIC_", "RECAPTCHA_CHECK_")
ERROR_NUMBER = re.compile(r"_(\d+)")
ERROR_TEXTS = {"FILE_MIGRATE_X": "The file to be accessed is currently stored in DC{value}"}
OWN_ERRORS = {
    "chat not found": "PEER_ID_INVALID", "user not found": "PEER_ID_INVALID", "bot not found": "PEER_ID_INVALID", "message not found": "MESSAGE_ID_INVALID", "message text is empty": "MESSAGE_EMPTY",
    "message to edit not found": "MESSAGE_ID_INVALID", "message to delete not found": "MESSAGE_ID_INVALID", "message to be replied not found": "REPLY_MESSAGE_ID_INVALID",
    "message is not modified": "MESSAGE_NOT_MODIFIED", "query is too old": "QUERY_ID_INVALID", "file_id": "FILE_ID_INVALID", "wrong file identifier": "FILE_ID_INVALID",
}

STORY_AUDIENCE = {"public": "everybody", "contacts": "contacts", "close_friends": "close_friends", "selected_users": "nobody"}
STORY_AREAS = {"post": "message", "reaction": "suggested_reaction", "url": "link", "gift": "unique_gift", "venue": "location"}
AREA_FIELDS = {"x": "x_percentage", "y": "y_percentage", "width": "width_percentage", "height": "height_percentage", "rotation": "rotation_angle", "radius": "corner_radius_percentage"}
RAW_PRIVACY_KEYS = {"about": "About", "added_by_phone": "AddedByPhone", "chat_invite": "ChatInvite", "status": "StatusTimestamp", "gifts": "StarGiftsAutoSave", "phone_p2p": "PhoneP2P"}
GIFT_FLAGS = {
    "exclude_unsaved": "exclude_unsaved", "exclude_saved": "exclude_saved", "exclude_unlimited": "exclude_unlimited", "exclude_upgradable": "exclude_limited_upgradable", "exclude_non_upgradable": "exclude_limited_non_upgradable",
    "exclude_upgraded": "exclude_unique", "exclude_without_colors": "exclude_without_colors", "exclude_hosted": "exclude_from_blockchain", "sort_by_price": "sort_by_price",
}
STORY_LINK = re.compile(r"(?:https?://)?(?:www\.)?(?:t|telegram)\.(?:org|me|dog)/(\w+)/s/(\d+)/?")
FAR_FUTURE = 2147483647
FOLDER_FLAGS = ("exclude_muted", "exclude_read", "exclude_archived", "include_contacts", "include_non_contacts", "include_bots", "include_groups", "include_channels")

MYSELF = ("me", "self")
GROUP_TYPES = ("GROUP", "SUPERGROUP", "FORUM")
COMMAND_WORDS = re.compile(r"""(?P<mark>["'])(?P<inner>.*?)(?<!\\)(?P=mark)|(?P<word>\S+)""")
ESCAPED_MARKS = re.compile(r"""\\(["'])""")
FIELD_FILTERS = {
    "text": "text", "caption": "caption", "forwarded": "forward_origin", "audio": "audio", "document": "document", "photo": "photo", "sticker": "sticker", "animation": "animation", "game": "game",
    "giveaway": "giveaway", "giveaway_winners": "giveaway_winners", "gift_code": "premium_gift_code", "gift": "gift", "users_shared": "users_shared", "chat_shared": "chat_shared", "video": "video",
    "media_group": "media_group_id", "voice": "voice", "video_note": "video_note", "contact": "contact", "venue": "venue", "web_page": "web_page", "poll": "poll", "dice": "dice", "quote": "quote",
    "media_spoiler": "has_media_spoiler", "story": "story", "new_chat_members": "new_chat_members", "left_chat_member": "left_chat_member", "new_chat_title": "new_chat_title", "new_chat_photo": "new_chat_photo",
    "delete_chat_photo": "delete_chat_photo", "group_chat_created": "group_chat_created", "supergroup_chat_created": "supergroup_chat_created", "channel_chat_created": "channel_chat_created",
    "migrate_to_chat_id": "migrate_to_chat_id", "migrate_from_chat_id": "migrate_from_chat_id", "pinned_message": "pinned_message", "game_high_score": "game_high_score", "mentioned": "mentioned",
    "via_bot": "via_bot", "video_chat_started": "video_chat_started", "video_chat_ended": "video_chat_ended", "video_chat_members_invited": "video_chat_members_invited",
    "successful_payment": "successful_payment", "service": "service", "media": "media", "scheduled": "scheduled", "from_scheduled": "from_scheduled", "paid_message": "send_paid_messages_stars",
}

HANDLER_KINDS: Dict[str, Tuple[str, ...]] = {
    "Message": ("message", "channel_post"),
    "EditedMessage": ("edited_message", "edited_channel_post"),
    "DeletedMessages": ("deleted_messages",),
    "CallbackQuery": ("callback_query",),
    "InlineQuery": ("inline_query",),
    "ChosenInlineResult": ("chosen_inline_result",),
    "PreCheckoutQuery": ("pre_checkout_query",),
    "ShippingQuery": ("shipping_query",),
    "ChatMemberUpdated": ("chat_member", "my_chat_member"),
    "ChatJoinRequest": ("chat_join_request",),
    "Poll": ("poll", "poll_answer"),
    "UserStatus": ("user_status",),
    "Story": ("story",),
    "MessageReaction": ("message_reaction",),
    "MessageReactionCount": ("message_reaction_count",),
    "ChatBoost": ("chat_boost", "removed_chat_boost"),
    "PurchasedPaidMedia": ("purchased_paid_media",),
    "BusinessConnection": ("business_connection",),
    "BusinessMessage": ("business_message",),
    "EditedBusinessMessage": ("edited_business_message",),
    "DeletedBusinessMessages": ("deleted_business_messages",),
    "GuestMessage": ("guest_message",),
    "ManagedBotUpdated": ("managed_bot",),
    "WidgetQuery": ("widget_query",),
    "SharedWidgetQuery": ("shared_widget_query",),
    "StoppedMessageGeneration": ("stopped_message_generation",),
    "VideoChatMessage": ("video_chat_message",),
    "VideoChatMember": ("video_chat_member",),
    "DeletedVideoChatMessages": ("deleted_video_chat_messages",),
    "RawUpdate": ("raw_update",),
    "Error": (),
    "Connect": (),
    "Disconnect": (),
    "Start": (),
    "Stop": (),
}

SOCKET = "engine.sock"
LOCK = "engine.start"
OWN_FOLDER = "telegram_userbot_api"
START_LIMIT = 30
READY_LIMIT = 60
LONGEST_REST = 10
LONG_PATH = 100

OLD_FIELDS = {
    "forward_from": ("sender_user",), "forward_sender_name": ("sender_user_name",), "forward_from_chat": ("chat", "sender_chat"), "forward_from_message_id": ("message_id",),
    "forward_signature": ("author_signature",), "forward_date": ("date",),
}

TAGS = {"**": "b", "__": "i", "--": "u", "~~": "s", "`": "code", "```": "pre", "||": "spoiler"}
MARKS = re.compile(r"(```|`|~~|--|__|\*\*|\|\|)|(!?)\[(.+?)]\((.+?)\)")
OPEN_QUOTE = "**>"
END_QUOTE = "||"
FIRST_TAG = re.compile(r"^\s*(<[\w<>=\s\"]*>)\s*")
LAST_TAG = re.compile(r"\s*(</[\w</>]*>)\s*$")
PERSON_LINK = re.compile(r"tg://user\?id=(\d+)")
DATE_FORMAT = re.compile(r"r|w?[dD]?[tT]?")
PLAIN_TAGS = {
    "b": "bold", "strong": "bold", "i": "italic", "em": "italic", "u": "underline", "ins": "underline", "s": "strikethrough", "del": "strikethrough", "strike": "strikethrough",
    "code": "code", "spoiler": "spoiler", "tg-spoiler": "spoiler",
}
MARKDOWN_MARKS = {"BOLD": "**", "ITALIC": "__", "UNDERLINE": "--", "STRIKETHROUGH": "~~", "CODE": "`", "SPOILER": "||"}
HTML_TAGS = {"BOLD": "b", "ITALIC": "i", "UNDERLINE": "u", "STRIKETHROUGH": "s", "CODE": "code", "SPOILER": "spoiler"}

SECRET_FIELDS = ("code", "phone", "token", "autologin_token", "logout_tokens")
OTHER_FIELD_NAMES = {"self": "is_self", "from": "is_from"}

SERVICES = {
    "custom_action": "CUSTOM_ACTION", "message_auto_delete_timer_changed": "SET_MESSAGE_AUTO_DELETE_TIME", "boost_added": "CHAT_BOOST", "gifted_ton": "GIFTED_GRAMS", "gift_code": "PREMIUM_GIFT_CODE",
    "unique_gift": "GIFT", "gift_upgrade_sent": "GIFT", "game_score": "GAME_HIGH_SCORE", "suggested_profile_photo": "SUGGEST_PROFILE_PHOTO", "suggested_birthday": "SUGGEST_BIRTHDAY",
    "chat_background_set": "CHAT_SET_BACKGROUND", "chat_theme_set": "CHAT_SET_THEME", "gift_purchase_offer": "UPGRADED_GIFT_PURCHASE_OFFER", "gift_purchase_offer_rejected": "UPGRADED_GIFT_PURCHASE_OFFER_REJECTED",
    "protected_content_changed": "CHAT_HAS_PROTECTED_CONTENT_TOGGLED", "protected_content_requested": "CHAT_HAS_PROTECTED_CONTENT_DISABLE_REQUESTED", "paid_message_price_changed": "PAID_MESSAGES_PRICE_CHANGED",
    "video_chat_participants_invited": "VIDEO_CHAT_MEMBERS_INVITED",
}
CHANNEL_BASE = -1000000000000
NOT_SERVICES = {"service_type", "message_id", "from", "chat", "date", "outgoing", "sender_chat", "reply_to_message", "message_thread_id", "is_topic_message"}
JOINED_HOW = {"ChatAddUser": "BY_ADD", "ChatJoinedByLink": "BY_LINK", "ChatJoinedByRequest": "BY_REQUEST"}
BIG_BLOCKS = {"heading": "SectionHeading", "pre": "Preformatted", "blockquote": "BlockQuotation", "expandable_blockquote": "ExpandableBlockQuotation", "pullquote": "PullQuotation"}
UNIQUE_GIFT = {"gift_id": "regular_gift_id", "base_name": "title", "number": "unique_gift_number", "issued_count": "total_upgraded_count", "total_count": "max_upgraded_count"}
REGULAR_GIFT = {"resale_count": "available_resale_count", "min_resale_star_count": "minimum_resell_star_count"}
OWNED_GIFT = {"owned_gift_id": "received_gift_id", "send_date": "date", "is_name_hidden": "is_private"}
ASKED_RIGHTS = {
    "is_test": "is_test", "is_name_requested": "needs_name", "is_phone_requested": "needs_phone_number", "is_email_requested": "needs_email", "is_shipping_address_requested": "needs_shipping_address", "is_flexible": "is_flexible",
    "is_phone_to_provider": "sends_phone_number_to_provider", "is_email_to_provider": "sends_email_to_provider", "is_recurring": "is_recurring", "max_tip_amount": "max_tip_amount", "suggested_tip_amounts": "suggested_tip_amounts",
    "terms_url": "terms_url", "currency": "currency", "prices": "prices", "total_amount": "total_amount",
}

INVITE_LINK = re.compile(r"(?:https?://)?(?:www\.)?(?:t|telegram)\.(?:org|me|dog)/(?:joinchat/|\+)([\w-]+)")
MEDIA_FIELDS = ("audio", "document", "photo", "live_photo", "sticker", "animation", "video", "voice", "video_note", "new_chat_photo")
PLAIN_PHOTO_SIDE = 320
PREVIEW_SIZES = ("prefer_large_media", "prefer_small_media")
USUAL_PREVIEW = {"is_disabled": False, "prefer_large_media": False, "prefer_small_media": False, "show_above_text": False}
LINK = re.compile(r"https?://[\w-]+\.[\w-][\w.,@?^=%&:/~+#-]*")
STICKER_KINDS = ("image/webp", "application/x-tgsticker", "video/webm")
VIDEO_KIND = "video/mp4"
FILE_ENDINGS = {"photo": ".jpg", "new_chat_photo": ".jpg", "voice": ".ogg", "video": ".mp4", "animation": ".mp4", "video_note": ".mp4", "document": ".zip", "sticker": ".webp", "audio": ".mp3"}
SEARCH_FILTERS = {"empty": "", "voice_note": "voice", "audio_video_note": "voice_or_video_note"}
TOP_CHATS = {"web_app_bots": "web_apps", "forward_chats": "forwards"}
ALL_PERMISSIONS = "can_send_messages can_send_audios can_send_documents can_send_photos can_send_videos can_send_video_notes can_send_voice_notes can_send_polls can_send_other_messages can_add_web_page_previews"

SAME_TYPES = {"ChatPrivileges": "ChatAdministratorRights"}
