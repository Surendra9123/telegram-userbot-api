---
title: Your account
description: "Devices, privacy, limits and names: Session, Privacy, StarAmount, GlobalPrivacy, PasswordState, AccountLifetime, …"
parent: Types
nav_order: 7
generated: true
---

# Your account

Devices, privacy, limits and names. A `?` means: the field is only there if there is something to say.

* [Session](#session)
* [Privacy](#privacy)
* [StarAmount](#staramount)
* [GlobalPrivacy](#globalprivacy)
* [PasswordState](#passwordstate)
* [AccountLifetime](#accountlifetime)
* [EmojiStatus](#emojistatus)
* [MyName](#myname)
* [MyDescription](#mydescription)
* [MyShortDescription](#myshortdescription)
* [Limits](#limits)
* [LimitUse](#limituse)
* [ProxyState](#proxystate)
* [Proxy](#proxy)
* [ProxyCheck](#proxycheck)
{: .names }

## Session

A device or program that is logged in to this account.

| Field | Type | Meaning |
|---|---|---|
| `session_id` | text | Its number, for `terminateSession`. `0` for this program. |
| `is_current` | true or false | It is this program. |
| `is_official_app` | true or false | It is an app of Telegram. |
| `is_unconfirmed` | true or false | It is new, and nobody has said yet that it is right. |
| `is_password_pending` | true or false | It still has to give the password. |
| `can_accept_secret_chats` | true or false | It takes secret chats. |
| `can_accept_calls` | true or false | It takes calls. |
| `device` | text | The device. |
| `platform` | text | The system, such as `Android`. |
| `system_version` | text | Its version. |
| `app_name` | text | The program. |
| `app_version` | text | Its version. |
| `ip` | text | The address it was last used from. |
| `country` | text | The country of this address. |
| `region` | text | The part of this country. |
| `api_id` | number | The `api_id` of the program. |
| `date` | number | When it was logged in. |
| `last_active_date` | number | When it was last used. |
{: .fields }

**Answer of** [`getMySessions`](../user-methods.md#your-account) (a list)

```json
{
  "session_id": "8172635445362718293",
  "is_current": false,
  "is_official_app": true,
  "is_unconfirmed": false,
  "is_password_pending": false,
  "can_accept_secret_chats": false,
  "can_accept_calls": false,
  "device": "Pixel 9",
  "platform": "Android",
  "system_version": "SDK 36",
  "app_name": "Telegram Android",
  "app_version": "12.2.0",
  "ip": "203.0.113.5",
  "country": "Germany",
  "region": "Berlin",
  "api_id": 12345,
  "date": 1798416000,
  "last_active_date": 1798419600
}
```

## Privacy

Who may see something or do something.

| Field | Type | Meaning |
|---|---|---|
| `setting` | text | Which [setting](../user-methods.md#your-account) it is. |
| `privacy` | text | `everybody`, `contacts`, `close_friends` or `nobody`. |
| `allowed_chats` | list of [Chat](chats.md#chat) | People and members of these groups may, whatever `privacy` says. |
| `forbidden_chats` | list of [Chat](chats.md#chat) | People and members of these groups may not, whatever `privacy` says. |
| `allow_premium_users` | true or false | Everybody with Telegram Premium may. |
| `allow_bots` | true or false | Web apps and bots may. |
{: .fields }

**Answer of** [`getPrivacy`](../user-methods.md#your-account), [`setPrivacy`](../user-methods.md#your-account)

```json
{
  "setting": "last_seen",
  "privacy": "contacts",
  "allowed_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "forbidden_chats": [],
  "allow_premium_users": false,
  "allow_bots": false
}
```

## StarAmount

An amount of Telegram Stars.

| Field | Type | Meaning |
|---|---|---|
| `amount` | number | Whole stars. |
| `nanostar_amount`? | number | The rest, in billionths of a star. |
{: .fields }

**Answer of** [`getBusinessAccountStarBalance`](../bots.md#business-accounts), [`getMyStarBalance`](../user-methods.md#your-account)

**Update** `star_balance`

**Part of** [SuggestedPostChange](service.md#suggestedpostchange)

```json
{
  "amount": 250
}
```

## GlobalPrivacy

What happens with messages of strangers, and more.

| Field | Type | Meaning |
|---|---|---|
| `archive_and_mute_new_chats` | true or false | New chats with strangers go to the archive. |
| `keep_unmuted_chats_archived` | true or false | Chats stay in the archive, even if they are not muted. |
| `keep_chats_from_folders_archived` | true or false | The same for chats that are in a folder. |
| `show_read_date` | true or false | Others see when you have read their message. |
| `allow_new_chats_from_unknown_users` | true or false | Strangers may write without Telegram Premium. |
| `incoming_paid_message_star_count`? | number | How many Telegram Stars strangers pay for a message. |
| `show_gift_button` | true or false | The app shows a button for gifts. |
| `accepted_gift_types` | [GiftTypes](chats.md#gifttypes) | Which gifts are welcome. |
{: .fields }

**Answer of** [`getGlobalPrivacySettings`](../user-methods.md#your-account), [`setGlobalPrivacySettings`](../user-methods.md#your-account)

```json
{
  "archive_and_mute_new_chats": false,
  "keep_unmuted_chats_archived": false,
  "keep_chats_from_folders_archived": false,
  "show_read_date": true,
  "allow_new_chats_from_unknown_users": true,
  "show_gift_button": false,
  "accepted_gift_types": {"unlimited_gifts": false, "limited_gifts": false, "unique_gifts": false, "premium_subscription": false, "gifts_from_channels": false}
}
```

## PasswordState

What is known about the password of this account.

| Field | Type | Meaning |
|---|---|---|
| `has_password` | true or false | There is one. |
| `has_recovery_email` | true or false | It can be reset by mail. |
| `hint`? | text | The hint. |
| `email_unconfirmed_pattern`? | text | This address waits for its code, see `confirmMyRecoveryEmail`. |
| `login_email_pattern`? | text | The address that gets the login code. |
| `pending_reset_date`? | number | When the password will be reset. |
{: .fields }

**Answer of** [`getMyPasswordState`](../user-methods.md#your-account), [`setMyPassword`](../user-methods.md#your-account)

```json
{
  "has_password": true,
  "has_recovery_email": false
}
```

## AccountLifetime

How long this account lives without being used.

| Field | Type | Meaning |
|---|---|---|
| `days` | number | After so many days it is deleted. |
{: .fields }

**Answer of** [`getAccountLifetime`](../user-methods.md#your-account)

```json
{
  "days": 365
}
```

## EmojiStatus

An emoji behind the name.

| Field | Type | Meaning |
|---|---|---|
| `custom_emoji_id` | text | The custom emoji. |
| `expiration_date`? | number | How long it stays. |
{: .fields }

**Answer of** [`getDefaultEmojiStatuses`](../user-methods.md#your-account) (a list)

```json
{
  "custom_emoji_id": "5368324170671202286"
}
```

## MyName

The name of this account.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | First and last name. |
{: .fields }

**Answer of** [`getMyName`](../bot-methods.md#everything-else)

```json
{
  "name": "Anna Smith"
}
```

## MyDescription

What the profile says.

| Field | Type | Meaning |
|---|---|---|
| `description` | text | The bio. |
{: .fields }

**Answer of** [`getMyDescription`](../bot-methods.md#everything-else)

```json
{
  "description": "Likes cats"
}
```

## MyShortDescription

The same as [MyDescription](#mydescription), under the other name the Bot API has for it.

| Field | Type | Meaning |
|---|---|---|
| `short_description` | text | The bio. |
{: .fields }

**Answer of** [`getMyShortDescription`](../bot-methods.md#everything-else)

```json
{
  "short_description": "Likes cats"
}
```

## Limits

What this account may use here, and what it uses.

| Field | Type | Meaning |
|---|---|---|
| `limits` | object | The limits by name, in small letters as in [Settings](../settings.md), such as `requests_per_second`. 0: no limit. |
| `used` | [LimitUse](#limituse) | What is used now. |
{: .fields }

**Answer of** [`getLimits`](../bot-methods.md#sending-files-and-updates)

```json
{
  "limits": {"requests_per_second": 0, "messages_per_minute": 0, "updates": 100000},
  "used": {"updates": 12, "updates_bytes": 4821, "requests_at_once": 1, "known_people": 860, "known_chats": 94, "disk_bytes": 1236992}
}
```

## LimitUse

What an account uses now.

| Field | Type | Meaning |
|---|---|---|
| `updates` | number | Updates that wait to be fetched. |
| `updates_bytes` | number | Their size. |
| `requests_at_once` | number | Requests that are running. |
| `known_people` | number | People whose [access hash](../access-hashes.md) is stored. |
| `known_chats` | number | The same for groups and channels. |
| `disk_bytes` | number | Size of the database. |
{: .fields }

**Part of** [Limits](#limits)

## ProxyState

How this account reaches Telegram.

| Field | Type | Meaning |
|---|---|---|
| `proxies` | list of [Proxy](#proxy) | The proxies, in the order you gave them. The first one that works is used. |
| `current`? | text | The one in use, such as `socks5://10.0.0.1:1080`, or `direct`. |
| `transport` | text | How the packets are packed, see [Proxies](../proxies.md#transports) |
| `is_own` | true or false | Only for this account. `false`: from the settings of the program. |
| `is_connected` | true or false | There is a connection right now. |
{: .fields }

**Answer of** [`getProxy`](../proxies.md#methods)

```json
{
  "proxies": [{"scheme": "socks5", "hostname": "10.0.0.1", "port": 1080}],
  "current": "socks5://10.0.0.1:1080",
  "transport": "abridged",
  "is_own": true,
  "is_connected": true
}
```

## Proxy

A proxy. Passwords and secrets are never shown.

| Field | Type | Meaning |
|---|---|---|
| `scheme` | text | The kind: `socks5`, `socks4`, `http`, `https`, `mtproto`, `ws`, … or `direct` for none. |
| `hostname`? | text | The address. |
| `port`? | number | The port. |
| `username`? | text | The name for it. |
| `path`? | text | The path of a websocket. |
| `domain`? | text | The website it looks like, for `mtproto`. |
{: .fields }

**Part of** [ProxyState](#proxystate), [ProxyCheck](#proxycheck)

## ProxyCheck

Whether a proxy works.

| Field | Type | Meaning |
|---|---|---|
| `proxy` | [Proxy](#proxy) | Which one. |
| `is_working` | true or false | Telegram has answered through it. |
| `seconds`? | decimal number | How long that took. |
| `error`? | text | Why it does not work. |
{: .fields }

**Answer of** [`checkProxy`](../proxies.md#methods) (a list)

```json
{
  "proxy": {"scheme": "socks5", "hostname": "10.0.0.1", "port": 1080},
  "is_working": true,
  "seconds": 0.041
}
```

