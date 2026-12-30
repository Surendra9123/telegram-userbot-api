# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

FILE = {"_": "inputFile", "id": 1234567890, "parts": 1, "name": "photo.jpg", "md5_checksum": ""}
WORDS = {
    "int": "number", "long": "number (64 bit)", "double": "decimal number", "string": "text", "bytes": "bytes in base64", "Bool": "true or false",
    "true": "true or false", "int128": "16 bytes in base64", "int256": "32 bytes in base64", "!X": "another method, with its name in `_`",
    "InputPeer": "chat: number, `@username` or `me`", "InputUser": "person: number, `@username` or `me`",
    "InputChannel": "channel or supergroup: number or `@username`", "InputMessage": "message number",
}
MANY = {
    "int": "numbers", "long": "numbers (64 bit)", "string": "texts", "bytes": "bytes in base64", "InputPeer": "chats: numbers, `@username` or `me`",
    "InputUser": "people: numbers, `@username` or `me`", "InputMessage": "message numbers",
}
PLAIN = {
    "bytes": "SGVsbG8=", "Bool": True, "true": True, "double": 1.5, "int128": "AAECAwQFBgcICQoLDA0ODw==", "int256": "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=",
    "!X": {"_": "help.getNearestDc"}, "InputMessage": 42,
}
TEXTS = {
    "message": "Hello", "text": "Hello", "q": "hello", "query": "hello", "title": "My title", "about": "About me", "description": "About me", "username": "new_username",
    "first_name": "Anna", "last_name": "", "lang_code": "en", "to_lang": "en", "lang_pack": "tdesktop", "phone_number": "+15551234567", "phone": "+15551234567",
    "url": "https://example.com", "link": "https://example.com", "offset": "", "emoticon": "👍", "mime_type": "image/jpeg", "file_name": "photo.jpg",
    "short_name": "Animals", "phone_code": "12345", "code": "12345", "email": "anna@example.com", "data": "{}", "currency": "USD", "thumb_size": "",
    "caption": "Hello", "comment": "Hello", "name": "My name", "address": "Main Street 1", "timezone_id": "Europe/Berlin",
}
NUMBERS = {
    "limit": 10, "period": 86400, "duration": 10, "seconds": 10, "version": 0, "lat": 48.8584, "long": 2.2945, "until_date": 1798761600, "schedule_date": 1798761600,
    "expires_at": 1798761600, "date": 1798761600, "folder_id": 1, "width": 512, "height": 512, "w": 512, "h": 512, "x": 0.5, "y": 0.5,
}
OBJECTS = {
    "InputMedia": {"_": "inputMediaDice", "emoticon": "🎲"},
    "MessagesFilter": {"_": "inputMessagesFilterPhotos"},
    "InputPrivacyRule": {"_": "inputPrivacyValueAllowContacts"},
    "Reaction": {"_": "reactionEmoji", "emoticon": "👍"},
    "InputStickerSet": {"_": "inputStickerSetShortName", "short_name": "Animals"},
    "InputFile": FILE,
    "InputChatPhoto": {"_": "inputChatUploadedPhoto", "file": FILE},
    "InputGeoPoint": {"_": "inputGeoPoint", "lat": 48.8584, "long": 2.2945},
    "ChatBannedRights": {"_": "chatBannedRights", "send_media": True, "until_date": 0},
    "ChatAdminRights": {"_": "chatAdminRights", "delete_messages": True, "invite_users": True},
    "InputPeerNotifySettings": {"_": "inputPeerNotifySettings", "mute_until": 2147483647},
    "MessageEntity": {"_": "messageEntityBold", "offset": 0, "length": 5},
    "PeerColor": {"_": "peerColor", "color": 5},
    "InputInvoice": {"_": "inputInvoiceMessage", "peer": "@username", "msg_id": 42},
    "InputStickeredMedia": {"_": "inputStickeredMediaPhoto", "id": {"_": "inputPhoto", "id": 1234567890, "access_hash": 1234567890, "file_reference": "SGVsbG8="}},
}
ALSO = {
    "account.updateProfile": ["first_name", "about"], "account.updateColor": ["color"], "account.updateBirthday": ["birthday"],
    "account.updateBusinessWorkHours": ["business_work_hours"], "account.updateBusinessLocation": ["address"], "account.updateBusinessIntro": ["intro"],
    "account.updateBusinessGreetingMessage": ["message"], "account.updateBusinessAwayMessage": ["message"], "aicompose.setChatStyle": ["style"],
    "auth.signIn": ["phone_code"],
    "bots.setCustomVerification": ["custom_description"], "channels.updateColor": ["color"], "feed.setForYouSettings": ["translate_to_lang"],
    "messages.editInlineBotMessage": ["message"], "messages.editInlineBotMessageWidgetData": ["public_data"], "messages.editMessage": ["message"],
    "messages.editMessageWidgetData": ["public_data"], "messages.requestUrlAuth": ["url"], "messages.sendReaction": ["reaction"],
    "messages.setChatWallPaper": ["wallpaper"], "messages.updateDialogFilter": ["filter"], "phone.toggleGroupCallRecord": ["title"],
    "phone.toggleGroupCallSettings": ["join_muted"], "stickers.setStickerSetThumb": ["thumb_document_id"], "stories.editStory": ["caption", "entities"],
}
GROUPS = {
    "auth": "This program logs accounts in by itself, see [Log in](guide:login). Most of these methods are only useful for programs with a login of their own.",
    "payments": "Many of these methods move money, Telegram Stars or gifts.",
    "wallet": "Many of these methods move money.",
    "updates": "This program collects updates by itself, see [Updates](guide:updates). These methods are not needed for that.",
    "upload": "This program sends and downloads files by itself, see [Files](guide:files).",
    "other": "Each of these methods carries another one inside.",
}
