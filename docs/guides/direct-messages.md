---
title: Direct messages of a channel
menu: Messages of a channel
about: Read and answer what people write to a channel.
---

A channel can let people write to it. Its direct messages are a chat of their own, the `direct_messages_chat_id` in {getChat} of the channel. It has one topic for each person.

To answer, send with the `chat_id` of that chat and with `direct_messages_topic_id`:

```call
sendMessage {"chat_id": -1009876543210, "direct_messages_topic_id": 1234567, "text": "Thank you for your message"}
```

{getDirectMessagesTopics} lists the people who have written, {getDirectMessagesTopicHistory} what was written.
