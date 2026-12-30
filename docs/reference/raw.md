---
title: Telegram's own methods
menu: How to call them
about: Call every method of the Telegram API directly, with an example for each in every language.
for: raw
---

Everything Telegram's own apps can do is a method of the Telegram API, and all of them can be called directly. They are named like `messages.getHistory`.

```call
raw/messages.getHistory {"peer": "@telegram", "limit": 3}
```

The pages are made from [Telegram's list](repo:source/schema/api.tl) and [short descriptions](repo:source/schema/methods.txt). The values in the examples are made up, put in your own. For most things there is an easier [method](page:methods) in this program.

## Parameters

* Chats, users and channels may be a number, a `@username` or `me`.
* A message in a list like `"id": [42]` is just its number.
* Other objects name their type in `_`, for example `{"_": "messageEntityBold", "offset": 0, "length": 3}`. All of them are under [Types](page:raw-types).
* Bytes are written in base64. Numbers may also be sent as text.
* `random_id` is filled in, and reading methods have usual values for `limit`, `hash` and `offset_…`.
* If something is missing or wrong, error 400 says which parameter it is.

The answer is Telegram's own, with the name of every object in `_`.

Requests go to the data center of the account. [Without a server](guide:protocol#requests), the field `dc` sends one to another data center.

## Examples

A message with bold text. Positions are counted in UTF-16 units, so most emoji count as two:

```call
raw/messages.sendMessage {"peer": "me", "message": "Hello from a raw method", "entities": [{"_": "messageEntityBold", "offset": 0, "length": 5}]}
```

Who may see when the account was last online: only contacts.

```call
raw/account.setPrivacy {"key": {"_": "inputPrivacyKeyStatusTimestamp"}, "rules": [{"_": "inputPrivacyValueAllowContacts"}, {"_": "inputPrivacyValueDisallowAll"}]}
```

The photos of a chat, newest first:

```call
raw/messages.search {"peer": "@telegram", "filter": {"_": "inputMessagesFilterPhotos"}, "limit": 10}
```

The stories of a channel:

```call
raw/stories.getPeerStories {"peer": "@telegram"}
```

## All methods

```made raw
```
