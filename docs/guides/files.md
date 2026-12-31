---
title: Files
about: Send files, download them, show the progress, and work with streams.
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

## Progress

Every method that uploads a file, and every download, can tell how far it is:

```python
def show(done, total):
    print(f"{done} of {total} bytes")

app.send_video("me", "film.mp4", progress=show)
app.download(message, progress=show)
```

```js
const progress = (done, total) => console.log(`${done} of ${total} bytes`);

await app.sendVideo("me", "film.mp4", { progress });
await app.download(message, { progress });
```

* The function is called up to ten times a second. In the last call both numbers are the same.
* It may be slow or `async`. The transfer goes on meanwhile, and calls never pile up: the next one gets the newest numbers.
* `total` is 0 as long as nobody knows the size, which is so for a [stream](#send-a-stream). In an album the numbers count for all files together, and `total` grows with every file that begins.
* An error in the function ends the transfer, and the method {{raises||throws}} it.
* A `file_id` is not uploaded, so there is no progress either.

Telegram does not let you edit a message ten times a second. To show the progress in a message, wait a few seconds in the function:

```python
import asyncio

@app.on_message(filters.document)
async def keep(client, message):
    answer = await message.reply("0 %")

    async def show(done, total):
        text = f"{done * 100 // total} %"
        await client.edit_message_text(answer.chat.id, answer.id, text)
        await asyncio.sleep(3)

    await message.download(progress=show)
```

```js
import { setTimeout as pause } from "node:timers/promises";

app.onMessage(filters.document, async (message, client) => {
  const answer = await message.reply("0 %");
  const progress = async (done, total) => {
    const text = `${Math.floor((done * 100) / total)} %`;
    await client.editMessageText(answer.chat.id, answer.id, text);
    await pause(3000);
  };
  await message.download({ progress });
});
```

## Stop a transfer

{{With `async`, cancel it. Without `async`, let the progress function raise an error.||Give it a `signal`, as you would give it to `fetch`.}}

```python
sending = app.send_video("me", "film.mp4")
await asyncio.sleep(10)
sending.cancel()

await asyncio.wait_for(app.download(message), timeout=60)
```

```js
const stop = new AbortController();
const sending = app.sendVideo("me", "film.mp4", { signal: stop.signal });
setTimeout(() => stop.abort(), 10_000);
await sending;

await app.download(message, { signal: AbortSignal.timeout(60_000) });
```

The unfinished file of a download is deleted. The message of a stopped upload is not sent, unless the whole file was already there and the message on its way.

## Read piece by piece

`stream` reads a file without saving it. Only a few MB of it are in memory at a time, however big it is:

```python
import hashlib

seen = hashlib.sha256()
for piece in app.stream(message):
    seen.update(piece)

start = b"".join(app.stream(message, limit=1000))
rest = app.stream(message, offset=1000)
end = b"".join(app.stream(message, offset=-128))
```

```js
import { createHash } from "node:crypto";

const seen = createHash("sha256");
for await (const piece of app.stream(message)) seen.update(piece);

for await (const piece of app.stream(message, { offset: 1000, limit: 500 })) console.log(piece);
for await (const piece of app.stream(message, { offset: -128 })) console.log(piece);
```

`offset` and `limit` count bytes, and a negative `offset` counts from the end of the file. A piece has up to 1 MiB. {{Inside `async def` write `async for`.||}}

## Send a stream

A file does not have to be complete, or even exist, when you send it. {{Generators, with or without `async`, the output of other programs, and open files that can only be read once||Generators, streams of Node.js and of the web, and a `Blob`}} are uploaded while they are made:

```python
import subprocess

def numbers():
    for number in range(5_000_000):
        yield f"{number}\n".encode()

app.send_document("me", numbers(), file_name="numbers.txt")

packed = subprocess.Popen(["tar", "-cz", "photos"], stdout=subprocess.PIPE)
app.send_document("me", packed.stdout, file_name="photos.tar.gz")

app.send_document("@friend", message.stream(), file_name="film.mp4")
```

```js
import { spawn } from "node:child_process";

function* numbers() {
  for (let number = 0; number < 5_000_000; number++) yield `${number}\n`;
}
await app.sendDocument("me", { data: numbers(), name: "numbers.txt" });

const packed = spawn("tar", ["-cz", "photos"]);
await app.sendDocument("me", { data: packed.stdout, name: "photos.tar.gz" });

await app.sendDocument("@friend", { data: message.stream(), name: "film.mp4" });
```

If the source fails halfway, nothing is sent, and the method {{raises||throws}} its error.
