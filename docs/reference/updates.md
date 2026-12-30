---
title: Handlers by kind
menu: Handlers by kind
about: Everything you can react to, each with an example.
for: packages
---

Each kind of update has a function of its own. How they work together is under [Handlers](guide:handlers).

```made updates
```

## What Telegram does not tell

Telegram does not tell user accounts everything it tells bots:

* {on message_reaction} comes for reactions to messages of this account, as far as Telegram names the people. For all other messages there is {on message_reaction_count}.
* {on chat_join_request} comes to administrators who may invite people. Several requests in a short time can come together, `pending_count` says how many are open.
* A reaction or a new number of views is no {on edited_message}, although Telegram sends both in the same way as an edit. To tell them apart, the program compares the message with what it was before. It remembers the last 10,000 messages of each account until it is stopped. `edit_unconfirmed` marks an edit of an older message that could not be compared.
* Messages sent through this package are not reported. Those you send from other devices come with `outgoing`, except in Saved Messages.
