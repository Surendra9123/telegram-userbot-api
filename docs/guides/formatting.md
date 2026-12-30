---
title: Formatting
about: Bold words, links, quotes and code, written as HTML or Markdown.
---

Text is sent as it is. For formatting, say with `parse_mode` how it is written:

```call
sendMessage {"chat_id": "me", "text": "<b>Bold</b>, <i>italic</i> and <a href='https://example.com'>a link</a>", "parse_mode": "HTML"}
```

::: python
Or once for everything: `Client("my_account", parse_mode="HTML")`.
:::

::: javascript
Or once for everything: `new Client("my_account", { parseMode: "HTML" })`.
:::

| Looks | `HTML` | `MarkdownV2` |
|---|---|---|
| **bold** | ``<b>bold</b>`` | ``*bold*`` |
| *italic* | ``<i>italic</i>`` | ``_italic_`` |
| underlined | ``<u>underlined</u>`` | ``__underlined__`` |
| crossed out | ``<s>crossed out</s>`` | ``~crossed out~`` |
| hidden | ``<tg-spoiler>hidden</tg-spoiler>`` | ``\|\|hidden\|\|`` |
| [link](https://example.com) | ``<a href="https://example.com">link</a>`` | ``[link](https://example.com)`` |
| person | ``<a href="tg://user?id=1234567">Anna</a>`` | ``[Anna](tg://user?id=1234567)`` |
| `code` | ``<code>code</code>`` | `` `code` `` |
| block of code | ``<pre><code class="language-python">print()</code></pre>`` | ```` ```python print()``` ```` |
| quote | ``<blockquote>quote</blockquote>`` | ``>quote`` at the start of a line |
| long quote, folded | ``<blockquote expandable>quote</blockquote>`` | ``**>quote\|\|`` |
| custom emoji | ``<tg-emoji emoji-id="5368324170671202286">👍</tg-emoji>`` | ``![👍](tg://emoji?id=5368324170671202286)`` |

* In `HTML`, write `&lt;`, `&gt;` and `&amp;` for `<`, `>` and `&` that belong to the text.
* In `MarkdownV2`, put a `\` in front of ``_ * [ ] ( ) ~ ` > # + - = | { } . !`` when they belong to the text.
* `Markdown` is the older kind of the Bot API with only bold, italic, links and code.

## Without signs in the text

`entities` gives the same as a list of {MessageEntity}. Positions are counted in UTF-16 units, so most emoji count as two:

```call
sendMessage {"chat_id": "me", "text": "Hello world", "entities": [{"type": "bold", "offset": 0, "length": 5}]}
```

What you receive comes the same way: the plain text in `text`, the formatting in `entities`.

For headings, tables and lists there are [rich messages](guide:rich).
