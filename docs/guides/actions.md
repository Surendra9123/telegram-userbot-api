---
title: Actions
about: Simple things without a function. They run inside the program, so nothing answers faster.
for: packages
---

Many handlers do only one simple thing. Then no function is needed. Write what should happen behind the filters:

```python
app.on_message(filters.me & filters.command("ping")).reply("pong")

app.on_message(filters.chat("@news") & filters.contains(["sale", "discount"])).forward("me")

app.on_chat_join_request(filters.chat("@group")).approve().send("Hello, {from.first_name}!")

app.on_call().decline().send("I cannot talk now, please write to me.")

app.on_album(filters.chat("@photos")).copy(["@backup", "me"])
```

```js
app.onMessage(filters.me, filters.command("ping")).reply("pong");

app.onMessage(filters.chat("@news"), filters.contains(["sale", "discount"])).forward("me");

app.onChatJoinRequest(filters.chat("@group")).approve().send("Hello, {from.first_name}!");

app.onCall().decline().send("I cannot talk now, please write to me.");

app.onAlbum(filters.chat("@photos")).copy(["@backup", "me"]);
```

An action runs completely inside the program. The message does not even visit {{Python||JavaScript}}, so nothing answers faster. [How much faster](guide:speed)

## What can stand there

* Every method of the update that does something. They are listed on the page of each [handler](page:updates).
* Several one after another. The next one starts when the one before is ready.
* Every other [method](page:methods), with `call`:

```python
wrote = "{from.first_name} wrote to you"
app.on_message(filters.mentioned).call("sendMessage", chat_id="me", text=wrote)
```

```js
const text = "{from.first_name} wrote to you";
app.onMessage(filters.mentioned).call("sendMessage", { chat_id: "me", text });
```

## Good to know

* `forward`, `copy` and `call` take a list of chats.
* `{chat.title}` is replaced by that field of the update, whatever its name is. With {:parse_mode}, signs such as `<` in it are made harmless.
* A file is given by its path, a link or a `file_id`.
* If Telegram refuses an action, the reason is printed, or given to {client.on_error}. A short break that Telegram asks for is waited for, as everywhere.
* Your own functions work as filters of an action as well. Only then the message has to take the way through your program.
