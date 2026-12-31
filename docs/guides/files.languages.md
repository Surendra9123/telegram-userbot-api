---
title: Files
about: Send and download files, with and without a server, and show the progress.
for: languages
---

## Send

A file to send is one of these:

* `file:///home/me/cat.jpg`, a file on this computer. While it stays unchanged, it is uploaded only once an hour, however often an account sends it.
* `https://example.com/cat.jpg`, an address on the web.
* A `file_id` from a message this account has seen. One that the Bot API, Pyrogram or Kurigram gave to the same account works too.

```call
sendPhoto {"chat_id": "me", "photo": "cat.jpg", "caption": "My cat"}
```

Over HTTP it can also be uploaded in a form. Other parameters can name it with `attach://<field>`:

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/sendPhoto" -F chat_id=me -F photo=@cat.jpg
```

With curl, write a user name as `--form-string chat_id=@name`, because `-F` takes `@` for a file.

Files may have up to 2 GB, with Telegram Premium 4 GB.

## Pictures with a link

Telegram itself fetches a picture that you send as a photo with a link, so it costs no traffic here. If Telegram cannot use the link, for example because the picture has more than 5 MB, this program downloads and uploads it. It always does that for other files, for photos of stories and profiles, and for links with a password or to an address inside your own network.

Telegram may remember for a while what was behind a link. If the picture there changes, add something new to the link each time, such as `?v=2`.

## Download

[Without a server](guide:protocol), `downloadFile` saves a `file_id` as the file `path`:

```json
{"id": 3, "method": "downloadFile", "params": {"file_id": "AgACAgIAAxkB…", "path": "/home/me/photo.jpg"}}
```

Until it is complete, the file is called `path` with `.part` at the end. `downloadPart` gives a piece of the file without saving it. [How far a transfer is, and how to stop it](guide:protocol#files)

Over HTTP, ask {getFile} and then fetch the `file_path` it gives:

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/getFile" -d file_id=AgACAgIAAxkB…
curl -O "http://127.0.0.1:8090/file/user$TOKEN/photos/file_7.jpg"
```

The file comes straight from Telegram and is not kept on the server. `Range` works, so a download can be resumed.

## How long a file_id works

A `file_id` belongs to one account. It works as long as the message, profile or sticker set it came from exists.

One of another program does not say how big the file is. `getFile` gives no `file_size` for it then, and a download of more than 1 MB comes without `Content-Length` and always whole. For a user account it stops working when Telegram's reference in it has expired, because nobody knows which message it came from.
