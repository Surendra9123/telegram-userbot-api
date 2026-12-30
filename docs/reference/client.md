---
title: Client
about: The settings of the client, and everything it can do besides the methods.
for: packages
---

A client is the way to one account:

```python
from telegram_userbot_api import Client

app = Client("my_account")
```

```js
import { Client } from "telegram-userbot-api";

const app = new Client("my_account");
```

Everything else, such as limits and the log, can be written into the file `.env` in the folder of the account, see [Settings](guide:settings).

```made client
```
