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
* a link, `http://…` or `https://…`
* a file on this server: `file:///home/me/cat.jpg` (never one from `data/`). While it stays unchanged, it is uploaded only once an hour, however often an account sends it

Files may have up to 2 GB, with Telegram Premium 4 GB.

Telegram itself fetches a picture that you send as a photo with a link, as in the Bot API and in Kurigram, so it costs no traffic here. If Telegram cannot use the link, for example because the picture has more than 5 MB, this server downloads and uploads it. It always does that for other files, for photos of stories and profiles, and for links with a password or to an address inside your own network. Telegram may remember for a while what was behind a link. If the picture there changes, add something new to the link each time, such as `?v=2`.

## Download

Ask `getFile` and then fetch

```text
http://127.0.0.1:8090/file/user<token>/<file_path>
```

The file comes straight from Telegram and is not kept on this server. `Range` works, so a download can be resumed.
A `file_id` belongs to one account. It works as long as the message, profile or sticker set it came from exists.

A `file_id` of another program does not say how big the file is. `getFile` gives no `file_size` for it then, and a download of more than 1 MB comes without `Content-Length` and always whole. For a user account it stops working when Telegram's reference in it has expired, because nobody knows which message it came from.
