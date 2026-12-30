---
title: Rich messages
about: Messages with headings, tables, lists, quotes, formulas and media between the text.
---

Everything goes into `rich_message`, in one of three ways.

## As Markdown or HTML

```call
sendRichMessage {"chat_id": "me", "rich_message": {"markdown": "# Report\n\nAll **good**.\n\n| Day | Sold |\n|---|---|\n| Monday | 12 |"}}
```

```call
sendRichMessage {"chat_id": "me", "rich_message": {"html": "<h1>Report</h1><p>All <b>good</b>.</p>"}}
```

Telegram itself reads them.

## As blocks

The way they come back in a {RichMessage}:

```call
sendRichMessage {"chat_id": "me", "rich_message": {"blocks": [{"type": "heading", "size": 1, "text": "Report"}, {"type": "paragraph", "text": ["All ", {"type": "bold", "text": "good"}, "."]}, {"type": "table", "is_bordered": true, "cells": [[{"text": "Day", "is_header": true}, {"text": "Sold", "is_header": true}], [{"text": "Monday"}, {"text": "12", "align": "right"}]]}]}}
```

All kinds are under {RichBlock} and {RichText}. What comes back can be sent again as it is.

## In rich_message

| Field | What it says |
|---|---|
| `html`, `markdown` or `blocks` | The content, exactly one of them. |
| `media` | Files for `html` and `markdown`: a list of `id` and `media`, as in {sendMediaGroup}. In the text they are named by their `id`. |
| `is_rtl` | The text runs from right to left. |
| `skip_entity_detection` | Links, names and hashtags stay plain text. |

## Read and change

* A long message arrives with only its beginning: `is_partial` is {true} then. {getRichMessage} gets all of it.
* {editMessageText} changes one. It takes a `rich_message` instead of `text`.
* A [bot](guide:bots#a-long-answer-while-it-is-made) can show one while it is written, with {sendRichMessageDraft}.
