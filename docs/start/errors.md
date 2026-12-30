---
title: Errors
about: What can go wrong, what is repeated by itself, and what to do.
for: packages
---

```python
from telegram_userbot_api import ApiError, FloodWait

try:
    app.send_message("@nobody", "Hello")
except FloodWait as problem:
    print("Telegram wants a break of", problem.retry_after, "seconds")
except ApiError as problem:
    print(problem.code, problem.description)
```

```js
import { ApiError } from "telegram-userbot-api";

try {
  await app.sendMessage("@nobody", "Hello");
} catch (problem) {
  if (!(problem instanceof ApiError)) throw problem;
  if (problem.retryAfter) console.log("Try again in", problem.retryAfter, "seconds");
  else console.log(problem.code, problem.description);
}
```

| Code | When |
|---|---|
| 400 | Something in the call is wrong. The description says what. |
| 401 | Telegram refuses the login. [Log in](guide:login) again. |
| 403 | The account may not do this in this chat. |
| 413 | The file is bigger than allowed. |
| 429 | Too many requests. Wait as long as it says, then repeat. |
| 500 | Telegram had a problem. |
| 503, 504 | Telegram cannot be reached at the moment, or a bot did not answer in time. |
| 507 | The disk is full. |

## Breaks

If Telegram asks for a break of up to 60 seconds, the call waits and tries again by itself. {:sleep_threshold} changes that.

## Nobody knows whether it worked

One error is special: `OutcomeUnknown`, a kind of `ApiError`. The connection or the program inside broke off after the request was on its way, so nobody can say whether it was carried out. Look before you repeat it, or a message may be sent twice.

## In handlers

An error in a handler is printed and the program goes on. {client.on_error} gets it instead:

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

It gets what goes wrong in handlers, filters and [actions](guide:actions).

After an outage the program connects again by itself and fetches what was missed. To find out why something does not work, look into the [log](guide:logs).
