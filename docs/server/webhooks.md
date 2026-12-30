---
title: Webhooks
about: Let the server bring the updates to your program.
for: languages
---

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/setWebhook" -d url=http://127.0.0.1:9000/updates
```

* Every update is a POST with JSON. Any 2xx answer takes it.
* Updates of one chat arrive in order, one after the other. Different chats are sent at the same time.
* An error is repeated after 1 second, then more and more slowly, at most every 60 seconds, or when `Retry-After` says so. Other chats go on.
* If the address cannot be reached, it is tried at least every 5 seconds. Updates wait up to 24 hours, within the limits of the [settings](guide:settings).
* After a crash an update may come a second time, with the same `update_id`.
* The webhook survives restarts. While it is set, {getUpdates} answers 409.

With `secret_token` in {setWebhook}, every request has it in the header `X-Telegram-Bot-Api-Secret-Token`, so your program can check who is asking. {getWebhookInfo} says how many updates are waiting and what went wrong last, {deleteWebhook} ends it.

## Answer at once

The answer to the request may contain a method:

```json
{"method": "sendMessage", "chat_id": 1234567, "text": "Thank you"}
```

[webhook.py](repo:examples/python/webhook.py) and [webhook.mjs](repo:examples/javascript/webhook.mjs) are complete programs.
