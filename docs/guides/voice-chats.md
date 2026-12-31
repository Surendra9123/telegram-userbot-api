---
title: Voice chats
about: Play music and join voice chats with py-tgcalls.
for: python
---

[py-tgcalls](https://github.com/pytgcalls/pytgcalls) works with the [layer for Pyrogram programs](guide:pyrogram). It looks for a package with the name `pyrogram`, so the two lines have to come before its import:

```python
from telegram_userbot_api.compat import as_pyrogram
as_pyrogram()

from pyrogram import Client
from pytgcalls import PyTgCalls

app = Client("music", session_string="…", raw_updates=[
    "UpdateGroupCall", "UpdateGroupCallParticipants", "UpdateGroupCallMessage", "UpdateDeleteGroupCallMessages",
    "UpdateGroupCallEncryptedMessage", "UpdateGroupCallChainBlocks", "UpdatePhoneCall", "UpdatePhoneCallSignalingData",
    "UpdateMessageID", "UpdateChannel", "UpdateChat", "MessageService",
])
calls = PyTgCalls(app)
```

## raw_updates

It says which raw updates `on_raw_update` gets, by name or by class, such as `raw.types.UpdateChat`. The others are sorted out before they reach Python, which saves a lot of work in an account with busy chats.

* `MessageService` stands for the service messages in `UpdateNewMessage` and `UpdateNewChannelMessage`.
* The list above is all that py-tgcalls 4.0.0rc1 uses.
* Without `raw_updates` everything comes, as in Kurigram. Other handlers are not affected.

## Without music

To start, end or set up a video chat, and to read and write the messages in it, no other library is needed. See [Video chats](guide:video-chats).

In a group call that belongs to no chat the messages are encrypted. They only come as the raw update `UpdateGroupCallEncryptedMessage`.
