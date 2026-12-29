# Examples

## The easiest start

`python/easy.py` and `javascript/easy.mjs` need no server, only the package for [Python](../docs/python.md) or [JavaScript](../docs/javascript.md):

    python3 python/easy.py
    node javascript/easy.mjs

They ask for the login at the first start and then listen to commands that you write yourself, in any chat:

| | |
|---|---|
| `.ping` | answers "pong" |
| `.save` | as a reply: forwards that message to your Saved Messages |
| `.who` | shows the name of the chat and how many members it has |

Photos that others send you privately are saved in the folder `downloads`.

`python/handlers.py` and `javascript/handlers.mjs` show more [handlers](../docs/handlers.md), and actions that run completely inside the program:

| | |
|---|---|
| `.ping` | answers "pong" |
| `.save` | as a reply: forwards that message to your Saved Messages |
| `.watch` | from now on forwards new messages of the chat to your Saved Messages |
| `/order` | in a private chat, also from others: asks two questions |

They also tell you in Saved Messages when somebody reacts to one of your messages, and print deleted messages and new logins.

## With the server

Every program of the first table does the same:

1. shows which account it uses
2. sends a text and a small file to your Saved Messages
3. waits for messages and answers `.ping` with "pong", but only if you wrote it yourself, in any chat

## Before you start

The API must be running (`bash start` in the main folder) and an account must be logged in, see [Log in](../docs/login.md).

Give the programs the token this way, so it does not end up in the shell history:

    cd examples
    read -rsp "Token: " TOKEN; export TOKEN

They use `http://127.0.0.1:8090`. For another port: `export API=http://127.0.0.1:PORT`

## Programs

| Language | Start | Needs |
|---|---|---|
| Python | `python3 python/bot.py` | `pip install requests` |
| JavaScript | `node javascript/bot.mjs` | Node.js 18 |
| PHP | `php php/bot.php` | PHP 8.1 with curl |
| Ruby | `ruby ruby/bot.rb` | Ruby 3 |
| Go | `go run go/bot.go` | Go 1.18 |
| Java | `java -cp java/gson.jar java/Bot.java` | Java 19, and Gson: `curl -Lo java/gson.jar https://repo1.maven.org/maven2/com/google/code/gson/gson/2.13.2/gson-2.13.2.jar` |
| C# | `dotnet run csharp/bot.cs` | .NET 10 |
| Rust | `cargo run --manifest-path rust/Cargo.toml` | Rust 1.88 |
| Bash | `bash bash/bot.sh` | curl 7.82, jq |

Ctrl+C ends a program.

### A small client, and commands for your own account

`python/userbot.py` and `javascript/userbot.mjs` are small clients to copy into your own project. They work much like Pyrogram or Kurigram:

    from userbot import Userbot

    app = Userbot()
    app.send_message(chat_id="me", text="Hello")
    app.resolve_peer(chat_id="@telegram")
    app.invoke("messages.getHistory", peer="@telegram", limit=3)

    for message in app.history("@telegram", limit=200):
        print(message.get("text"))

    @app.on_message(lambda message: message.get("text") == "hi")
    def greet(message):
        app.send_message(chat_id=message["chat"]["id"], text="Hello!")

    app.run()

Every method of this API is there: `getChatHistory` is `app.get_chat_history(…)` in Python and `app.getChatHistory({…})` in JavaScript. `invoke` calls any method of Telegram itself.

`python3 python/advanced.py` and `node javascript/advanced.mjs` use them for commands that you write yourself, in any chat. The command is then replaced by the answer. They send nothing at the start.

| Command | What it does | Python | JavaScript |
|---|---|---|---|
| `.ping` | time to Telegram and back | ✓ | ✓ |
| `.id @name` | id and access hash, without a name those of the chat | ✓ | ✓ |
| `.who @name` | about a person, in Python also as a reply | ✓ | ✓ |
| `.translate en` | translates the message you reply to | ✓ | ✓ |
| `.remind 20m drink water` | a scheduled message to yourself, with `s`, `m`, `h` or `d` | ✓ | ✓ |
| `.last 5` | the last messages of the chat | | ✓ |
| `.count word` | how many messages have this word | ✓ | |
| `.save` | forwards the message you reply to to Saved Messages, without a trace in the chat | ✓ | |
| `.mute` | mutes the chat for an hour | ✓ | |
| `.clean 10` | deletes your last messages in the chat, for everyone | ✓ | |

`python3 python/raw.py` calls [methods of Telegram itself](../docs/raw.md): it reads the last messages in Saved Messages, sends one there, changes it and deletes it again.

### Without a server

`python/solo.py` and `javascript/solo.mjs` need no running API: they start the program themselves and talk to it directly, see [Without a server](../docs/pipe.md). Each is a small client to copy into your own project, and a complete program too:

    export API_ID=12345 API_HASH=0123456789abcdef0123456789abcdef
    python3 python/solo.py
    node javascript/solo.mjs

The first start asks for phone number, code and password. The login stays in the folder `solo_data` (`FOLDER` changes it). It is a login of its own: do not use the folder `data` of a running API.

### With a Bot API library

Libraries made for bots work too. They only need the address of this server and the account's token.

| Library | Start | Needs |
|---|---|---|
| aiogram | `python3 python/aiogram_bot.py` | `pip install aiogram` |
| grammY | `node javascript/grammy_bot.mjs` | `npm install grammy`, run in `javascript/` |

The important line in aiogram:

    Bot(TOKEN, session=AiohttpSession(api=TelegramAPIServer.from_base("http://127.0.0.1:8090")))

and in grammY:

    new Bot(TOKEN, { client: { apiRoot: "http://127.0.0.1:8090" } })

### With a webhook

Here the API brings the messages to the program, instead of the program asking for them. They listen on port 9000 (`PORT` changes it), check the secret, and answer directly in the reply. They send nothing at the start.

    python3 python/webhook.py
    node javascript/webhook.mjs

Ctrl+C also removes the webhook. If a program is killed instead, the webhook stays set and `getUpdates` answers 409 until `deleteWebhook` is called.

## Good to know

* **Waiting messages are used up.** Everything that came in since the last program is handed to the program you start, and then it is gone from the queue. The messages stay in Telegram.
* Only one program per account can collect messages at a time.
* A program that is stopped right after an answer may get the last message once more at the next start.
* When Telegram asks to wait (error 429), the programs without a library wait as long as it says and try again.
* Your own messages have `"outgoing": true`, except in Saved Messages. That is why the examples compare `from.id` with the account's own number.
