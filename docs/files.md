---
title: Files
description: Send and download files up to 4 GB
nav_order: 7
---

# Files

## Send

A file to send can be

* uploaded in a form: `curl -F chat_id=me -F photo=@cat.jpg …/sendPhoto`; other parameters can name it with `attach://<field>`
  (with curl, write a user name as `--form-string chat_id=@name`, because `-F` takes `@` for a file)
* a `file_id` from a message this account has seen, also one that the Bot API, Pyrogram or Kurigram gave to the same account
* a link, `http://…` or `https://…`, which this server then downloads
* a file on this server: `file:///home/me/cat.jpg` (never one from `data/`)

Files may have up to 2 GB, with Telegram Premium 4 GB.

## Download

Ask `getFile` and then fetch

```text
http://127.0.0.1:8090/file/user<token>/<file_path>
```

The file comes straight from Telegram and is not kept on this server. `Range` works, so a download can be resumed.
A `file_id` belongs to one account. It works as long as the message, profile or sticker set it came from exists.

A `file_id` of another program does not say how big the file is. `getFile` gives no `file_size` for it then, and a download of more than 1 MB comes without `Content-Length` and always whole. For a user account it stops working when Telegram's reference in it has expired, because nobody knows which message it came from.
