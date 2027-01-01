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
| `progress` | `true` if you want to know [how far an upload or download is](#files). |
| `dc` | Only for `raw/…`: the number of the data center that gets the request. Usually left out. Needed if Telegram answers with `FILE_MIGRATE_4` or the like. |

[Errors](guide:errors) have `"ok": false`.

## Methods only here

| Method | What it does |
|---|---|
| `login` | The steps of [Log in](guide:login#from-your-own-program). You can ignore the token. |
| `receiveUpdates` | From now on every update comes as a line of its own. `allowed_updates` as in {getUpdates}, or `handlers`, see [Handlers](guide:handlers). With `skip_waiting` everything that came before is left out. The answer comes as soon as that point is known, and everything that is sent after the answer arrives. |
| `runHandler` | Carries out the actions of a [handler](guide:handlers) that needed an answer first: `handler`, `update`. |
| `downloadFile`, `downloadPart`, `uploadFile`, `uploadPart`, `cancelTransfer` | See [Files](#files). |
| `raw/…` | [Any method of Telegram](raw:), for example `raw/messages.getHistory`. |
| `admin/…` | The [admin methods](guide:admin), for example `admin/getAccounts`. They need no key here. |

## Files

With `"progress": true`, a request that uploads or downloads tells how far it is, up to ten times a second:

```json
{"id": 5, "method": "sendVideo", "params": {"chat_id": "me", "video": "file:///home/me/film.mp4"}, "progress": true}
{"id": 5, "progress": {"done": 5242880, "total": 73400320}}
{"id": 5, "progress": {"done": 73400320, "total": 73400320}}
{"id": 5, "ok": true, "result": {"message_id": 44, "date": 1798416000, "video": {"file_size": 73400320}}}
```

`total` is 0 if nobody knows the size. In an album it grows with every file that begins.

| Method | What it does |
|---|---|
| `downloadFile` | Saves `file_id` as the file `path`. Until it is complete, the file is called `path` with `.part` at the end. |
| `downloadPart` | Gives a piece of `file_id` as Base64 in `data`, without saving it: `limit` bytes from `offset`, at most 1 MiB. A negative `offset` counts from the end of the file. `file_size` is the size of the whole file, if it is known. |
| `uploadFile` | Uploads `file` without sending it, and gives Telegram's own `InputFile` in `input_file`, for the [`raw/…` methods](raw:). |
| `uploadPart` | Uploads a file that your program is still making, see below. |
| `cancelTransfer` | Ends an upload or download. `id` is the `id` of its request, which then answers with an error. What a download had saved is gone. The answer is `false` if it is too late or there is no such request. An older name is `cancelDownload`. |

### Send while it is made

Cut the file into parts of 524288 bytes, only the last one can be shorter. The numbers begin with 0, and several parts can be on their way at the same time. `upload_id` is any number that you use for this file only:

```json
{"id": 6, "method": "uploadPart", "params": {"upload_id": 81, "part": 0, "name": "film.mp4", "data": "AAAAIGZ0eXBpc29t…"}}
{"id": 6, "ok": true, "result": {"size": 524288}}
```

Send the last part when all others have been answered, together with the size of the whole file. The answer has the address of the file. Send it soon, Telegram does not keep it for long:

```json
{"id": 46, "method": "uploadPart", "params": {"upload_id": 81, "part": 40, "name": "film.mp4", "data": "bW9vdgAAAGxt…", "file_size": 21000000}}
{"id": 46, "ok": true, "result": {"size": 28480, "file": "upload://81/21000000/film.mp4"}}
{"id": 47, "method": "sendVideo", "params": {"chat_id": "me", "video": "upload://81/21000000/film.mp4"}}
```

This is for files of more than 10 MiB. Smaller ones are better saved and sent as `file://`.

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
* `API_ID`, `API_HASH` and `LOG_LEVEL` can be environment variables. What the `.env` of the folder says comes first for `LOG_LEVEL`. All other settings are only read from the `.env`.
* The [log](guide:logs) is in the folder. Only JSON is written to the output.
