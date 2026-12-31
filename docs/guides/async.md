---
title: With and without async
menu: With async
about: Every call works in plain functions and with await, also in one program.
for: python
---

In a plain `def`, a call waits for its answer by itself. Inside `async def`, write `await` in front of it. Both kinds of handlers can be used in one program:

```python
import asyncio

@app.on_message(filters.private & filters.command("hello"))
def hello(message):
    message.reply("Hello!")

@app.on_message(filters.private & filters.command("wait"))
async def wait(message):
    await asyncio.sleep(3)
    await message.reply("Here I am")
```

Without handlers:

```python
async def main():
    async with app:
        await app.send_message("me", "Hello")
        async for message in app.history("me", limit=10):
            print(message.text)

app.run(main())
```

::: warning
Inside `async def` never forget the `await`. Without it nothing is waited for, and you do not see an error.
:::

## Which one is better

* Without `async` a program is easier to write. Up to {:workers} such handlers run at the same time, each in a thread of its own.
* With `async` thousands of handlers can wait at the same time, and libraries such as `aiohttp` fit in.

If the task that waits for a download or an upload is cancelled, also by `asyncio.wait_for`, the transfer [ends as well](guide:files#stop-a-transfer).
