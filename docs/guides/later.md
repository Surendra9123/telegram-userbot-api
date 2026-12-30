---
title: Send later
about: Scheduled messages and reminders, sent by Telegram itself.
---

Every method that sends, forwards or copies takes `schedule_date`, a time in seconds since 1970:

```call
sendMessage {"chat_id": "me", "text": "Drink water", "schedule_date": 1798761600}
```

Telegram keeps the message and sends it at that time, even if your program is off. In Saved Messages it is a reminder.

* The answer has `is_scheduled`. Its `message_id` only counts among the scheduled messages of the chat.
* A time less than 10 seconds ahead sends at once.
* {getScheduledMessages} lists them, {sendScheduledMessages} sends them now, and {deleteScheduledMessages} deletes them.
* {on scheduled_message} and {on deleted_scheduled_messages} tell what happens to them, also on other devices.

::: python
```python
from datetime import datetime, timedelta

tomorrow = datetime.now() + timedelta(days=1)
app.send_message("me", "Drink water", schedule_date=int(tomorrow.timestamp()))
```
:::

::: javascript
```js
const tomorrow = Math.floor(Date.now() / 1000) + 24 * 60 * 60;
await app.sendMessage("me", "Drink water", { schedule_date: tomorrow });
```
:::
