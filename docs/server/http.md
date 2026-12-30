---
title: HTTP requests
about: Address, parameters and answers of the server.
for: languages
---

```text
http://127.0.0.1:8090/user<token>/<method>
```

GET or POST, and the parameters as query, form, multipart or JSON. The answers look like those of the Bot API:

```json
{"ok": true, "result": {"message_id": 42, "date": 1798416000, "text": "Hello"}}
```

What `result` is depends on the [method](page:methods). If something goes wrong, `ok` is `false`, see [Errors](guide:errors).

## Parameters

| Sent as | How |
|---|---|
| Query | `curl "http://127.0.0.1:8090/user$TOKEN/getChat?chat_id=me"` |
| Form | `curl "http://127.0.0.1:8090/user$TOKEN/sendMessage" -d chat_id=me -d text=Hello` |
| JSON | ``curl "http://127.0.0.1:8090/user$TOKEN/sendMessage" -H 'Content-Type: application/json' -d '{"chat_id":"me","text":"Hello"}'`` |
| Multipart, for [files](guide:files) | `curl "http://127.0.0.1:8090/user$TOKEN/sendPhoto" -F chat_id=me -F photo=@cat.jpg` |

Every method has an example under "HTTP" at the top of this page.

## Updates

{getUpdates} asks for them, a [webhook](guide:webhooks) brings them to your program. [Which kinds there are](page:updates)

## Telegram's own methods

They are called with `raw/` in front of the name:

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/raw/messages.getHistory" \
  -H 'Content-Type: application/json' \
  -d '{"peer": "@telegram", "limit": 3}'
```
