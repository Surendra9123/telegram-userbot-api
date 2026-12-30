---
title: Files
about: Send files, download them, and where they are kept.
for: packages
---

## Send

A file is a path, an address on the web, {{bytes, an open file||a `Buffer`, a `Buffer` with a name}} or a `file_id`:

```python
app.send_photo("me", "cat.jpg", caption="My cat")
app.send_photo("me", "https://example.com/cat.jpg")
app.send_document("me", b"some text", caption="From memory")
app.send_photo("me", message.photo[-1].file_id)
```

```js
await app.sendPhoto("me", "cat.jpg", { caption: "My cat" });
await app.sendPhoto("me", "https://example.com/cat.jpg");
await app.sendDocument("me", { data: Buffer.from("some text"), name: "notes.txt" });
await app.sendPhoto("me", message.photo.at(-1).file_id);
```

* A file may have up to 2 GB, with Telegram Premium 4 GB.
* A `file_id` comes from a message this account has seen. One that the Bot API, Pyrogram or Kurigram gave to the same account works too. Nothing is uploaded again.
* While a file on the disk stays unchanged, it is uploaded only once an hour, however often an account sends it.
* A picture with a link is fetched by Telegram itself, if it can. Telegram may remember for a while what was behind a link. If the picture there changes, add something new to the link each time, such as `?v=2`.

Several photos or files in one message are an album: {sendMediaGroup}.

## Download

```python
@app.on_message(filters.document)
def keep(message):
    path = message.download()
    print("Saved as", path)
```

```js
app.onMessage(filters.document, async (message) => {
  const path = await message.download();
  console.log("Saved as", path);
});
```

{client.download} also takes a `file_id`. While a file is not complete, it has `.part` at the end of its name.

## Where files are

Downloads are put into `downloads` in the current folder. Both the folder and the name can be chosen:

```python
app = Client("my_account", download_dir="/data/files")

app.download(message)                    # /data/files/photo.jpg
app.download(message, "today/")          # /data/files/today/photo.jpg
app.download(message, "/tmp/first.jpg")  # /tmp/first.jpg
```

```js
const app = new Client("my_account", { downloadDir: "/data/files" });

await app.download(message); // /data/files/photo.jpg
await app.download(message, "today/"); // /data/files/today/photo.jpg
await app.download(message, "/tmp/first.jpg"); // /tmp/first.jpg
```

Without {:download_dir} a relative path counts from the current folder.
