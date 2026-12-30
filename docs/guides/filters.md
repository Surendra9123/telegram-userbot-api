---
title: Filters
about: Say which messages you want, with ready filters, fields and your own functions.
for: packages
---

[All filters](page:filter-list) work with every kind of update, as long as it has the field they look at.

## Combine them

```python
@app.on_message(filters.private & (filters.photo | filters.video) & ~filters.bot)
def picture(message):
    ...
```

```js
const picture = filters.any(filters.photo, filters.video);

app.onMessage(filters.privateChat, picture, filters.not(filters.bot), (message) => {
  // …
});
```

::: python
`&` means and, `|` means or, `~` means not. Put brackets around `|`.
:::

::: javascript
All filters in front of the function must fit. ``filters.any(a, b)`` fits if one of them does, ``filters.not(a)`` if it does not.
:::

## Commands

`filters.command("ping")` fits `.ping` and `/ping`. The words are then in `message.command`:

```python
@app.on_message(filters.me & filters.command(["remind", "r"]))
def remind(message):
    print(message.command)  # ["remind", "20m", "drink", "water"]

@app.on_message(filters.command("ping", prefixes="!"))
def ping(message):
    message.reply("pong")
```

```js
app.onMessage(filters.me, filters.command(["remind", "r"]), (message) => {
  console.log(message.command); // ["remind", "20m", "drink", "water"]
});

app.onMessage(filters.command("ping", "!"), (message) => message.reply("pong"));
```

## Patterns

```python
@app.on_message(filters.regex(r"(\d+) euros"))
def price(message):
    print(message.matches.group(1))
```

```js
app.onMessage(filters.regex(/(\d+) euros/), (message) => {
  console.log(message.matches[1]);
});
```

## Any field

`filters.field` looks at one field of the update:

```python
filters.field("document.mime_type", "application/pdf")  # it has one of these values
filters.field("reply_markup")                           # it is there at all
```

```js
filters.field("document.mime_type", "application/pdf"); // it has one of these values
filters.field("reply_markup"); // it is there at all
```

## Lists that change

{filters.user} and {filters.chat} can change while the program runs:

```python
helpers = filters.user(["@anna"])

@app.on_message(helpers & filters.command("add"))
def add(message):
    helpers.add(message.command[1])
```

```js
const helpers = filters.user(["@anna"]);

app.onMessage(helpers, filters.command("add"), (message) => {
  helpers.add(message.command[1]);
});
```

`remove` takes somebody out again.

## Your own

A function is a filter too{{, also one with `async`||, also one with `async`}}. It runs in your program, after the other filters have sorted out most of it:

```python
def long_text(message):
    return len(message.text) > 500

@app.on_message(filters.text & filters.create(long_text))
def long(message):
    ...
```

```js
const longText = (message) => message.text.length > 500;

app.onMessage(filters.text, longText, (message) => {
  // …
});
```
