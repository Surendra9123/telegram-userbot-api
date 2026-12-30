---
title: Call methods
about: Send texts and files, read chats, and what methods take and answer.
for: packages
---

Every [method](page:methods) is a function of the client:

```call
sendMessage {"chat_id": "me", "text": "Hello"}
sendMessage {"chat_id": "@friend", "text": "<b>Bold</b> and <a href='https://example.com'>a link</a>", "parse_mode": "HTML"}
sendPhoto {"chat_id": "@friend", "photo": "cat.jpg", "caption": "My cat"}
```

::: python
What a method always needs can be written without its name. Everything else is given by its name.
:::

::: javascript
First come the values a method always needs, then an object with everything else.
:::

## Chats and people

| Written as | Who it is |
|---|---|
| `"me"` | The chat with yourself, "Saved Messages". |
| `"@username"` | A person, a bot, a group or a channel. |
| `"https://t.me/telegram"` | The same as a link. |
| `1234567` | A person by number. |
| `-1001234567890` | A group or channel by number. |

An account can write to chats in its list, to people it has already exchanged messages with, and to everybody with a `@username`. [Why numbers sometimes do not work](guide:access-hashes)

## Files

::: python
```python
app.send_photo("me", "cat.jpg")                        # a path
app.send_photo("me", "https://example.com/cat.jpg")    # an address on the web
app.send_document("me", b"some text")                  # bytes or an open file
app.send_photo("me", message.photo[-1].file_id)        # a file Telegram already has
```
:::

::: javascript
```js
await app.sendPhoto("me", "cat.jpg"); // a path
await app.sendPhoto("me", "https://example.com/cat.jpg"); // an address on the web
const notes = { data: Buffer.from("some text"), name: "notes.txt" };
await app.sendDocument("me", notes);                             // a Buffer with a name
await app.sendPhoto("me", message.photo.at(-1).file_id); // a file Telegram already has
```
:::

More about it is under [Files](guide:files).

## What comes back

The answer is an object with the [types](page:types) explained here:

```python
message = app.send_message("me", "Hello")
print(message.message_id, message.chat.type)
print(message)
```

```js
const message = await app.sendMessage("me", "Hello");
console.log(message.message_id, message.chat.type);
console.log(message);
```

The last line shows everything that is in it. The names are those of the Bot API. {{Only `from` is called `from_user`. What is missing is `None`.||What is missing is `undefined`.}}

A message can do things itself: `{{message.reply("Hi")||message.reply("Hi")}}`, `{{message.delete()||message.delete()}}`, `{{message.forward("me")||message.forward("me")}}`. All of them are listed under {Message}. A chat, a person, a story and a call have such methods too, for example `message.chat.mute()` or `{{message.from_user.block()||message.from.block()}}`.

## Start and stop

The first call starts the client. End it when you are done:

```python
with app:
    app.send_message("me", "Hello")
```

```js
await app.run(async (app) => {
  await app.sendMessage("me", "Hello");
});
```

{{Without `with`, `app.stop()` ends it.||Without `run`, `await app.stop()` ends it.}}

## Read chats

```python
for message in app.history("@telegram", limit=200):
    print(message.date, message.text)

for message in app.search("@telegram", "premium", limit=20):
    print(message.id, message.text)

for one in app.chats():
    print(one.chat.id, one.chat.full_name)

for member in app.members("@my_group"):
    print(member.user.full_name)
```

```js
for await (const message of app.history("@telegram", { limit: 200 })) {
  console.log(message.date, message.text);
}

const wanted = { chat_id: "@telegram", query: "premium", limit: 20 };
for await (const message of app.search(wanted)) {
  console.log(message.id, message.text);
}

for await (const one of app.chats()) console.log(one.chat.id, one.chat.fullName);

for await (const member of app.members("@my_group")) console.log(member.user.fullName);
```

They fetch page by page. Without `limit` they go on to the end.

## Telegram's own methods

Everything Telegram's apps can do is a [method of Telegram itself](raw:). `invoke` calls it:

```call
raw/messages.getHistory {"peer": "@telegram", "limit": 3}
```
