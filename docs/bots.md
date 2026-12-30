---
title: Bots
description: Log a bot in with its token. Buttons, callback queries, inline mode, payments with Telegram Stars, games, business accounts
parent: Methods
nav_order: 2.1
---

# Bots

A bot works like an account: it logs in once, then the same methods, updates and packages are there for it. It speaks to Telegram directly, no Bot API server is needed.

```bash
curl -s localhost:8090/login -d bot_token=123456:AbC…
{"ok":true,"result":{"login":"Xy…","state":"ready","token":"123456:AbC…","user":{…}}}
```

The other ways ask for the token too: `bash login`, `userbot_api login <folder>`, and in the packages `Client("my_bot", bot_token="123456:AbC…")`. A bot of Telegram's test servers needs `test_mode=true` with it.

{: .warning }
Do not run a bot here and somewhere else at the same time. Telegram gives every update to only one of them.

A bot written for Pyrogram or Kurigram can stay as it is: [Coming from Pyrogram](pyrogram.md).

## Buttons

`reply_markup` works in every method that sends or changes a message, as in the Bot API: `inline_keyboard`, `keyboard`, `remove_keyboard`, `force_reply`. The colour of a button is its `style`: `primary`, `success` or `danger`.

```python
from telegram_userbot_api import Client, filters

app = Client("my_bot", bot_token="123456:AbC…")

@app.on_message(filters.command("start"))
def start(message):
    message.reply("Pizza or pasta?", reply_markup={"inline_keyboard": [[
        {"text": "Pizza", "callback_data": "pizza", "style": "success"},
        {"text": "Pasta", "callback_data": "pasta"},
    ]]})

@app.on_callback_query()
def chosen(query):
    query.answer("Good choice")
    query.edit_text(f"You get {query.data}.")

app.run()
```

A message that was sent in inline mode has no chat for the bot. The `edit…` methods take `inline_message_id` instead of `chat_id` and `message_id` then, and answer `true`.

## Answers to questions

| Method | Parameters | Answer |
|---|---|---|
| `answerCallbackQuery` | `callback_query_id`, `text`, `show_alert`, `url`, `cache_time` | `true` |
| `answerInlineQuery` | `inline_query_id`, `results` (as in the Bot API), `cache_time`, `is_personal`, `is_gallery`, `next_offset`, `button`; for a button to the bot also `switch_pm_text` with `switch_pm_parameter` | `true` |
| `answerPreCheckoutQuery` | `pre_checkout_query_id`, `ok`, `error_message`. Within 10 seconds | `true` |
| `answerShippingQuery` | `shipping_query_id`, `ok`, `shipping_options`, `error_message` | `true` |
| `answerWebAppQuery` | `web_app_query_id`, `result` | [SentInlineMessage](types/bots.md#sentinlinemessage) |
| `answerGuestQuery` | `guest_query_id`, `result`: answers in a chat the bot is not in | [SentInlineMessage](types/bots.md#sentinlinemessage) |
| `answerChatJoinRequestQuery` | `chat_join_request_query_id`, `result`: `approve`, `decline` or `queue` | `true` |
| `sendChatJoinRequestWebApp` | `chat_join_request_query_id`, `web_app_url`: asks something before somebody may join | `true` |
| `savePreparedInlineMessage` | `user_id`, `result`, `allow_user_chats`, `allow_bot_chats`, `allow_group_chats`, `allow_channel_chats` | [PreparedInlineMessage](types/bots.md#preparedinlinemessage) |
| `savePreparedKeyboardButton` | `user_id`, `button` | [PreparedKeyboardButton](types/bots.md#preparedkeyboardbutton) |

## Payments

For Telegram Stars the `currency` is `XTR`, `prices` has one part, and no `provider_token` is needed.

| Method | Parameters | Answer |
|---|---|---|
| `sendInvoice` | `chat_id`, `title`, `description`, `payload`, `currency`, `prices`: a list of `label` and `amount`; `provider_token`, `provider_data`, `start_parameter`, `max_tip_amount`, `suggested_tip_amounts`, `photo_url`, `photo_width`, `photo_height`, `photo_size`, `need_name`, `need_phone_number`, `need_email`, `need_shipping_address`, `send_phone_number_to_provider`, `send_email_to_provider`, `is_flexible` | [Message](types/messages.md#message) |
| `createInvoiceLink` | the same without `chat_id`; `subscription_period` for a subscription | text: the link |
| `refundStarPayment` | `user_id`, `telegram_payment_charge_id` from the message with `successful_payment` | `true` |
| `editUserStarSubscription` | `user_id`, `telegram_payment_charge_id`, `is_canceled` | `true` |

First the update `pre_checkout_query` comes and wants an answer, then a message with `successful_payment`.

## Commands and profile

`getMyName`, `setMyName` and the methods for the description take a `language_code` here, and `bot_user_id` for a bot this account manages. `setMyProfilePhoto` and `removeMyProfilePhoto` take `bot_user_id` too.

| Method | Parameters | Answer |
|---|---|---|
| `getMyCommands` | `scope`, `language_code` | list of [BotCommand](types/bots.md#botcommand) |
| `setMyCommands` | `commands`: a list of `command` and `description`; `scope`, `language_code` | `true` |
| `deleteMyCommands` | `scope`, `language_code` | `true` |
| `getChatMenuButton` | `chat_id` | [MenuButton](types/bots.md#menubutton) |
| `setChatMenuButton` | `chat_id`, `menu_button` | `true` |
| `getMyDefaultAdministratorRights` | `for_channels` | [ChatAdministratorRights](types/members.md#chatadministratorrights) |
| `setMyDefaultAdministratorRights` | `rights`, `for_channels` | `true` |
| `setUserEmojiStatus` | `user_id`, `emoji_status_custom_emoji_id`, `emoji_status_expiration_date` | `true` |
| `verifyUser`, `verifyChat` | `user_id` or `chat_id`, `custom_description` | `true` |
| `removeUserVerification`, `removeChatVerification` | `user_id` or `chat_id` | `true` |
| `setPassportDataErrors` | `user_id`, `errors` | `true` |

## Games

| Method | Parameters | Answer |
|---|---|---|
| `sendGame` | `chat_id`, `game_short_name` | [Message](types/messages.md#message) |
| `setGameScore` | `user_id`, `score`, `force`, `disable_edit_message`, and `chat_id` with `message_id`, or `inline_message_id` | [Message](types/messages.md#message), or `true` for `inline_message_id` |
| `getGameHighScores` | `user_id`, and `chat_id` with `message_id`, or `inline_message_id` | list of [GameHighScore](types/bots.md#gamehighscore) |

## Messages that are still being written

A bot can show a long answer while it is made. Send the text again and again with the same `draft_id`, in the end send it as a normal message.

| Method | Parameters | Answer |
|---|---|---|
| `sendMessageDraft` | `chat_id`, `draft_id`, `text`, `parse_mode`, `entities`, `message_thread_id`, `can_stop`, `keep_on_stop` | `true` |
| `sendRichMessageDraft` | the same with a `rich_message`, see [Rich messages](rich.md) | `true` |

With `can_stop=true` the reader can end it, that is the update `stopped_message_generation`.

## Messages only one person sees

Every method that sends takes `receiver_user_id`, or `callback_query_id` for whoever has pressed a button. Nobody else in the group sees the message then. The answer has an `ephemeral_message_id` for these methods:

| Method | Parameters | Answer |
|---|---|---|
| `editEphemeralMessageText` | `chat_id`, `receiver_user_id`, `ephemeral_message_id`, `text`, `parse_mode`, `entities`, `link_preview_options`, `reply_markup` | `true` |
| `editEphemeralMessageCaption` | the same with `caption`, `caption_entities`, `show_caption_above_media` | `true` |
| `editEphemeralMessageMedia` | the same with `media` | `true` |
| `editEphemeralMessageReplyMarkup` | only `reply_markup` | `true` |
| `deleteEphemeralMessage` | `chat_id`, `receiver_user_id`, `ephemeral_message_id` | `true` |

## Widgets

Small web pages inside a message or in the profile of the bot.

| Method | Parameters | Answer |
|---|---|---|
| `sendWidget` | `chat_id`, `html`, `width`, `height`, `public_data`, `chat_data`, `allow_queries`, `is_shared` | [Message](types/messages.md#message) |
| `sendSharedWidget` | `chat_id`, `widget_id`, `chat_data` | [Message](types/messages.md#message) |
| `editMessageWidgetData` | `chat_id`, `message_id`, `public_data`, `chat_data` | `true` |
| `editSharedWidgetData` | `widget_id`, `public_data`, `cache_time` | `true` |
| `answerWidgetQuery` | `widget_query_id`, `data` | `true` |
| `getWidgetQueryAnswer` | `chat_id`, `message_id`, `data`: asks the widget of a bot, for user accounts | [WidgetAnswer](types/bots.md#widgetanswer) |
| `setBotProfileWidgetData` | `public_data`, `cache_time` | `true` |
| `setBotProfileWidgetChatData` | `user_id`, `chat_data` | `true` |
| `getBotProfileWidgetData` | `user_id` of a bot | object |
| `getBotProfileWidgetQueryAnswer` | `user_id` of a bot, `data` | [WidgetAnswer](types/bots.md#widgetanswer) |

## Your own bots

For user accounts who own bots, and for bots that manage others.

| Method | Parameters | Answer |
|---|---|---|
| `getMyBots` | | list of [User](types/chats.md#user) |
| `checkBotUsername` | `username` | [AvailableName](types/chats.md#availablename) |
| `createBot` | `name`, `username`, `manager_bot_id`, `via_link` | [User](types/chats.md#user), the new bot |
| `setBotSettings` | `user_id` of the bot, and what changes: `supports_inline_queries`, `inline_placeholder`, `supports_inline_location`, `inline_feedback_share_denominator`, `can_join_groups`, `can_read_all_group_messages`, `can_connect_to_business`, `can_manage_bots`, `supports_guest_queries`, `supports_join_request_queries`, `has_topics_enabled`, `allows_users_to_create_topics`, `has_topic_sidebar`, `can_message_bots`, `callback_mode` | [User](types/chats.md#user) |
| `getManagedBotToken`, `replaceManagedBotToken` | `user_id` of the bot. The second one makes a new token, the old one no longer works | text: the token |
| `getManagedBotAccessSettings` | `user_id` of the bot | [BotAccess](types/bots.md#botaccess) |
| `setManagedBotAccessSettings` | `user_id` of the bot, `is_access_restricted`, `added_user_ids` | `true` |

## Business accounts

Somebody with a business account can let a bot answer for them. The bot gets the update `business_connection`, and gives its `id` as `business_connection_id` to every method that shall work for this account. New messages come as `business_message`.

| Method | Parameters | Answer |
|---|---|---|
| `getBusinessConnection` | `business_connection_id` | [BusinessConnection](types/business.md#businessconnection) |
| `readBusinessMessage` | `chat_id`, `message_id` | `true` |
| `deleteBusinessMessages` | `message_ids` | `true` |
| `setBusinessAccountName`, `setBusinessAccountBio`, `setBusinessAccountUsername` | `first_name` and `last_name`, `bio`, `username` | `true` |
| `setBusinessAccountProfilePhoto`, `removeBusinessAccountProfilePhoto` | `photo`, `is_public` | `true` |
| `setBusinessAccountGiftSettings` | `show_gift_button`, `accepted_gift_types` | `true` |
| `getBusinessAccountStarBalance` | | [StarAmount](types/account.md#staramount) |
| `transferBusinessAccountStars` | `star_count` | `true` |
| `getBusinessAccountGifts` | as `getMyGifts`, see [Gifts](money.md#gifts) | [OwnedGifts](types/money.md#ownedgifts) |
| `deleteBusinessAccountGift` | `owned_gift_id` | `true` |
| `postStory` | `content`, `active_period`, `caption`, `areas`, `post_to_chat_page`, `protect_content` | [Story](types/stories.md#story) |
| `repostStory` | `from_chat_id`, `from_story_id`, `active_period`, `post_to_chat_page`, `protect_content` | [Story](types/stories.md#story) |

And for the business account itself:

| Method | Parameters | Answer |
|---|---|---|
| `getBusinessConnections` | | list of [ConnectedBot](types/business.md#connectedbot) |
| `pauseBusinessBot` | `chat_id`, `is_paused` | `true` |
| `removeBusinessBotFromChat` | `chat_id` | `true` |
| `getBusinessChatLinks` | | list of [BusinessChatLink](types/business.md#businesschatlink) |
| `createBusinessChatLink` | `text`, `title`, `parse_mode`, `entities` | [BusinessChatLink](types/business.md#businesschatlink) |
| `editBusinessChatLink` | `business_chat_link`, `text`, `title`, `parse_mode`, `entities` | [BusinessChatLink](types/business.md#businesschatlink) |
| `deleteBusinessChatLink` | `business_chat_link` | `true` |

## Differences from the Bot API

* The `token` is the token of the bot, and works as `/bot<token>/method` too.
* What only user accounts can do (`getChats`, `searchMessages`, contacts, stories, …) answers 400 "only user accounts can use this method, not bots".
* A `file_id` of the same bot from the Bot API or from Pyrogram works here. A `file_id` from here does not work there.
