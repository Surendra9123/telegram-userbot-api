---
title: Receive messages
about: Get new messages and other updates, and say which kinds you want.
for: languages
---

An update tells that something has happened. Each has a number and one field, named after its kind:

```json
{
  "update_id": 512346,
  "message": {
    "message_id": 42,
    "date": 1798416000,
    "chat": {"id": 1234567, "type": "private", "first_name": "Anna"},
    "text": "Hello"
  }
}
```

There are [many kinds](page:updates): messages, reactions, stories, calls, join requests and more.

## Without a server

The programs for each language have a loop that goes through the messages. Behind it is the method `receiveUpdates`. After it, every update comes as a line of its own:

```json
{"id": 2, "method": "receiveUpdates", "params": {"allowed_updates": ["message", "message_reaction"]}}
```

`allowed_updates` says which kinds you want. Until the call the updates wait, so nothing is lost before your program is ready.

A busy account gets thousands of messages your program does not care about. With [handlers](guide:handlers) the program sorts them out itself.

## Over HTTP

Ask for updates with {getUpdates}. It waits up to `timeout` seconds until there are some:

```bash
curl -s "http://127.0.0.1:8090/user$TOKEN/getUpdates" -d timeout=30 -d offset=512347
```

With an `offset` one higher than the last `update_id` you say that you have everything before it. Or let the server bring them to your program with a [webhook](guide:webhooks).

## Good to know

* Everything that came in since your program ran last is handed over first. Then it is gone from the queue, but the messages stay in Telegram.
* Only one program can collect the updates of an account at a time.
* Your own messages have `"outgoing": true`, except in Saved Messages. That is why the examples compare `from.id` with the account's own number.
* Messages you send from other devices come too. Messages sent through this API are not reported.
