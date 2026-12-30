---
title: Buttons and bots
description: "Buttons under messages, and what the bots behind them answer: ReplyMarkup, ReplyKeyboard, Button, ChosenChat, ButtonLink, ButtonText, …"
parent: Types
nav_order: 2
generated: true
---

# Buttons and bots

Buttons under messages, and what the bots behind them answer. A `?` means: the field is only there if there is something to say.

* [ReplyMarkup](#replymarkup)
* [ReplyKeyboard](#replykeyboard)
* [Button](#button)
* [ChosenChat](#chosenchat)
* [ButtonLink](#buttonlink)
* [ButtonText](#buttontext)
* [Clicked](#clicked)
* [InlineResults](#inlineresults)
* [InlineResult](#inlineresult)
* [WebAppUrl](#webappurl)
{: .names }

## ReplyMarkup

The buttons under a message.

| Field | Type | Meaning |
|---|---|---|
| `inline_keyboard` | rows of [Button](#button) | Rows of buttons, from top to bottom. |
{: .fields }

**Part of** [Message](messages.md#message)

## ReplyKeyboard

The keyboard of a bot. A button of it sends its text.

| Field | Type | Meaning |
|---|---|---|
| `keyboard`? | rows of [Button](#button) | Rows of buttons, from top to bottom. |
| `remove_keyboard`? | true or false | The keyboard is taken away. |
| `force_reply`? | true or false | The app opens an answer to this message. |
| `resize_keyboard`? | true or false | It is only as high as it needs to be. |
| `one_time_keyboard`? | true or false | It is hidden after a button was pressed. |
| `is_persistent`? | true or false | It is always shown. |
| `selective`? | true or false | Only some people see it. |
| `input_field_placeholder`? | text | What is written in the empty text field. |
{: .fields }

**Part of** [Message](messages.md#message)

## Button

A button. Beside `text` it has one more field that says what it does. [clickButton](../user-methods.md#using-bots) presses it.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | What is written on it. |
| `url`? | text | Opens this address. |
| `callback_data`? | text | Sends this to the bot. |
| `callback_data_base64`? | text | The same, if the data is not text. |
| `web_app`? | [ButtonLink](#buttonlink) | Opens this web app, see `getWebAppUrl`. |
| `login_url`? | [ButtonLink](#buttonlink) | Opens this address and logs in there with Telegram. |
| `switch_inline_query`? | text | Asks for a chat and puts the name of the bot and this text into it. |
| `switch_inline_query_current_chat`? | text | The same in this chat. |
| `switch_inline_query_chosen_chat`? | [ChosenChat](#chosenchat) | The same, but only some kinds of chats can be chosen. |
| `copy_text`? | [ButtonText](#buttontext) | Copies this text. |
| `callback_game`? | object | Starts a game. An empty object. |
| `pay`? | true or false | Pays. |
| `request_contact`? | true or false | Sends your phone number. |
| `request_location`? | true or false | Sends where you are. |
| `style`? | text | Its colour: `primary`, `danger` or `success`. |
| `icon_custom_emoji_id`? | text | The custom emoji in front of the text. |
| `disabled`? | object | It cannot be pressed. An empty object. |
{: .fields }

**Part of** [ReplyMarkup](#replymarkup), [ReplyKeyboard](#replykeyboard), [Clicked](#clicked)

## ChosenChat

Which chats can be chosen after a button was pressed.

| Field | Type | Meaning |
|---|---|---|
| `query` | text | The text that is put there after the name of the bot. |
| `allow_user_chats`? | true or false | Chats with people. |
| `allow_bot_chats`? | true or false | Chats with bots. |
| `allow_group_chats`? | true or false | Groups. |
| `allow_channel_chats`? | true or false | Channels. |
{: .fields }

**Part of** [Button](#button), [RichButton](rich.md#richbutton)

## ButtonLink

The address behind a button.

| Field | Type | Meaning |
|---|---|---|
| `url` | text | The address. |
{: .fields }

**Part of** [Button](#button), [MenuButton](bots.md#menubutton), [RichButton](rich.md#richbutton)

## ButtonText

The text a button copies.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | The text. |
{: .fields }

**Part of** [Button](#button), [RichButton](rich.md#richbutton)

## Clicked

What happened after a button was pressed.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | What the button does: `callback`, `message` (its text was sent), `url`, `login_url`, `web_app`, `switch_inline_query`, `copy_text`, `pay` or `unknown`. Except for the first two nothing has happened yet, `button` has the address or the text. |
| `button`? | [Button](#button) | The button. Missing if it was pressed by its `callback_data`. |
| `text`? | text | What the bot answers, for `callback`. |
| `show_alert`? | true or false | The bot wants the answer to be shown in a window, for `callback`. |
| `url`? | text | The bot wants this address to be opened, for `callback`. |
| `message`? | [Message](messages.md#message) | The message that was sent, for `message`. |
{: .fields }

**Answer of** [`clickButton`](../user-methods.md#using-bots)

```json
{
  "type": "callback",
  "button": {"text": "Yes", "callback_data": "yes"},
  "text": "Thank you"
}
```

## InlineResults

What a bot offers in inline mode.

| Field | Type | Meaning |
|---|---|---|
| `query_id` | text | Give this to `sendInlineBotResult`. |
| `results` | list of [InlineResult](#inlineresult) | The results. |
| `next_offset`? | text | Give this as `offset` to get more. |
{: .fields }

**Answer of** [`getInlineBotResults`](../user-methods.md#using-bots)

```json
{
  "query_id": "812736418273",
  "results": [{"id": "0", "type": "article", "title": "Berlin", "description": "Sunny, 21 °C"}]
}
```

## InlineResult

One thing a bot offers in inline mode.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Give this to `sendInlineBotResult` as `result_id`. |
| `type` | text | `article`, `photo`, `gif`, `video`, `sticker`, …. |
| `title`? | text | The headline. |
| `description`? | text | The line below it. |
| `url`? | text | The address it leads to. |
| `message_text`? | text | The text that would be sent. |
{: .fields }

**Part of** [InlineResults](#inlineresults)

## WebAppUrl

The address of a web app.

| Field | Type | Meaning |
|---|---|---|
| `url` | text | The address, **with your login for this app**. Keep it to yourself. |
| `date` | number | When it was made. It is only good for a short time. |
{: .fields }

**Answer of** [`getWebAppUrl`](../user-methods.md#using-bots)

```json
{
  "url": "https://example.com/app#tgWebAppData=…",
  "date": 1798416000
}
```

