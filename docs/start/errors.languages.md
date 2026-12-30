---
title: Errors
about: What an error looks like, and what each number means.
for: languages
---

```json
{
  "ok": false,
  "error_code": 429,
  "description": "Too Many Requests: retry after 17",
  "parameters": {"retry_after": 17}
}
```

| `error_code` | When |
|---|---|
| 400 | Something in the request is wrong. `description` says what. |
| 401 | The token is wrong, or Telegram refuses the login. [Log in](guide:login) again. |
| 403 | The account may not do this in this chat, or the administrator of the server has blocked it. |
| 404 | The method does not exist. |
| 409 | `getUpdates` was called while a webhook is set, or two programs collect updates at the same time. |
| 413 | The file is bigger than this program allows. |
| 429 | Too many requests. Wait as many seconds as `parameters.retry_after` says, then repeat. |
| 500 | Telegram or this program had a problem. `description` says which. |
| 503, 504 | Telegram cannot be reached at the moment, or a bot did not answer in time. |
| 507 | The disk is full. |

The programs for each language wait by themselves when Telegram asks for a break.

## Nobody knows whether it worked

With `"parameters": {"outcome_unknown": true}` the connection broke off after the request was on its way, so nobody can say whether it was carried out. Look before you repeat it, or a message may be sent twice.

To find out why something does not work, look into the [log](guide:logs).
