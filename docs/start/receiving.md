---
title: Receive messages
about: React to new messages, choose which ones, and answer them.
for: packages
---

A function that reacts to something is called a handler:

```python
@app.on_message(filters.private & filters.incoming & filters.photo)
def keep(message):
    path = message.download()
    message.reply(f"Saved as {path}")

app.run()
```

```js
app.onMessage(filters.privateChat, filters.incoming, filters.photo, async (message) => {
  const path = await message.download();
  await message.reply(`Saved as ${path}`);
});

await app.run();
```

::: python
The [filters](guide:filters) say which messages are meant. A handler gets the message, or the client and the message if it has two parameters.
:::

::: javascript
First come any number of [filters](guide:filters), which must all fit, then the function. It gets the message, and the client as its second value.
:::

Only the first handler that fits gets the message. How several of them work together is under [Handlers](guide:handlers).

## The most common filters

| Filter | Fits |
|---|---|
| {filters.me}, {filters.incoming} | Written by you, written by others. |
| {filters.private}, {filters.group}, {filters.channel} | The kind of chat. |
| `filters.chat("@news")` | One chat. |
| `filters.command("ping")` | `.ping` and `/ping`. The words behind it are in `message.command`. |
| `filters.contains(["sale", "discount"])` | One of these words is in the text. |
| {filters.photo}, {filters.document}, {filters.voice} | What is in the message. |

[All filters](page:filter-list)

## Without a function

If only one simple thing should happen, no function is needed, and nothing answers faster:

```python
app.on_message(filters.me & filters.command("ping")).reply("pong")
app.on_message(filters.chat("@news") & filters.contains("sale")).forward("me")
```

```js
app.onMessage(filters.me, filters.command("ping")).reply("pong");
app.onMessage(filters.chat("@news"), filters.contains("sale")).forward("me");
```

[More about actions](guide:actions)

## More than messages

There are handlers for edited and deleted messages, albums, reactions, stories, typing, calls, join requests and [much more](page:updates).

## What arrived in between

Messages that arrive while your program is not running are handed over at the next start. `{{Client("my_account", skip_updates=True)||new Client("my_account", { skipUpdates: true })}}` leaves them out.
