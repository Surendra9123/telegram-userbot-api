---
title: Rich messages
description: "Messages with headings, tables, lists, formulas, buttons and media between the text. How to write them: [Rich messages](../rich.md): RichMessage, RichBlock, RichListItem, RichCell, RichCaption, RichText, …"
parent: Types
nav_order: 13
generated: true
---

# Rich messages

Messages with headings, tables, lists, formulas, buttons and media between the text. How to write them: [Rich messages](../rich.md). A `?` means: the field is only there if there is something to say.

* [RichMessage](#richmessage)
* [RichBlock](#richblock)
* [RichListItem](#richlistitem)
* [RichCell](#richcell)
* [RichCaption](#richcaption)
* [RichText](#richtext)
* [RichButton](#richbutton)
* [FormattedText](#formattedtext)
{: .names }

## RichMessage

The content of a rich message.

| Field | Type | Meaning |
|---|---|---|
| `blocks` | list of [RichBlock](#richblock) | The parts, from top to bottom. |
| `is_rtl`? | true or false | It is written from right to left. |
| `is_partial`? | true or false | It is only the beginning. `getRichMessage` gets all of it. |
{: .fields }

**Part of** [Message](messages.md#message)

## RichBlock

One part of a rich message. Which fields it has depends on `type`.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `paragraph`, `heading`, `pre`, `footer`, `divider`, `mathematical_expression`, `anchor`, `list`, `blockquote`, `expandable_blockquote`, `pullquote`, `collage`, `slideshow`, `table`, `details`, `map`, `buttons`, `thinking`, `photo`, `video`, `animation`, `audio`, `voice_note`, `document` or `unsupported`. |
| `text`? | any value | The words: a text, a [RichText](#richtext), or a list of both. For `paragraph`, `heading`, `pre`, `footer`, `pullquote` and `thinking`. |
| `size`? | number | How large a heading is, from 1 (large) to 6. |
| `language`? | text | The programming language, for `pre`. |
| `expression`? | text | The formula, for `mathematical_expression`. |
| `name`? | text | The place links can lead to, for `anchor`. |
| `items`? | list of [RichListItem](#richlistitem) | The lines of a list. |
| `blocks`? | list of [RichBlock](#richblock) | The parts inside a quote, a collage, a slideshow or `details`. |
| `summary`? | any value | What is shown of `details` as long as they are closed. As `text`. |
| `is_open`? | true or false | The `details` are open. |
| `credit`? | any value | Who has said it, for quotes. As `text`. |
| `cells`? | list of lists of [RichCell](#richcell) | The rows of a table. |
| `is_bordered`? | true or false | The table has lines. |
| `is_striped`? | true or false | Every other row has another colour. |
| `is_compact`? | true or false | The table is narrow. |
| `location`? | [Location](media.md#location) | The place on a map. |
| `zoom`? | number | How large the map is shown. |
| `width`? | number | Width of the map. |
| `height`? | number | Height of the map. |
| `buttons`? | list of [RichButton](#richbutton) | The buttons of a row. |
| `align`? | text | Where the buttons stand: `left`, `center` or `right`. |
| `photo`? | list of [PhotoSize](media.md#photosize) | The photo in all its sizes. |
| `video`? | [Video](media.md#video) | The video. |
| `animation`? | [Animation](media.md#animation) | The GIF. |
| `audio`? | [Audio](media.md#audio) | The piece of music. |
| `voice_note`? | [Voice](media.md#voice) | The voice message. |
| `document`? | [Document](media.md#document) | The file. |
| `has_spoiler`? | true or false | The media is hidden until it is touched. |
| `caption`? | any value | A [RichCaption](#richcaption) under the media. For a table the words above it, as `text`. |
{: .fields }

**Part of** [RichMessage](#richmessage), [RichListItem](#richlistitem)

## RichListItem

One line of a list.

| Field | Type | Meaning |
|---|---|---|
| `label` | text | What stands in front of it, such as `•` or `3.`. |
| `blocks` | list of [RichBlock](#richblock) | What is in it. |
| `value`? | number | Its number. |
| `type`? | text | How the number is written: `1`, `a`, `A`, `i` or `I`. |
| `has_checkbox`? | true or false | It has a box to tick. |
| `is_checked`? | true or false | The box is ticked. |
{: .fields }

**Part of** [RichBlock](#richblock)

## RichCell

One field of a table.

| Field | Type | Meaning |
|---|---|---|
| `text`? | any value | The words: a text, a [RichText](#richtext), or a list of both. |
| `is_header`? | true or false | It belongs to the head of the table. |
| `align` | text | `left`, `center` or `right`. |
| `valign` | text | `top`, `middle` or `bottom`. |
| `colspan`? | number | How many columns it takes. |
| `rowspan`? | number | How many rows it takes. |
{: .fields }

**Part of** [RichBlock](#richblock)

## RichCaption

The words under media.

| Field | Type | Meaning |
|---|---|---|
| `text` | any value | The words: a text, a [RichText](#richtext), or a list of both. |
| `credit`? | any value | Whose work it is. |
{: .fields }

## RichText

Words that are more than plain text. Which fields it has depends on `type`.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `bold`, `italic`, `underline`, `strikethrough`, `spoiler`, `subscript`, `superscript`, `marked`, `code`, `mention`, `hashtag`, `cashtag`, `bot_command`, `bank_card_number`, `ton_address`, `email_address`, `phone_number`, `url`, `text_mention`, `date_time`, `custom_emoji`, `mathematical_expression`, `button`, `anchor`, `anchor_link`, `reference`, `reference_link` or `diff`. |
| `text`? | any value | The words inside: a text, a RichText, or a list of both. |
| `url`? | text | Where a `url` leads. |
| `email_address`? | text | The mail address. |
| `phone_number`? | text | The phone number. |
| `username`? | text | The name of a `mention`, without `@`. |
| `hashtag`? | text | The `hashtag`, without `#`. |
| `cashtag`? | text | The `cashtag`, without `$`. |
| `bot_command`? | text | The command, without `/`. |
| `bank_card_number`? | text | The number of the card. |
| `address`? | text | The address, for `ton_address`. |
| `user`? | [User](chats.md#user) | Who is meant by a `text_mention`. |
| `unix_time`? | number | The moment a `date_time` shows. |
| `date_time_format`? | text | How it is written. |
| `custom_emoji_id`? | text | Number of the custom emoji. |
| `alternative_text`? | text | The emoji shown instead of a `custom_emoji`. |
| `expression`? | text | The formula. |
| `button`? | [RichButton](#richbutton) | The button. |
| `name`? | text | The name of an `anchor` or `reference`. |
| `anchor_name`? | text | Where an `anchor_link` leads. |
| `reference_name`? | text | Where a `reference_link` leads. |
| `old_text`? | any value | What stood there before, for `diff`. |
{: .fields }

## RichButton

A button inside the text. What it does is said as in [Button](buttons.md#button)

| Field | Type | Meaning |
|---|---|---|
| `text` | any value | What is written on it: a text, a [RichText](#richtext), or a list of both. |
| `style`? | text | `primary`, `danger`, `success` or `link`. |
| `url`? | text | Opens this address. |
| `callback_data`? | text | Sends this to the bot. |
| `callback_data_base64`? | text | The same, if the data is not text. |
| `web_app`? | [ButtonLink](buttons.md#buttonlink) | Opens this web app. |
| `login_url`? | [ButtonLink](buttons.md#buttonlink) | Opens this address and logs in there with Telegram. |
| `switch_inline_query`? | text | Asks for a chat and puts the name of the bot and this text into it. |
| `switch_inline_query_current_chat`? | text | The same in this chat. |
| `switch_inline_query_chosen_chat`? | [ChosenChat](buttons.md#chosenchat) | The same, but only some kinds of chats can be chosen. |
| `copy_text`? | [ButtonText](buttons.md#buttontext) | Copies this text. |
| `callback_game`? | object | Starts a game. |
| `pay`? | true or false | Pays. |
| `disabled`? | object | It cannot be pressed. |
{: .fields }

**Part of** [RichBlock](#richblock), [RichText](#richtext)

## FormattedText

A text, and what is bold or a link in it.

| Field | Type | Meaning |
|---|---|---|
| `text` | text | The text. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
{: .fields }

**Answer of** [`composeText`](../user-methods.md#people-and-messages), [`fixText`](../user-methods.md#people-and-messages), [`summarizeMessage`](../user-methods.md#people-and-messages)

```json
{
  "text": "Hello"
}
```

