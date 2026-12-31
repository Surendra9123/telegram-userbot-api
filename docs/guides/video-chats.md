---
title: Video chats
about: Start a video chat, choose who may write in it, and read and answer the messages.
---

A group or channel can have one video chat at a time. These methods are for user accounts that may manage it:

```call
startVideoChat {"chat_id": "@team_room", "title": "Weekly call"}
```

{setVideoChatTitle}, {inviteToVideoChat}, {getVideoChatMembers} and {endVideoChat} do the rest. {on video_chat} tells when a video chat starts, changes or ends.

## Messages

The people in a video chat can write to each other. These messages disappear after a while and are not in the history of the chat, so they have their own update and their own methods:

::: python
```python
@app.on_video_chat_message(filters.command("song"))
def song(message):
    message.answer("Now playing: Blue in Green")

@app.on_video_chat_message(filters.regex("(?i)free crypto"))
def spam(message):
    app.delete_all_video_chat_messages(message.chat.id, message.from_user.id, report_spam=True)
```
:::

::: javascript
```js
app.onVideoChatMessage(filters.command("song"), (message) => message.answer("Now playing: Blue in Green"));

app.onVideoChatMessage(filters.regex(/free crypto/i), (message) =>
  app.deleteAllVideoChatMessages(message.chat.id, message.from.id, { report_spam: true }));
```
:::

* {sendVideoChatMessage} writes one, also in the name of a channel with `sender_chat_id`. A single emoji is shown as a reaction.
* {deleteVideoChatMessages} deletes some of them, {deleteAllVideoChatMessages} everything from one person. {on deleted_video_chat_messages} tells which are gone.
* {setVideoChatSettings} decides whether everybody may write, and whether newcomers may speak at once.

Telegram sends these messages to those who are in the video chat, and only they can write some. Coming in needs sound, which this library does not have. {{[py-tgcalls](guide:voice-chats) can do that with the same account.||A program for voice chats does that.}}

An update only has the number of the video chat. The library knows the chat to it as soon as it has seen the video chat start or change, or has asked for the chat. Until then `chat` is missing, and {getChat} is enough to change that.
