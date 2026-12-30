---
title: Requests and answers
about: The lines of JSON between your program and this one, for every language.
for: languages
---

Start `userbot_api pipe my_data` from your program and keep it running. Requests go in as lines of JSON, answers and updates come out as lines of JSON.

## Requests

One line each. The answer has the same `id`, which can be anything:

```json
{"id": 1, "method": "sendMessage", "params": {"chat_id": "me", "text": "Hello"}}
{"id": 1, "ok": true, "result": {"message_id": 42, "date": 1798416000, "text": "Hello"}}
```

| Field | What it says |
|---|---|
| `method` | One of the [methods](page:methods), or one from the table below. |
| `params` | Its parameters, the same as over HTTP. |
| `id` | Comes back with the answer. Requests run at the same time, so answers can arrive in another order. |
| `account` | The user id of the account. Only needed if several are logged in. |
| `dc` | Only for `raw/…`: the number of the data center that gets the request. Usually left out. Needed if Telegram answers with `FILE_MIGRATE_4` or the like. |

[Errors](guide:errors) have `"ok": false`.

## Methods only here

| Method | What it does |
|---|---|
| `login` | The steps of [Log in](guide:login#from-your-own-program). You can ignore the token. |
| `receiveUpdates` | From now on every update comes as a line of its own. `allowed_updates` as in {getUpdates}, or `handlers`, see [Handlers](guide:handlers). With `skip_waiting` everything that came before is left out. The answer comes as soon as that point is known, and everything that is sent after the answer arrives. |
| `runHandler` | Carries out the actions of a [handler](guide:handlers) that needed an answer first: `handler`, `update`. |
| `downloadFile` | Saves `file_id` as the file `path`. Until it is complete, the file is called `path` with `.part` at the end. |
| `cancelDownload` | Ends a download. `id` is the `id` of its `downloadFile` request. Its `.part` file is gone when the answer comes, and `downloadFile` itself answers with an error. The answer is `false` if no such download is running. |
| `raw/…` | [Any method of Telegram](raw:), for example `raw/messages.getHistory`. |
| `admin/…` | The [admin methods](guide:admin), for example `admin/getAccounts`. They need no key here. |

## Updates

After `receiveUpdates`, they come between the answers:

```json
{"account": 1001, "update": {"update_id": 7, "message": {"message_id": 43, "text": "Hi"}}}
```

Until then they wait, so nothing is lost before your program is ready. An update counts as taken as soon as it is written to your program. After a crash the last ones can come a second time.

If it must not be lost even when your program crashes while working on it, use {getUpdates} instead. There, an update is only gone after you confirm it with the next `offset`.

A line without `id` and with `"ok": false` says that an account has a problem, for example that Telegram refuses its login.

## Start and end

* Close the input to end the program. It answers what is still running, saves everything and ends.
* If your program ends or crashes, this one ends too.
* If this one ever ends by itself, start it again. Waiting updates are still there.
* Only one program can use a folder at a time, also together with the HTTP server. A second one stops with "The folder … is already used by another Userbot API.", because Telegram can cancel a login that is used twice. [How several can share it](guide:several-programs)
* `API_ID`, `API_HASH` and `LOG_LEVEL` can be environment variables. What the `.env` of the folder says comes first for `LOG_LEVEL`.
* The [log](guide:logs) is in the folder. Only JSON is written to the output.
