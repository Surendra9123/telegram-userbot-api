---
title: Handlers
description: React to messages, albums, reactions, stories, calls and more, in Python, in JavaScript or without either
nav_order: 1.3
---

# Handlers

A handler says what to react to and what to do. This page is about the packages for [Python](python.md) and [JavaScript](javascript.md).

The program inside the package looks at every update first. It knows the filters of your handlers, and what fits none of them never reaches Python or JavaScript. So a busy account costs almost nothing, however many chats it is in. [How much that saves](speed.md)

## Kinds of updates

Python:

```python
@app.on_message(filters.private & filters.text)
def private(message):
    print(message.chat.full_name, message.text)

@app.on_user_status(filters.user("@friend"))
def status(update):
    print(update.user.full_name, update.status)
```

JavaScript:

```js
app.onMessage(filters.privateChat, filters.text, (message) => console.log(message.chat.fullName, message.text));

app.onUserStatus(filters.user("@friend"), (update) => console.log(update.user.fullName, update.status));
```

| Python | JavaScript | When |
|---|---|---|
| `on_message` | `onMessage` | A new message, also in channels. |
| `on_edited_message` | `onEditedMessage` | A message was changed. [Reactions are no change](updates.md#differences-from-the-bot-api). |
| `on_deleted_messages` | `onDeletedMessages` | Messages were deleted. |
| `on_album` | `onAlbum` | Several photos or files sent together, once for all of them. |
| `on_message_reaction` | `onMessageReaction` | Somebody reacted to one of your messages. |
| `on_message_reaction_count` | `onMessageReactionCount` | The reactions to a message changed. |
| `on_message_views` | `onMessageViews` | A post was seen or forwarded more often. |
| `on_messages_read` | `onMessagesRead` | The other side has read your messages (`outgoing`), or you have read theirs on another device. |
| `on_pinned_messages` | `onPinnedMessages` | Messages were pinned or unpinned. |
| `on_poll` | `onPoll` | New votes in a poll. |
| `on_poll_answer` | `onPollAnswer` | Who has voted for what in a poll of the bot that is not anonymous. |
| `on_story` | `onStory` | A new, changed or deleted story. |
| `on_chat_action` | `onChatAction` | Somebody is typing, recording, sending a file. |
| `on_chat_join_request` | `onChatJoinRequest` | Somebody wants to join a chat you manage. |
| `on_chat_updated` | `onChatUpdated` | You joined or left a chat, or your rights or the chat itself changed. `status` says what you are there now. |
| `on_draft_message` | `onDraftMessage` | A draft was changed on another device. |
| `on_user_status` | `onUserStatus` | Somebody came online or went offline. |
| `on_user_updated` | `onUserUpdated` | Somebody changed name, username, phone number or emoji status. |
| `on_user_blocked` | `onUserBlocked` | You blocked or unblocked somebody. |
| `on_call` | `onCall` | A phone call rings, is accepted or ends. |
| `on_video_chat` | `onVideoChat` | A video chat in a group started, changed or ended. |
| `on_new_login` | `onNewLogin` | Somebody logged in to your account. |
| `on_raw_update` | `onRawUpdate` | Everything exactly as Telegram sends it. |
| `on_update("name")` | `onUpdate("name")` | Any kind by its [name](updates.md), several as a list. |

What is in them is listed under [Types](types/updates.md), all fields of a message [here](types/messages.md#message). They also have methods that fit: `update.approve()` for a join request, `call.decline()`, `album.forward("me")`, `story.react("👍")`, `login.terminate()`.

## Filters

All [filters](python.md#filters) work with every kind, as long as the update has the field they look at. Two of them are for everything else:

| Python | JavaScript | Fits |
|---|---|---|
| `field("document.mime_type", "application/pdf")` | the same | A field has one of these values. |
| `field("reply_markup")` | the same | A field is there at all. |

`filters.user()` and `filters.chat()` can change while the program runs:

```python
helpers = filters.user(["@anna"])

@app.on_message(helpers & filters.command("add"))
def add(message):
    helpers.add(message.command[1])
```

`remove` takes somebody out again. In JavaScript it is the same.

Your own functions are filters too, also with `async`. They run in your program, after the other filters have sorted out most of it:

```python
def long_text(message):
    return len(message.text) > 500

@app.on_message(filters.text & filters.create(long_text))
def long(message):
    ...
```

## Actions

Many handlers only do one simple thing. Then no function is needed. Write what should happen behind the filters:

```python
app.on_message(filters.me & filters.command("ping")).reply("pong")

app.on_message(filters.chat("@news") & filters.contains(["sale", "discount"])).forward("me")

app.on_chat_join_request(filters.chat("@my_group")).approve().send("Welcome, {from.first_name}!")

app.on_call().decline().send("I cannot talk now, please write to me.")

app.on_album(filters.chat("@photos")).copy(["@backup", "me"])
```

```js
app.onMessage(filters.me, filters.command("ping")).reply("pong");

app.onMessage(filters.chat("@news"), filters.contains(["sale", "discount"])).forward("me");
```

An action runs completely inside the program. The message does not even visit Python or JavaScript, so nothing answers faster.

* It has all methods of the update that do something, and they can be written one after another. The next one starts when the one before is ready
* Every other method works with `call`: `.call("sendMessage", chat_id="me", text="{from.first_name} wrote to you")`
* `forward`, `copy` and `call` take a list of chats
* `{chat.title}` is replaced by that field of the update, whatever its name is. With `parse_mode`, signs such as `<` in it are made harmless
* A file is given by its path, a link or a `file_id`
* If Telegram refuses an action, the reason is printed, or given to [on_error](#errors). A short break that Telegram asks for is waited for, as everywhere

Your own functions work as filters of an action as well. Only then the message has to take the way through your program.

## Groups

Of all handlers that fit, only the first one gets the update. Handlers in another group get it too. Groups are numbers, the lowest one comes first, the usual one is 0:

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

* `message.stop_propagation()` ends it here, no further handler gets the update
* `message.continue_propagation()` passes it on to the next handler, even of the same group
* In JavaScript they are called `stopPropagation()` and `continuePropagation()`

{: .note }
Because a function can stop an update, actions in later groups wait for it. Put functions that see everything, such as a log, into a **later** group than your actions, and the actions keep their full speed.

## One after the other

Several handlers run at the same time, so a slow one does not hold up the others. When many messages come at once, a later message can therefore be ready before an earlier one of the same chat. If the order matters:

```python
app = Client("my_account", in_order=True)
```

```js
const app = new Client("my_account", { inOrder: true });
```

Then the next message of a chat waits until the handlers of the one before are done. Other chats do not wait. An answer that `ask` or `listen` waits for is let through. Messages that still wait when the program is stopped are not handled.

{: .note }
With this setting a handler that never ends, such as a loop that sends something every minute, holds up its chat for good. Start such work in a thread or task of its own.

## Wait for an answer

```python
@app.on_message(filters.command("order"))
async def order(message):
    name = await message.ask("What is your name?", timeout=60)
    size = await message.ask(f"{name.text}, which size?", filters.regex("^(S|M|L)$"))
    await size.reply("Thank you!")
```

```js
app.onMessage(filters.command("order"), async (message) => {
  const name = await message.ask("What is your name?", { timeout: 60 });
  await name.reply("Thank you!");
});
```

`message.ask` waits for the next message of the same person in the same chat. `app.ask(chat, text)` waits for anybody there. `app.listen(filters)` waits without sending anything, with `kind="message_reaction"` also for other updates. After `timeout` seconds they raise `TimeoutError`.

They work in functions without `async` as well. A message that is waited for does not go to the other handlers.

## Start, stop, connection

```python
@app.on_start()
def ready(client):
    client.send_message("me", "I am running")

@app.on_disconnect()
def lost(client):
    print("No connection to Telegram")
```

There are `on_start`, `on_stop`, `on_connect` and `on_disconnect`, in JavaScript `onStart(…)` and so on. Interruptions of less than about a second are not reported. You need not do anything about them, the program connects again by itself.

## Errors

```python
@app.on_error(FloodWait)
def slower(client, problem, update):
    print("A break of", problem.retry_after, "seconds")

@app.on_error()
def failed(problem):
    print("Something is wrong:", problem)
```

```js
app.onError(ApiError, (problem, update) => console.log(problem.description));
```

It gets what goes wrong in handlers, filters and actions. Without it, errors are printed and the program goes on.

## Add and remove

```python
from telegram_userbot_api import handlers

def answer(message):
    message.reply("Hello")

app.add_handler(handlers.MessageHandler(answer, filters.private))
app.remove_handler(answer)
```

In JavaScript `app.onMessage(…)` adds, `app.removeHandler(answer)` removes. An action is removed the same way: `quick = app.on_message(…).reply("pong")`, later `app.remove_handler(quick)`. It all works while the program is running.

## Several files

Put the handlers into files of a folder, and give the folder to the client:

```python
app = Client("my_account", plugins="plugins")
```

`plugins/hello.py`:

```python
from telegram_userbot_api import Client, filters

@Client.on_message(filters.command("hello"))
def hello(message):
    message.reply("Hello!")

ping = Client.on_message(filters.command("ping")).reply("pong")
```

Here an action needs a name such as `ping`, otherwise it is not found.

In JavaScript every file gives a function that gets the client:

```js
import { filters } from "telegram-userbot-api";

export default (app) => {
  app.onMessage(filters.command("ping")).reply("pong");
};
```

To load only some of them: `plugins={"root": "plugins", "include": ["hello"], "exclude": ["admin.old"]}`.

## In other languages

[Without a server](pipe.md#handlers) handlers, filters and actions can be used from every language, as JSON.
