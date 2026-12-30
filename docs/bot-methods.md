---
title: Methods of the Bot API
description: The Bot API methods that work with user accounts
parent: Methods
nav_order: 1
---

# Methods of the Bot API

The column "Answer" leads to the [type](types.md) that comes back, with all its fields and an example.

## Sending, files and updates

| Method | Notes | Answer |
|---|---|---|
| `getMe` | the account | [User](types/chats.md#user) |
| `sendMessage` | `chat_id` (number, `@username`, `t.me/…` link or `me`), `text`, `parse_mode` (HTML, MarkdownV2, Markdown), `entities`, `link_preview_options`, `disable_notification`, `protect_content`, `message_thread_id`, `reply_parameters`, `message_effect_id`, `schedule_date` | [Message](types/messages.md#message) |
| `sendPhoto`, `sendVideo`, `sendDocument`, `sendAudio`, `sendVoice`, `sendAnimation`, `sendVideoNote`, `sendSticker` | the file under `photo`, `video`, …; `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `thumbnail`, `duration`, `width`, `height`, `length`, `title`, `performer`, `supports_streaming`, `cover`, `start_timestamp`, `emoji`, `disable_content_type_detection`, and everything `sendMessage` knows about replies, topics, silence and `schedule_date` | [Message](types/messages.md#message) |
| `sendMediaGroup` | `media` with 1 to 10 parts of type `photo`, `video`, `audio` or `document` | list of [Message](types/messages.md#message) |
| `getFile` | `file_id` | [File](types/media.md#file). Its `file_path` leads to the [download](files.md) |
| `getUpdates` | `offset`, `limit`, `timeout` (up to 50), `allowed_updates`: the [kinds](updates.md) you want | list of [Update](types/updates.md#update) |
| `setWebhook` | `url`, `secret_token`, `max_connections` (40 if left out), `allowed_updates`, `drop_pending_updates`, `ip_address`, `certificate` | `true` |
| `deleteWebhook` | `drop_pending_updates` | `true` |
| `getWebhookInfo` | | [WebhookInfo](types/updates.md#webhookinfo) |
| `logOut` | ends the login at Telegram and deletes the account here | `true` |
| `exportSessionString` | `remove`. The [login as a text](login.md#take-a-login-with-you), to use it somewhere else | text |
| `getLimits` | the [limits](settings.md) of this account and their use | [Limits](types/account.md#limits) |

## Everything else

These work as in the Bot API, with the same parameters:

| About | Methods | Answer |
|---|---|---|
| other messages | `sendLocation` (also live), `sendVenue`, `sendContact`, `sendDice`, `sendPoll`, `sendChecklist`, `sendPaidMedia` | [Message](types/messages.md#message) |
| "is typing" | `sendChatAction` | `true` |
| changing messages | `editMessageText`, `editMessageCaption`, `editMessageMedia`, `editMessageLiveLocation`, `stopMessageLiveLocation`, `editMessageChecklist`, `editMessageReplyMarkup` | [Message](types/messages.md#message), as it is now |
| closing a poll | `stopPoll` | [Poll](types/media.md#poll) with the result |
| deleting | `deleteMessage`, `deleteMessages` | `true` |
| passing on | `forwardMessage` | [Message](types/messages.md#message) |
| | `copyMessage` | [MessageId](types/messages.md#messageid) |
| | `forwardMessages`, `copyMessages` | list of [MessageId](types/messages.md#messageid) |
| pins and reactions | `pinChatMessage`, `unpinChatMessage`, `unpinAllChatMessages`, `setMessageReaction`, `deleteMessageReaction`, `deleteAllMessageReactions` | `true` |
| chats | `getChat` | [Chat](types/chats.md#chat) with everything there is |
| | `leaveChat`, `setChatTitle`, `setChatDescription`, `setChatPhoto`, `deleteChatPhoto`, `setChatStickerSet`, `deleteChatStickerSet` | `true` |
| boosts | `getUserChatBoosts` | [UserChatBoosts](types/members.md#userchatboosts) |
| members | `getChatMember` | [ChatMember](types/members.md#chatmember) |
| | `getChatAdministrators` | list of [ChatMember](types/members.md#chatmember) |
| | `getChatMemberCount` | a number |
| | `banChatMember`, `unbanChatMember`, `restrictChatMember`, `promoteChatMember`, `setChatAdministratorCustomTitle`, `setChatMemberTag`, `setChatPermissions`, `banChatSenderChat`, `unbanChatSenderChat` | `true` |
| invite links | `createChatInviteLink`, `editChatInviteLink`, `createChatSubscriptionInviteLink`, `editChatSubscriptionInviteLink`, `revokeChatInviteLink` | [ChatInviteLink](types/members.md#chatinvitelink) |
| | `exportChatInviteLink` | text: the link |
| | `approveChatJoinRequest`, `declineChatJoinRequest` | `true` |
| topics | `createForumTopic` | [ForumTopic](types/members.md#forumtopic) |
| | `editForumTopic`, `closeForumTopic`, `reopenForumTopic`, `deleteForumTopic`, `unpinAllForumTopicMessages` | `true` |
| the topic "General" | `editGeneralForumTopic`, `closeGeneralForumTopic`, `reopenGeneralForumTopic`, `hideGeneralForumTopic`, `unhideGeneralForumTopic`, `unpinAllGeneralForumTopicMessages` | `true` |
| stickers | `getStickerSet` | [StickerSet](types/media.md#stickerset) |
| | `getCustomEmojiStickers`, `getForumTopicIconStickers` | list of [Sticker](types/media.md#sticker) |
| profile photos | `getUserProfilePhotos` | [UserProfilePhotos](types/chats.md#userprofilephotos) |
| the own profile | `getMyName` | [MyName](types/account.md#myname) |
| | `getMyDescription` | [MyDescription](types/account.md#mydescription), for a user that is the bio |
| | `getMyShortDescription` | [MyShortDescription](types/account.md#myshortdescription), the same bio |
| | `setMyName`, `setMyDescription`, `setMyShortDescription`, `setMyProfilePhoto`, `removeMyProfilePhoto` | `true` |

## Differences

A few of them can do more here:

* `getChat` also has `member_count`, `online_count`, `is_contact`, `is_blocked`, `common_chat_count`, `phone_number`, `pending_join_request_count`
* `deleteMessage`, `deleteMessages`: `revoke=false` deletes only for this account
* `pinChatMessage`: `only_for_me=true` in private chats
* `setMessageReaction`: `reaction` may simply be an emoji
* `forwardMessages`, `copyMessages`, `copyMediaGroup`: `return_messages=true` answers with the whole messages
* `editChatInviteLink`: `keep_unchanged=true` leaves everything alone that you do not name
* `setMyName`: `last_name` for a user account. Without it the last name stays
* `removeMyProfilePhoto`: `is_public=true` removes the photo that is shown to people who may not see the real one
* every method that sends, forwards or copies: `schedule_date` (Unix time), see [Later](user-methods.md#later)

And a few work differently, because Telegram treats users differently:

* `protect_content` has no effect: Telegram ignores it for users. `setChatProtectedContent` protects a whole chat.
* `getChatAdministrators` leaves out bots, unless `return_bots=true`
* checklists, and reactions in Saved Messages, need Telegram Premium

Methods that only make sense for bots (buttons, inline mode, payments, games, …) answer 400 "only bots can use this method, not user accounts." For a [bot](bots.md) they are there. Gifts and Telegram Stars: [Stars, gifts and wallet](money.md). Messages with tables and headings: [Rich messages](rich.md).
