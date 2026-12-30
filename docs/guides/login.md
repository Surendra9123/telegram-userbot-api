---
title: Log in
about: First login, login without questions, QR code, and how to take a login with you.
for: packages
---

The first start asks for everything it needs. After that the login is in the folder with the name of the client, and nothing is asked again.

```python
app = Client("my_account")
```

```js
const app = new Client("my_account");
```

## Without questions

`api_id` and `api_hash` can be given, or stand in the environment as `API_ID` and `API_HASH`. A bot then needs only its token and asks nothing at all:

```python
app = Client(
    "my_bot",
    api_id=12345,
    api_hash="0123456789abcdef0123456789abcdef",
    bot_token="123456:AbC…",
)
```

```js
const app = new Client("my_bot", {
  apiId: 12345,
  apiHash: "0123456789abcdef0123456789abcdef",
  botToken: "123456:AbC…",
});
```

For a user account, {:phone_number} and {:password} leave only the question for the code.

## Where the login is

The name of the client can be a path, or the folder for it can be given:

```python
app = Client("shop", workdir="/data/logins")  # /data/logins/shop
app = Client("~/logins/shop")
```

```js
const app = new Client("shop", { workdir: "/data/logins" }); // /data/logins/shop
const other = new Client("~/logins/other");
```

The folder holds everything that belongs to the login. While the program is stopped, you can move it to another place or another computer.

## Take a login with you

{exportSessionString} gives the login of a user or a bot as one line of text. Whoever logs in with it needs no code, no password and no bot token.

```python
text = app.export_session_string(remove=True)

app = Client("my_account", session_string=text)
```

```js
const text = await app.exportSessionString({ remove: true });

const app = new Client("my_account", { sessionString: text });
```

A string from Pyrogram, Kurigram or Telethon works too. Pyrogram and Kurigram also read the one from here.

With {{`remove=True`||`remove: true`}} the account leaves this program and stays logged in at Telegram: that is the way to move it. Without it, the string is a copy for a safe place.

::: warning
Never use one login in two places at the same time, and never a copy of the folder. Telegram may end it for both, and the account has to log in again.
:::

::: warning
The folder and a session string give full control of the account. Keep them like a password.
:::

## Test servers

{:test_mode} logs in on Telegram's test servers.
