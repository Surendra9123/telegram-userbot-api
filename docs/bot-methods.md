---
title: Methods of the Bot API
description: The Bot API methods that work with user accounts
parent: Methods
nav_order: 1
---

# Methods of the Bot API

## Sending, files and updates

| Method | Notes |
|---|---|
| `getMe` | the account |
| `sendMessage` | `chat_id` (number, `@username`, `t.me/…` link or `me`), `text`, `parse_mode` (HTML, MarkdownV2, Markdown), `entities`, `link_preview_options`, `disable_notification`, `protect_content`, `message_thread_id`, `reply_parameters`, `message_effect_id`, `schedule_date` |
| `sendPhoto`, `sendVideo`, `sendDocument`, `sendAudio`, `sendVoice`, `sendAnimation`, `sendVideoNote`, `sendSticker` | the file under `photo`, `video`, …; `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `thumbnail`, `duration`, `width`, `height`, `length`, `title`, `performer`, `supports_streaming`, `cover`, `start_timestamp`, `emoji`, `disable_content_type_detection`, and everything `sendMessage` knows about replies, topics, silence and `schedule_date` |
| `sendMediaGroup` | `media` with 1 to 10 parts of type `photo`, `video`, `audio` or `document` |
| `getFile` | `file_id`; the answer has `file_path` |
| `getUpdates` | `offset`, `limit`, `timeout` (up to 50), `allowed_updates`: the [kinds](updates.md) you want |
| `setWebhook` | `url`, `secret_token`, `max_connections` (40 if left out), `allowed_updates`, `drop_pending_updates`, `ip_address`, `certificate` |
| `deleteWebhook`, `getWebhookInfo` | as in the Bot API |
| `logOut` | ends the login at Telegram and deletes the account here |
| `getLimits` | the [limits](settings.md) of this account and their use |

## Everything else

These work as in the Bot API, with the same parameters:

| About | Methods |
|---|---|
| other messages | `sendLocation` (also live), `sendVenue`, `sendContact`, `sendDice`, `sendPoll`, `sendChecklist`, `sendPaidMedia`, `sendChatAction` |
| changing messages | `editMessageText`, `editMessageCaption`, `editMessageMedia`, `editMessageLiveLocation`, `stopMessageLiveLocation`, `editMessageChecklist`, `stopPoll`, `deleteMessage`, `deleteMessages` |
| passing on | `forwardMessage`, `forwardMessages`, `copyMessage`, `copyMessages` |
| pins and reactions | `pinChatMessage`, `unpinChatMessage`, `unpinAllChatMessages`, `setMessageReaction`, `deleteMessageReaction`, `deleteAllMessageReactions` |
| chats | `getChat`, `leaveChat`, `setChatTitle`, `setChatDescription`, `setChatPhoto`, `deleteChatPhoto`, `setChatStickerSet`, `deleteChatStickerSet`, `getUserChatBoosts` |
| members | `getChatMember`, `getChatMemberCount`, `getChatAdministrators`, `banChatMember`, `unbanChatMember`, `restrictChatMember`, `promoteChatMember`, `setChatAdministratorCustomTitle`, `setChatMemberTag`, `setChatPermissions`, `banChatSenderChat`, `unbanChatSenderChat` |
| invite links | `exportChatInviteLink`, `createChatInviteLink`, `editChatInviteLink`, `createChatSubscriptionInviteLink`, `editChatSubscriptionInviteLink`, `revokeChatInviteLink`, `approveChatJoinRequest`, `declineChatJoinRequest` |
| topics | `createForumTopic`, `editForumTopic`, `closeForumTopic`, `reopenForumTopic`, `deleteForumTopic`, `unpinAllForumTopicMessages`, the same for the general topic, `getForumTopicIconStickers` |
| stickers and photos | `getStickerSet`, `getCustomEmojiStickers`, `getUserProfilePhotos` |
| the own profile | `getMyName`, `setMyName`, `getMyDescription`, `setMyDescription`, `getMyShortDescription`, `setMyShortDescription` (a user has only one description, the bio), `setMyProfilePhoto`, `removeMyProfilePhoto` |

## Differences

A few of them can do more here:

* `getChat` also has `member_count`, `online_count`, `is_contact`, `is_blocked`, `common_chat_count`, `phone_number`, `pending_join_request_count`
* `deleteMessage`, `deleteMessages`: `revoke=false` deletes only for this account
* `pinChatMessage`: `only_for_me=true` in private chats
* `setMessageReaction`: `reaction` may simply be an emoji
* every method that sends, forwards or copies: `schedule_date` (Unix time), see [Later](user-methods.md#later)

And a few work differently, because Telegram treats users differently:

* `protect_content` has no effect: Telegram ignores it for users. `setChatProtectedContent` protects a whole chat.
* `getChatAdministrators` leaves out bots, unless `return_bots=true`
* checklists, and reactions in Saved Messages, need Telegram Premium

Methods that only make sense for bots (buttons, inline mode, payments, games, …) answer 400 "only bots can use this method, not user accounts".
Not built in are gifts, live photos, rich messages, profile music and making sticker sets. The [raw methods](raw.md) reach them.
