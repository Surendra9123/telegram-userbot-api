---
title: Several files
about: Put the handlers of a bigger program into a folder of plugins.
for: packages
---

Put the handlers into files of a folder, and give the folder to the client:

```python
app = Client("my_account", plugins="plugins")
```

```js
const app = new Client("my_account", { plugins: "plugins" });
```

::: python
`plugins/hello.py`:

```python
from telegram_userbot_api import Client, filters

@Client.on_message(filters.command("hello"))
def hello(message):
    message.reply("Hello!")

ping = Client.on_message(filters.command("ping")).reply("pong")
```

An [action](guide:actions) needs a name here, such as `ping`. Otherwise it is not found.
:::

::: javascript
Every file gives a function that gets the client, for example `plugins/hello.mjs`:

```js
import { filters } from "telegram-userbot-api";

export default (app) => {
  app.onMessage(filters.command("hello"), (message) => message.reply("Hello!"));
  app.onMessage(filters.command("ping")).reply("pong");
};
```
:::

To load only some of them:

```python
plugins = {"root": "plugins", "include": ["hello"], "exclude": ["admin.old"]}
app = Client("my_account", plugins=plugins)
```

```js
const plugins = { root: "plugins", include: ["hello"], exclude: ["admin.old"] };
const app = new Client("my_account", { plugins });
```
