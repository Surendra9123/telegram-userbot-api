---
title: Any language, no server
description: Use the program itself, from the shell and from every language, the way TDLib is used
nav_order: 1.25
---

# Any language, no server

{: .note }
For Python and JavaScript there are finished packages that do all of this for you: [Python](python.md), [JavaScript](javascript.md).

The program is one file. Nothing has to be installed and no server has to run: no HTTP, no port, no token.

## 1. Get the program

```bash
curl -L https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz | tar xz
cd userbot_api
```

| Computer | File |
|---|---|
| Linux | [userbot_api-linux-x64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-x64.tar.gz), for ARM [userbot_api-linux-arm64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-linux-arm64.tar.gz) |
| macOS | [userbot_api-darwin-arm64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-darwin-arm64.tar.gz), with an Intel processor [userbot_api-darwin-x64.tar.gz](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-darwin-x64.tar.gz) |
| Windows | [userbot_api-win32-x64.zip](https://github.com/Surendra9123/telegram-userbot-api/releases/latest/download/userbot_api-win32-x64.zip), there the program is `userbot_api.exe` |

## 2. Log in once

```bash
./userbot_api login my_data
```

It asks for `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org), then for phone number, code and password. With the token of a bot it logs in the bot. `my_data` is the folder for logins, waiting updates, the log and the [settings](settings.md) in `my_data/.env`. It is created if it is not there.

`login my_data test` logs in on Telegram's test servers.

## 3. Use it

From the shell, one request at a time:

```bash
./userbot_api call my_data sendMessage chat_id=me text="Hello from the shell"
./userbot_api call my_data sendDocument chat_id=me document=file:photo.zip
./userbot_api call my_data getChatHistory '{"chat_id": "@telegram", "limit": 3}'
echo '{"chat_id": "me", "text": "Hello"}' | ./userbot_api call my_data sendMessage -
```

It prints the result as JSON. If something goes wrong, it prints the reason as an error and ends with 1. `raw/users.getUsers` and the like call [any method of Telegram](raw.md). `--account 1001` in front of the method picks an account if several are logged in.

From your own program, start `userbot_api pipe my_data` and keep it running: requests go in as lines of JSON, answers and updates come out as lines of JSON. These are complete programs to copy. Each sends a text and a file to Saved Messages and answers your own `.ping` with "pong":

| Language | Program |
|---|---|
| Bash | [solo.sh](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/bash/solo.sh) |
| C# | [solo.cs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/csharp/solo.cs) |
| Go | [solo.go](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/go/solo.go) |
| Java | [Solo.java](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/java/Solo.java) |
| JavaScript | [solo.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/solo.mjs) |
| PHP | [solo.php](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/php/solo.php) |
| Python | [solo.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/solo.py) |
| Ruby | [solo.rb](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/ruby/solo.rb) |
| Rust | [solo.rs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/rust/src/bin/solo.rs) |

How to start them is in the [README](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/README.md#without-a-server) of the examples. Any other language can do the same: start a program, write lines, read lines.

Instead of `login`, your program can also ask for the login itself with the method `login`, see [below](#requests). `API_ID`, `API_HASH` and `LOG_LEVEL` can be environment variables too. What the `.env` of the folder says comes first for `LOG_LEVEL`.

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
| `dc` | only for `raw/…`: the number of the data center that gets the request. Usually left out. Needed if Telegram answers with `FILE_MIGRATE_4` or the like |

Errors look like those [over HTTP](requests.md#errors): `{"id":1,"ok":false,"error_code":400,"description":"…"}`.

These are different from the HTTP server:

| Method | What it does |
|---|---|
| `login` | The steps of [Log in](login.md#from-your-own-program). You can ignore the token. |
| `receiveUpdates` | From now on every update comes as a line of its own. `allowed_updates` as in `getUpdates`, or `handlers`, see [below](#handlers). With `skip_waiting` everything that came before is left out; the answer comes as soon as that point is known, and everything that is sent after the answer arrives. |
| `runHandler` | Carries out the actions of a handler that needed an answer first: `handler`, `update`. |
| `downloadFile` | Saves `file_id` as the file `path`. Until it is complete, the file is called `path` with `.part` at the end. |
| `cancelDownload` | Ends a download. `id` is the `id` of its `downloadFile` request. Its `.part` file is gone when the answer comes, and `downloadFile` itself answers with an error. `false` if no such download is running. |
| `raw/…` | [Any method of Telegram](raw.md), for example `raw/messages.getHistory`. |
| `admin/…` | The [admin methods](public.md#admin-methods), for example `admin/getAccounts`. They need no key here. |

A file to send is `file:///path/to/file`, a link or a `file_id`.

## Updates

After `receiveUpdates`, they come between the answers:

```json
{"account":1001,"update":{"update_id":7,"message":{…}}}
```

Until then they wait, so nothing is lost before your program is ready. An update counts as taken as soon as it is written to your program. After a crash the last ones can come a second time. If it must not be lost even when your program crashes while working on it, use `getUpdates` instead: there, an update is only gone after you confirm it with the next `offset`.

A line without `id` and with `"ok":false` says that an account has a problem, for example that Telegram refuses its login.

## Handlers

A busy account gets thousands of updates your program does not care about. Say what you want, and the program sorts them out itself. The packages for Python and JavaScript use this for their [handlers](handlers.md).

```json
{"id":2,"method":"receiveUpdates","params":{"handlers":[
  {"id":1,"kinds":["message"],"filter":["and",["not",["mine"]],["command",["price"],["/","."]]]},
  {"id":2,"kinds":["message","channel_post"],"filter":["who","chat",["@news"]],"group":1,
   "actions":[{"method":"forwardMessage","params":{"chat_id":"me","from_chat_id":"{chat.id}","message_id":"{message_id}"}}]}
]}}
```

| Field of a handler | |
|---|---|
| `id` | a number above 0 of your choice |
| `kinds` | the [kinds of updates](updates.md) |
| `filter` | which of them, everything if left out |
| `group` | a number, 0 if left out. Of a group only the first handler that fits counts, the lowest group comes first |
| `actions` | [methods](methods.md) that are carried out at once, without your program. `{chat.id}` in their parameters is replaced by that field of the update |

An update comes only if at least one handler without actions fits. `for` says which:

```json
{"account":1001,"for":[1,-3],"update":{"update_id":8,"message":{…}}}
```

A number below 0 means: handler 3 probably fits, but your program has to check it. That happens with the filter `ask`, and with a few patterns and texts that programming languages see differently. If handler 3 has actions and fits, send `runHandler`. Going through the groups is up to your program too, because its functions may want to end the round.

| Filter | Fits |
|---|---|
| `["there","photo"]` | The field is there. Fields in fields: `"chat.type"`. |
| `["in","chat.type","group","supergroup"]` | The field has one of these values. |
| `["who","from",[1001,"@name","me"]]` | The person or chat is one of these. |
| `["mine"]` | Written by this account. |
| `["command",["ping"],["/","."]]` | The text starts with such a command. |
| `["contains",["word"]]` | The text or caption contains one of these, in small or capital letters. |
| `["regex","^\\d+$","i"]` | A pattern by the rules of Python, with `j` among the flags by those of JavaScript. Other flags: `i`, `m`, `s`, `u`. What the program cannot check itself, it asks. |
| `["and",…]`, `["or",…]`, `["not",…]` | Other filters together. |
| `["ask"]` | Your program has to decide. |

A new `receiveUpdates` replaces all handlers. If an action fails, a line without `id` and with `"ok":false` says so. `patience` is how many seconds an action may wait when Telegram asks for a break.

## Start and end

* Close the input to end the program. It answers what is still running, saves everything and ends.
* If your program ends or crashes, this one ends too.
* If this one ever ends by itself, start it again. Waiting updates are still there.
* Only one program can use a folder at a time, also together with the HTTP server. A second one stops with "The folder … is already used by another Userbot API.", because Telegram can cancel a login that is used twice.
* The log is in the folder as `userbot_api.log`. Only JSON is written to the output.

## Several programs at once

`pipe` keeps the folder for itself. For several programs on one computer, start the program once for all of them (not on Windows):

```bash
./userbot_api share my_data
```

It listens on the socket `my_data/engine.sock`, which only your own user can open. Connect to it and exchange the same lines of JSON. `call` and `login` use it by themselves if it is there. It ends a moment after the last program has left, with `share my_data keep` it stays.

The updates of an account go to one program at a time. If a second one calls `receiveUpdates` for the same account, the first one gets a line with `"ok":false`.

## In Python and JavaScript

[solo.py](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/python/solo.py) and [solo.mjs](https://github.com/Surendra9123/telegram-userbot-api/blob/main/examples/javascript/solo.mjs) are also small clients to copy into your project, the first one together with `userbot.py`:

```python
from solo import Solo

app = Solo("my_data", program="./userbot_api")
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

```js
import { solo } from "./solo.mjs";

const app = solo("my_data", { program: "./userbot_api" });
if (!(await app.call("admin/getAccounts")).accounts.length) await app.logIn();

await app.sendMessage({ chat_id: "me", text: "Hello" });
for await (const message of app.messages()) {
  if (message.text === "hi") await app.sendMessage({ chat_id: message.chat.id, text: "Hello!" });
}
```
