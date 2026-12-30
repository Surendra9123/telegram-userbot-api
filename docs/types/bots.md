---
title: Bots
description: "What only a bot gets: questions, payments, and its settings. A bot logs in with its token, see [Bots](../bots.md): CallbackQuery, InlineQuery, ChosenInlineResult, SuccessfulPayment, PreCheckoutQuery, ShippingQuery, …"
parent: Types
nav_order: 9
generated: true
---

# Bots

What only a bot gets: questions, payments, and its settings. A bot logs in with its token, see [Bots](../bots.md). A `?` means: the field is only there if there is something to say.

* [CallbackQuery](#callbackquery)
* [InlineQuery](#inlinequery)
* [ChosenInlineResult](#choseninlineresult)
* [SuccessfulPayment](#successfulpayment)
* [PreCheckoutQuery](#precheckoutquery)
* [ShippingQuery](#shippingquery)
* [OrderInfo](#orderinfo)
* [ShippingAddress](#shippingaddress)
* [PurchasedPaidMedia](#purchasedpaidmedia)
* [BotSubscription](#botsubscription)
* [BotCommand](#botcommand)
* [MenuButton](#menubutton)
* [GameHighScore](#gamehighscore)
* [SentInlineMessage](#sentinlinemessage)
* [PreparedInlineMessage](#preparedinlinemessage)
* [PreparedKeyboardButton](#preparedkeyboardbutton)
* [WebAppData](#webappdata)
* [WriteAccessAllowed](#writeaccessallowed)
* [UsersShared](#usersshared)
* [SharedUser](#shareduser)
* [ChatShared](#chatshared)
* [ManagedBotCreated](#managedbotcreated)
* [ManagedBotUpdated](#managedbotupdated)
* [BotAccess](#botaccess)
* [StoppedGeneration](#stoppedgeneration)
* [WidgetQuery](#widgetquery)
* [WidgetAnswer](#widgetanswer)
* [PassportData](#passportdata)
* [PassportCredentials](#passportcredentials)
* [PassportElement](#passportelement)
* [PassportFile](#passportfile)
{: .names }

## CallbackQuery

A button was pressed.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `answerCallbackQuery`. |
| `from` | [User](chats.md#user) | Who has pressed it. |
| `data`? | text | The `callback_data` of the button. |
| `data_base64`? | text | The same, if it is not text. |
| `message`? | [Message](messages.md#message) | The message with the button. If the program has not seen it since its start, only `message_id`, `chat` and `date: 0`. |
| `inline_message_id`? | text | The message with the button, if it was sent in inline mode. |
| `chat_instance` | text | Always the same for the same chat. |
| `game_short_name`? | text | The game that shall be opened. |
{: .fields }

**Update** `callback_query`

```json
{
  "id": "5302118238427489021",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "data": "yes",
  "chat_instance": "-3012473829103847562"
}
```

## InlineQuery

Somebody asks in inline mode.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `answerInlineQuery`. |
| `from` | [User](chats.md#user) | Who. |
| `query` | text | What they have written. |
| `offset` | text | The `next_offset` of your last answer, empty at the beginning. |
| `chat_type`? | text | Where they are writing: `sender` (with the bot), `private`, `group`, `supergroup` or `channel`. |
| `location`? | [Location](media.md#location) | Where they are, if the bot asks for that. |
{: .fields }

**Update** `inline_query`

```json
{
  "id": "5302118238427489022",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "query": "weather berlin",
  "offset": ""
}
```

## ChosenInlineResult

Somebody has sent a result of the inline mode. Only if @BotFather has switched that on.

| Field | Type | Meaning |
|---|---|---|
| `result_id` | text | Which one. |
| `from` | [User](chats.md#user) | Who. |
| `query` | text | What they have written. |
| `inline_message_id`? | text | The message, if it has buttons. With it the message can be changed. |
| `location`? | [Location](media.md#location) | Where they are, if the bot asks for that. |
{: .fields }

**Update** `chosen_inline_result`

```json
{
  "result_id": "0",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "query": "weather berlin",
  "inline_message_id": "AgAAAL4SAAAB2wQABWx5"
}
```

## SuccessfulPayment

A bill was paid.

| Field | Type | Meaning |
|---|---|---|
| `currency` | text | The currency, `XTR` for Telegram Stars. |
| `total_amount` | number | How much, in the smallest unit of the currency. |
| `invoice_payload`? | text | The `payload` of the bill. Only for the bot. |
| `telegram_payment_charge_id`? | text | Number of the payment, for `refundStarPayment`. |
| `provider_payment_charge_id`? | text | Its number at the company that has taken the money. |
| `shipping_option_id`? | text | The delivery that was chosen. |
| `order_info`? | [OrderInfo](#orderinfo) | Name and address. |
| `subscription_expiration_date`? | number | Until when a subscription is paid. |
| `is_recurring`? | true or false | It is for a subscription. |
| `is_first_recurring`? | true or false | It is the first one for it. |
{: .fields }

**Part of** [Message](messages.md#message)

## PreCheckoutQuery

Somebody wants to pay. Answer with `answerPreCheckoutQuery` within 10 seconds.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `answerPreCheckoutQuery`. |
| `from` | [User](chats.md#user) | Who. |
| `currency` | text | The currency, `XTR` for Telegram Stars. |
| `total_amount` | number | How much, in the smallest unit of the currency. |
| `invoice_payload` | text | The `payload` of the bill. |
| `shipping_option_id`? | text | The delivery that was chosen. |
| `order_info`? | [OrderInfo](#orderinfo) | Name and address. |
{: .fields }

**Update** `pre_checkout_query`

```json
{
  "id": "5302118238427489023",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "currency": "XTR",
  "total_amount": 50,
  "invoice_payload": "coffee-17"
}
```

## ShippingQuery

Somebody has entered an address.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `answerShippingQuery`. |
| `from` | [User](chats.md#user) | Who. |
| `invoice_payload` | text | The `payload` of the bill. |
| `shipping_address` | [ShippingAddress](#shippingaddress) | The address. |
{: .fields }

**Update** `shipping_query`

```json
{
  "id": "5302118238427489024",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "invoice_payload": "coffee-17",
  "shipping_address": {"country_code": "DE", "state": "Berlin", "city": "Berlin", "street_line1": "Hauptstraße 1", "street_line2": "", "post_code": "10827"}
}
```

## OrderInfo

Name and address for a delivery.

| Field | Type | Meaning |
|---|---|---|
| `name`? | text | The name. |
| `phone_number`? | text | The phone number. |
| `email`? | text | The mail address. |
| `shipping_address`? | [ShippingAddress](#shippingaddress) | The address. |
{: .fields }

**Part of** [SuccessfulPayment](#successfulpayment), [PreCheckoutQuery](#precheckoutquery)

## ShippingAddress

An address.

| Field | Type | Meaning |
|---|---|---|
| `country_code` | text | The country in two letters. |
| `state` | text | The state or region. |
| `city` | text | The city. |
| `street_line1` | text | Street and number. |
| `street_line2` | text | The rest of it. |
| `post_code` | text | The post code. |
{: .fields }

**Part of** [ShippingQuery](#shippingquery), [OrderInfo](#orderinfo)

## PurchasedPaidMedia

Somebody has bought photos or videos of the bot.

| Field | Type | Meaning |
|---|---|---|
| `from` | [User](chats.md#user) | Who. |
| `paid_media_payload` | text | The `payload` it was sent with. |
{: .fields }

**Update** `purchased_paid_media`

```json
{
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "paid_media_payload": "holiday-photos"
}
```

## BotSubscription

A subscription of the bot has changed.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Whose. |
| `invoice_payload` | text | The `payload` of the bill. |
| `state` | text | `active`, `canceled` or `failed` (it could not be paid) |
{: .fields }

**Update** `subscription`

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "invoice_payload": "coffee-17",
  "state": "active"
}
```

## BotCommand

A command in the menu of a bot.

| Field | Type | Meaning |
|---|---|---|
| `command` | text | The command, without `/`. |
| `description` | text | What it does. |
{: .fields }

**Answer of** [`getMyCommands`](../bots.md#commands-and-profile) (a list)

```json
{
  "command": "start",
  "description": "Begin"
}
```

## MenuButton

The button beside the text field.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `commands`, `web_app` or `default`. |
| `text`? | text | What is written on it, for `web_app`. |
| `web_app`? | [ButtonLink](buttons.md#buttonlink) | What it opens, for `web_app`. |
{: .fields }

**Answer of** [`getChatMenuButton`](../bots.md#commands-and-profile)

```json
{
  "type": "commands"
}
```

## GameHighScore

One line of the best players of a game.

| Field | Type | Meaning |
|---|---|---|
| `position` | number | The place. |
| `user` | [User](chats.md#user) | Who. |
| `score` | number | How many points. |
{: .fields }

**Answer of** [`getGameHighScores`](../bots.md#games) (a list)

```json
{
  "position": 1,
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "score": 420
}
```

## SentInlineMessage

A message that was sent for somebody.

| Field | Type | Meaning |
|---|---|---|
| `inline_message_id`? | text | Its number, if it has buttons. |
{: .fields }

**Answer of** [`answerWebAppQuery`](../bots.md#answers-to-questions), [`answerGuestQuery`](../bots.md#answers-to-questions)

```json
{
  "inline_message_id": "AgAAAL4SAAAB2wQABWx5"
}
```

## PreparedInlineMessage

A message somebody can send from a web app.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to the web app. |
| `expiration_date` | number | How long it can be used. |
{: .fields }

**Answer of** [`savePreparedInlineMessage`](../bots.md#answers-to-questions)

```json
{
  "id": "BQADAgAD…",
  "expiration_date": 1801008000
}
```

## PreparedKeyboardButton

A button a web app can use.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to the web app. |
{: .fields }

**Answer of** [`savePreparedKeyboardButton`](../bots.md#answers-to-questions)

```json
{
  "id": "BQADAgAE…"
}
```

## WebAppData

What a web app has sent to the bot.

| Field | Type | Meaning |
|---|---|---|
| `data` | text | The data. |
| `button_text` | text | What was written on the button that has opened it. |
{: .fields }

**Part of** [Message](messages.md#message)

## WriteAccessAllowed

A bot may write now.

| Field | Type | Meaning |
|---|---|---|
| `from_request`? | true or false | The web app has asked for it. |
| `from_attachment_menu`? | true or false | It was added to the attachment menu. |
| `web_app_name`? | text | The web app that was opened. |
{: .fields }

**Part of** [Message](messages.md#message)

## UsersShared

People were chosen with a button.

| Field | Type | Meaning |
|---|---|---|
| `request_id` | number | The number from the button. |
| `users` | list of [SharedUser](#shareduser) | Who. |
{: .fields }

**Part of** [Message](messages.md#message)

## SharedUser

Somebody who was chosen.

| Field | Type | Meaning |
|---|---|---|
| `user_id` | number | The number of the account. |
| `first_name`? | text | First name. |
| `last_name`? | text | Last name. |
| `username`? | text | The name in `t.me/name`, without `@`. |
{: .fields }

**Part of** [UsersShared](#usersshared)

## ChatShared

A chat was chosen with a button.

| Field | Type | Meaning |
|---|---|---|
| `request_id` | number | The number from the button. |
| `chat_id` | number | Its number. |
| `title`? | text | Its name. |
| `username`? | text | The name in `t.me/name`, without `@`. |
{: .fields }

**Part of** [Message](messages.md#message)

## ManagedBotCreated

A bot was made that this bot manages.

| Field | Type | Meaning |
|---|---|---|
| `bot` | [User](chats.md#user) | The new bot. |
{: .fields }

**Part of** [Message](messages.md#message)

## ManagedBotUpdated

A bot this bot manages was made or changed.

| Field | Type | Meaning |
|---|---|---|
| `user` | [User](chats.md#user) | Whose bot it is. |
| `bot` | [User](chats.md#user) | The bot. |
{: .fields }

**Update** `managed_bot`

```json
{
  "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "bot": {"id": 1234567, "is_bot": false, "first_name": "Anna"}
}
```

## BotAccess

Who can use a bot.

| Field | Type | Meaning |
|---|---|---|
| `is_access_restricted` | true or false | Not everybody. |
| `added_users` | list of [User](chats.md#user) | These people can. |
{: .fields }

**Answer of** [`getManagedBotAccessSettings`](../bots.md#your-own-bots)

```json
{
  "is_access_restricted": false,
  "added_users": [{"id": 1234567, "is_bot": false, "first_name": "Anna"}]
}
```

## StoppedGeneration

Somebody does not want to see the rest of a message that is being written.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](chats.md#chat) | Where. |
| `draft_id` | number | The number from `sendMessageDraft`. |
| `message_thread_id`? | number | In which topic. |
{: .fields }

**Update** `stopped_message_generation`

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "draft_id": 7
}
```

## WidgetQuery

A widget asks for data.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `answerWidgetQuery` as `widget_query_id`. |
| `from` | [User](chats.md#user) | Who. |
| `type` | object | What it wants. `type` is `data`, `sign_data` or `sent_transaction`. |
| `data` | text | What it sends. |
| `chat`? | [Chat](chats.md#chat) | Where. |
| `message_id`? | number | In which message. |
| `inline_message_id`? | text | In which message, if it was sent in inline mode. |
| `chat_instance`? | text | Always the same for the same chat. |
| `chat_type`? | text | Where the message is, for one that was sent in inline mode. |
| `widget_id`? | text | Number of a shared widget. |
{: .fields }

**Update** `widget_query`, `shared_widget_query`

```json
{
  "id": "5302118238427489025",
  "from": {"id": 1234567, "is_bot": false, "first_name": "Anna"},
  "type": {"type": "data"},
  "data": "{\"page\":2}"
}
```

## WidgetAnswer

What a bot has answered to a widget.

| Field | Type | Meaning |
|---|---|---|
| `data`? | text | The data. |
{: .fields }

**Answer of** [`getWidgetQueryAnswer`](../bots.md#widgets), [`getBotProfileWidgetQueryAnswer`](../bots.md#widgets)

```json
{
  "data": "{\"rows\":[]}"
}
```

## PassportData

Papers from Telegram Passport. How to read them is in Telegram's own [documentation](https://core.telegram.org/passport)

| Field | Type | Meaning |
|---|---|---|
| `data` | list of [PassportElement](#passportelement) | The papers. |
| `credentials` | [PassportCredentials](#passportcredentials) | The keys for them, encrypted for the bot. |
{: .fields }

**Part of** [Message](messages.md#message)

## PassportCredentials

The keys for the papers.

| Field | Type | Meaning |
|---|---|---|
| `data` | text | Encrypted data, as base64. |
| `hash` | text | Its hash, as base64. |
| `secret` | text | The key to it, encrypted with the public key of the bot, as base64. |
{: .fields }

**Part of** [PassportData](#passportdata)

## PassportElement

One paper.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `personal_details`, `passport`, `driver_license`, `identity_card`, `internal_passport`, `address`, `utility_bill`, `bank_statement`, `rental_agreement`, `passport_registration`, `temporary_registration`, `phone_number` or `email`. |
| `hash` | text | Its hash, for `setPassportDataErrors`. |
| `data`? | text | Encrypted data, as base64. |
| `phone_number`? | text | The phone number. |
| `email`? | text | The mail address. |
| `front_side`? | [PassportFile](#passportfile) | The front. |
| `reverse_side`? | [PassportFile](#passportfile) | The back. |
| `selfie`? | [PassportFile](#passportfile) | A photo of the person with it. |
| `files`? | list of [PassportFile](#passportfile) | The pages. |
| `translation`? | list of [PassportFile](#passportfile) | The pages of a translation. |
{: .fields }

**Part of** [PassportData](#passportdata)

## PassportFile

A page of a paper.

| Field | Type | Meaning |
|---|---|---|
| `file_unique_id` | text | Its number. |
| `file_size` | number | Size in bytes. |
| `file_date` | number | When it was added. |
{: .fields }

**Part of** [PassportElement](#passportelement)

