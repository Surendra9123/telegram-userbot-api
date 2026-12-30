---
title: Several programs at once
about: Let several programs on one computer use the same logins, without HTTP.
for: languages
---

`pipe` keeps the folder for itself. For several programs on one computer, start the program once for all of them (not on Windows):

```bash
./userbot_api share my_data
```

It listens on the socket `my_data/engine.sock`, which only your own user can open. Connect to it and exchange the same [lines of JSON](guide:protocol). `call` and `login` use it by themselves if it is there.

It ends a moment after the last program has left. With `share my_data keep` it stays.

The updates of an account go to one program at a time. If a second one calls `receiveUpdates` for the same account, the first one gets a line with `"ok": false`.

For programs on several computers there is the [HTTP server](guide:server).
