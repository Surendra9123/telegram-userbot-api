---
title: Rich messages
description: Messages with headings, tables, lists, formulas, buttons and media between the text
parent: Methods
nav_order: 2.3
---

# Rich messages

A rich message has headings, tables, lists, quotes, formulas and media between the text. Everything goes into `rich_message`, in one of three ways.

As HTML:

```bash
curl -s localhost:8090/user<token>/sendRichMessage -H 'Content-Type: application/json' -d '{
  "chat_id": "me",
  "rich_message": {"html": "<h1>Report</h1><p>All <b>good</b>.</p><table bordered><tr><th>Day</th><th>Sold</th></tr><tr><td>Monday</td><td>12</td></tr></table>"}
}'
```

As Markdown:

```python
app.send_rich_message("me", {"markdown": "# Report\n\nAll **good**.\n\n| Day | Sold |\n|---|---|\n| Monday | 12 |"})
```

Or as blocks, the way they come back in a [RichMessage](types/rich.md#richmessage):

```python
app.send_rich_message("me", {"blocks": [
    {"type": "heading", "size": 1, "text": "Report"},
    {"type": "paragraph", "text": ["All ", {"type": "bold", "text": "good"}, "."]},
    {"type": "table", "is_bordered": True, "cells": [
        [{"text": "Day", "is_header": True}, {"text": "Sold", "is_header": True}],
        [{"text": "Monday"}, {"text": "12", "align": "right"}],
    ]},
    {"type": "details", "summary": "More", "blocks": [{"type": "photo", "photo": {"type": "photo", "media": "chart.png"}}]},
]})
```

| Method | Parameters | Answer |
|---|---|---|
| `sendRichMessage` | `chat_id`, `rich_message`, and what `sendMessage` takes: `reply_parameters`, `reply_markup`, `schedule_date`, … | [Message](types/messages.md#message), the content is in `rich_message` |
| `getRichMessage` | `chat_id`, `message_id`: a long message arrives with only its beginning (`is_partial`), this gets all of it | [Message](types/messages.md#message) |

A rich message is changed with `editMessageText`, which takes a `rich_message` instead of `text`. Bots can also show one while it is written: [sendRichMessageDraft](bots.md#messages-that-are-still-being-written).

## In rich_message

| Field | |
|---|---|
| `html`, `markdown` or `blocks` | the content, exactly one of them |
| `media` | files for `html` and `markdown`: a list of `id` and `media` (as in `sendMediaGroup`). In the text they are named by their `id` |
| `is_rtl` | from right to left |
| `skip_entity_detection` | links, names and hashtags stay plain text |

HTML and Markdown are read by Telegram itself. The [blocks](types/rich.md#richblock) and [texts](types/rich.md#richtext) are those of the Bot API, and what comes back can be sent again as it is.
