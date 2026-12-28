---
title: Without a server
description: Use the program alone, without HTTP, the way TDLib is used
nav_order: 5
---

# Without a server

{: .note }
For Python and JavaScript there are finished packages that do all of this for you: [Python](python.md), [JavaScript](javascript.md).

Your program can start `userbot_api` itself and talk to it directly, the way TDLib is used. There is no HTTP server, no port and no token: requests go in as lines of JSON, answers and updates come out as lines of JSON.

```bash
export API_ID=12345 API_HASH=0123456789abcdef0123456789abcdef
source/bin/userbot_api pipe my_data
```

`my_data` is the folder for logins, waiting updates and the log. It is created if it is not there. `API_ID` and `API_HASH` can also be in `my_data/.env`, together with any other [setting](settings.md). `bash source/setup build` makes the program, which is a single file you can copy to where you need it.

## Requests

One line each. The answer has the same `id`, which can be anything:

```json
{"id":1,"method":"sendMessage","params":{"chat_id":"me","text":"Hello"}}
```

```json
{"id":1,"ok":true,"result":{"message_id":42,"from":{…},"chat":{…},"date":1798416000,"text":"Hello"}}
```

| Field | |
|---|---|
| `method` | one of the [methods](methods.md), or one from the table below |
| `params` | its parameters, the same as over HTTP |
| `id` | comes back with the answer. Requests run at the same time, so answers can arrive in another order |
| `account` | the user id of the account. Only needed if several are logged in |

Errors look like those [over HTTP](requests.md#errors): `{"id":1,"ok":false,"error_code":400,"description":"…"}`.

These are different from the HTTP server:

| Method | What it does |
|---|---|
| `login` | the steps of [Log in](login.md#from-your-own-program). You can ignore the token |
| `receiveUpdates` | from now on every update comes as a line of its own. `allowed_updates` as in `getUpdates` |
| `downloadFile` | saves `file_id` as the file `path` |
| `raw/…` | [any method of Telegram](raw.md), for example `raw/messages.getHistory` |
| `admin/…` | the [admin methods](public.md#admin-methods), for example `admin/getAccounts`. They need no key here |

A file to send is `file:///path/to/file`, a link or a `file_id`.

## Updates

After `receiveUpdates`, they come between the answers:

```json
{"account":1001,"update":{"update_id":7,"message":{…}}}
```

Until then they wait, so nothing is lost before your program is ready. An update counts as taken as soon as it is written to your program. If it must not be lost even when your program crashes while working on it, use `getUpdates` instead: there, an update is only gone after you confirm it with the next `offset`.

A line without `id` and with `"ok":false` says that an account has a problem, for example that Telegram refuses its login.

## Start and end

* Close the input to end the program. It answers what is still running, saves everything and ends.
* If your program ends or crashes, this one ends too.
* If this one ever ends by itself, start it again. Waiting updates are still there.
* Only one program can use a folder at a time, also together with the HTTP server. A second one stops with "another Userbot API uses …", because Telegram can cancel a login that is used twice.
* The log is in the folder as `userbot_api.log`. Only JSON is written to the output.

## Examples

In the shell:

```bash
echo '{"method":"sendMessage","params":{"chat_id":"me","text":"Hello"}}' | source/bin/userbot_api pipe my_data
```

In Python with [solo.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/solo.py), a small client to copy into your project together with `userbot.py`:

```python
from solo import Solo

app = Solo("my_data", program="source/bin/userbot_api")
if not app.call("admin/getAccounts")["accounts"]:
    app.log_in()

app.send_message(chat_id="me", text="Hello")
app.invoke("messages.getHistory", peer="@telegram", limit=3)

@app.on_message(lambda message: message.get("text") == "hi")
def greet(message):
    app.send_message(chat_id=message["chat"]["id"], text="Hello!")

app.run()
app.close()
```

In JavaScript with [solo.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/solo.mjs):

```js
import { solo } from "./solo.mjs";

const app = solo("my_data", { program: "source/bin/userbot_api" });
if (!(await app.call("admin/getAccounts")).accounts.length) await app.logIn();

await app.sendMessage({ chat_id: "me", text: "Hello" });
for await (const message of app.messages()) {
  if (message.text === "hi") await app.sendMessage({ chat_id: message.chat.id, text: "Hello!" });
}
```

Both files are also complete programs: `python3 python/solo.py` and `node javascript/solo.mjs` in the folder `examples` log in, send a text and a file to Saved Messages and answer your own `.ping` with "pong". Any other language can do the same: start a program, write lines, read lines.
