---
title: Ask questions
menu: Ask questions
about: Send a question and wait for the answer, in the middle of a handler.
for: packages
---

```python
@app.on_message(filters.command("order"))
async def order(message):
    name = await message.ask("What is your name?", timeout=60)
    size = await message.ask(f"{name.text}, which size?", filters.regex("^(S|M|L)$"))
    await size.reply("Thank you!")
```

```js
app.onMessage(filters.command("order"), async (message) => {
  const name = await message.ask("What is your name?", { timeout: 60 });
  const size = await message.ask(`${name.text}, which size?`, filters.regex(/^(S|M|L)$/));
  await size.reply("Thank you!");
});
```

| Call | Waits for |
|---|---|
| `message.ask(text)` | The next message of the same person in the same chat. |
| `app.ask(chat, text)` | The next message of anybody in that chat. |
| `app.listen(filters)` | The next message that fits, without sending anything. |
| `{{app.listen(filters, kind="message_reaction")||app.listen(filters, { kind: "message_reaction" })}}` | Another kind of update. |

After `timeout` seconds they raise {{`TimeoutError`||an error with the name `TimeoutError`}}. {{They work in functions without `async` as well.||}}

A message that is waited for does not go to the other handlers. One from before the question is never the answer: it goes to the other handlers, also if it arrives while the question is being sent.
