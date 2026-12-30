---
title: Handlers
about: How several handlers work together, in which order, and what else they can do.
for: packages
---

A handler says what to react to and what to do. All kinds are under [{{Handlers||Handlers}} by kind](page:updates).

The program inside the package looks at every update first. It knows the [filters](guide:filters) of your handlers, and what fits none of them never reaches {{Python||JavaScript}}. So a busy account costs almost nothing, however many chats it is in. [How much that saves](guide:speed)

```python
@app.on_message(filters.private & filters.text)
def private(message):
    print(message.chat.full_name, message.text)

@app.on_user_status(filters.user("@friend"))
def status(update):
    print(update.user.full_name, update.status)
```

```js
app.onMessage(filters.privateChat, filters.text, (message) => {
  console.log(message.chat.fullName, message.text);
});

app.onUserStatus(filters.user("@friend"), (update) => {
  console.log(update.user.fullName, update.status);
});
```

::: python
The function gets the update, or the client and the update if it has two parameters.
:::

::: javascript
The function gets the update, and the client as its second value.
:::

## Groups

Of all handlers that fit, only the first one gets the update. Handlers in another group get it too. Groups are numbers. The lowest one comes first, the usual one is 0:

```python
@app.on_message(filters.incoming, group=-1)
def count(message):
    counted[message.chat.id] += 1

@app.on_message(filters.command("stats"), group=1)
def stats(message):
    ...
```

```js
app.onMessage(filters.incoming, (message) => count(message), { group: -1 });
```

* `{{message.stop_propagation()||message.stopPropagation()}}` ends it here. No further handler gets the update.
* `{{message.continue_propagation()||message.continuePropagation()}}` passes it on to the next handler, even of the same group.

::: note
Because a function can stop an update, [actions](guide:actions) in later groups wait for it. Put functions that see everything, such as a log, into a **later** group than your actions. Then the actions keep their full speed.
:::

## One after the other

Several handlers run at the same time, so a slow one does not hold up the others. When many messages come at once, a later message can therefore be ready before an earlier one of the same chat. If the order matters:

```python
app = Client("my_account", in_order=True)
```

```js
const app = new Client("my_account", { inOrder: true });
```

Then the next message of a chat waits until the handlers of the one before are done. Other chats do not wait. An answer that [ask or listen](guide:asking) waits for is let through. Messages that still wait when the program is stopped are not handled.

::: note
With this setting a handler that never ends, such as a loop that sends something every minute, holds up its chat for good. Start such work in a {{thread or task||timer}} of its own.
:::

## Start, stop, connection

```python
@app.on_start()
def ready(client):
    client.send_message("me", "I am running")

@app.on_disconnect()
def lost(client):
    print("No connection to Telegram")
```

```js
app.onStart((client) => client.sendMessage("me", "I am running"));

app.onDisconnect(() => console.log("No connection to Telegram"));
```

There are {client.on_start}, {client.on_stop}, {client.on_connect} and {client.on_disconnect}. Interruptions of less than about a second are not reported. You need not do anything about them, because the program connects again by itself.

## Several kinds at once

{client.on_update} takes one or several kinds by their names:

```python
@app.on_update(["message", "edited_message"], filters.group)
def seen(message):
    print(message.text)
```

```js
app.onUpdate(["message", "edited_message"], filters.group, (message) => {
  console.log(message.text);
});
```

## Add and remove

```python
from telegram_userbot_api import handlers

def answer(message):
    message.reply("Hello")

app.add_handler(handlers.MessageHandler(answer, filters.private))
app.remove_handler(answer)
```

```js
const answer = (message) => message.reply("Hello");

app.onMessage(filters.privateChat, answer);
app.removeHandler(answer);
```

An [action](guide:actions) is removed the same way:

```python
quick = app.on_message(filters.command("ping")).reply("pong")
app.remove_handler(quick)
```

```js
const quick = app.onMessage(filters.command("ping")).reply("pong");
app.removeHandler(quick);
```

It all works while the program is running.
