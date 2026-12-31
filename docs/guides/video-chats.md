---
title: Video chats
about: Start a video chat, choose who may write in it, and read and answer the messages.
---

A group or channel can have one video chat at a time. These methods are for user accounts that may manage it:

```call
startVideoChat {"chat_id": "@team_room", "title": "Weekly call"}
```

{setVideoChatTitle}, {inviteToVideoChat}, {getVideoChatMembers} and {endVideoChat} do the rest. {on video_chat} tells when a video chat starts, changes or ends.

## Who comes and goes

::: python
```python
@app.on_video_chat_member()
def seen(member):
    if member.status == "joined":
        print(member.user.full_name, "is now in the video chat of", member.chat.title)
```
:::

::: javascript
```js
app.onVideoChatMember((member) => {
  if (member.status === "joined") console.log(member.user.full_name, "is now in the video chat of", member.chat.title);
});
```
:::

`status` is `joined`, `left` or `changed`, for example when somebody switches the microphone on. Who takes part as a channel or group is in `sender_chat` instead of `user`.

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

To write one, the account has to be in the video chat. Coming in needs sound, which this library does not have. {{[py-tgcalls](guide:voice-chats) can do that with the same account.||A program for voice chats does that.}}

## Without joining

A user account does not have to join to hear of members and messages: it gets both from video chats in its groups. Telegram does not say anywhere that this is so for every group, so try it with yours. Bots get neither.

Telegram only gives the number of the video chat. When the library does not know it yet, it looks for the chat, so the first update can come a second or two later. If it finds none within 10 seconds, the update comes without `chat`.

It remembers up to 1000 video chats, also after a restart, and forgets those it has not heard of for a week. It asks each chat only once per search. If nothing was found, it waits 10 minutes before the next search, then longer and longer.
