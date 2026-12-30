---
title: Bots
about: Buttons, inline mode, payments, business accounts and the other things only bots can do.
---

A bot works like an account: it logs in once, then the same methods and updates are there for it. It speaks to Telegram directly, no Bot API server is needed.

```python
app = Client("my_bot", bot_token="123456:AbC…")
```

```js
const app = new Client("my_bot", { botToken: "123456:AbC…" });
```

::: languages
Give the token of the bot when you [log in](guide:login), by hand or with `bot_token`:

```bash
./userbot_api login my_data
curl -s localhost:8090/login -d bot_token=123456:AbC…
```
:::

::: warning
Do not run a bot here and somewhere else at the same time. Telegram gives every update to only one of them.
:::

::: python
A bot written for Pyrogram or Kurigram can stay as it is, see [Pyrogram and Kurigram](guide:pyrogram).
:::

## Buttons

`reply_markup` works in every method that sends or changes a message, as in the Bot API: `inline_keyboard`, `keyboard`, `remove_keyboard` and `force_reply`. The colour of a button is its `style`: `primary`, `success` or `danger`.

```python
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
```

```js
app.onMessage(filters.command("start"), async (message) => {
  await message.reply("Pizza or pasta?", { reply_markup: { inline_keyboard: [[
    { text: "Pizza", callback_data: "pizza", style: "success" },
    { text: "Pasta", callback_data: "pasta" },
  ]] } });
});

app.onCallbackQuery(async (query) => {
  await query.answer("Good choice");
  await query.editText(`You get ${query.data}.`);
});
```

::: languages
```call
sendMessage {"chat_id": 1234567, "text": "Pizza or pasta?", "reply_markup": {"inline_keyboard": [[{"text": "Pizza", "callback_data": "pizza", "style": "success"}, {"text": "Pasta", "callback_data": "pasta"}]]}}
```

When somebody presses a button, the update {on callback_query} comes. Answer it, or the button keeps showing a clock:

```call
answerCallbackQuery {"callback_query_id": "5302118238427489021", "text": "Good choice"}
```
:::

A message that was sent in inline mode has no chat for the bot. The `edit…` methods take `inline_message_id` instead of `chat_id` and `message_id` then, and answer {true}.

## Inline mode

Somebody writes `@your_bot` and a few words in any chat. The bot gets {on inline_query} and answers with {answerInlineQuery}:

```call
answerInlineQuery {"inline_query_id": "5302118238427489022", "results": [{"type": "article", "id": "1", "title": "Berlin", "input_message_content": {"message_text": "Sunny, 21 °C"}}]}
```

## Payments

For Telegram Stars the `currency` is `XTR`, `prices` has one part, and no `provider_token` is needed:

```call
sendInvoice {"chat_id": 1234567, "title": "Coffee", "description": "One cup", "payload": "coffee-17", "currency": "XTR", "prices": [{"label": "Coffee", "amount": 50}]}
```

1. {on pre_checkout_query} comes and wants an answer within 10 seconds: {answerPreCheckoutQuery}.
2. A message with `successful_payment` comes. Now it is paid.

{refundStarPayment} gives the Stars back. {createInvoiceLink} makes a link instead of a message, also for a subscription.

## A long answer while it is made

A bot can show a message while it is still being written. Call {sendMessageDraft} again and again with the same `draft_id` and more text. In the end, send it as a normal message. With `can_stop` the reader can end it: that is the update {on stopped_message_generation}.

## Messages only one person sees

Every method that sends takes `receiver_user_id`, or `callback_query_id` for whoever has pressed a button. Nobody else in the group sees the message then. The answer has an `ephemeral_message_id` for {editEphemeralMessageText}, {deleteEphemeralMessage} and the others of that kind.

## Business accounts

Somebody with a business account can let a bot answer for them. The bot gets {on business_connection}, and gives its `id` as `business_connection_id` to every method that shall work for this account. New messages come as {on business_message}. All methods for it are under [Business accounts](page:methods#business).

## Widgets

A widget is a small web page inside a message or in the profile of the bot. {sendWidget} sends one, {on widget_query} comes when it asks for data, and {answerWidgetQuery} answers.

## Your own bots

A user account can see, create and set up its bots: {getMyBots}, {createBot} and {setBotSettings}. The rest is under [Set up bots](page:methods#setbots).

## Differences from the Bot API

* What only user accounts can do, such as {getChats} or {searchMessages}, answers "only user accounts can use this method, not bots".
* A `file_id` of the same bot from the Bot API or from Pyrogram works here. A `file_id` from here does not work there.
