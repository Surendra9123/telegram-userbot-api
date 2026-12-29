---
title: Your account
description: "Devices, privacy, limits and names: Session, Privacy, StarAmount, MyName, MyDescription, MyShortDescription, …"
parent: Types
nav_order: 7
generated: true
---

# Your account

Devices, privacy, limits and names. A `?` means: the field is only there if there is something to say.

* [Session](#session)
* [Privacy](#privacy)
* [StarAmount](#staramount)
* [MyName](#myname)
* [MyDescription](#mydescription)
* [MyShortDescription](#myshortdescription)
* [Limits](#limits)
* [LimitUse](#limituse)
{: .names }

## Session

A device or program that is logged in to this account.

| Field | Type | Meaning |
|---|---|---|
| `session_id` | text | Its number, for `terminateSession`. `0` for this program |
| `is_current` | true or false | It is this program |
| `is_official_app` | true or false | It is an app of Telegram |
| `is_unconfirmed` | true or false | It is new, and nobody has said yet that it is right |
| `device` | text | The device |
| `platform` | text | The system, such as `Android` |
| `system_version` | text | Its version |
| `app_name` | text | The program |
| `app_version` | text | Its version |
| `ip` | text | The address it was last used from |
| `country` | text | The country of this address |
| `date` | number | When it was logged in |
| `last_active_date` | number | When it was last used |
{: .fields }

**Answer of** [`getMySessions`](../user-methods.md#your-account) (a list)

```json
{
  "session_id": "8172635445362718293",
  "is_current": false,
  "is_official_app": true,
  "is_unconfirmed": false,
  "device": "Pixel 9",
  "platform": "Android",
  "system_version": "SDK 36",
  "app_name": "Telegram Android",
  "app_version": "12.2.0",
  "ip": "203.0.113.5",
  "country": "Germany",
  "date": 1798416000,
  "last_active_date": 1798419600
}
```

## Privacy

Who may see something or do something.

| Field | Type | Meaning |
|---|---|---|
| `setting` | text | Which [setting](../user-methods.md#your-account) it is |
| `privacy` | text | `everybody`, `contacts`, `close_friends` or `nobody` |
| `allowed_chats` | list of [Chat](chats.md#chat) | People and members of these groups may, whatever `privacy` says |
| `forbidden_chats` | list of [Chat](chats.md#chat) | People and members of these groups may not, whatever `privacy` says |
| `allow_premium_users` | true or false | Everybody with Telegram Premium may |
| `allow_bots` | true or false | Web apps and bots may |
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
| `amount` | number | Whole stars |
| `nanostar_amount`? | number | The rest, in billionths of a star |
{: .fields }

**Answer of** [`getMyStarBalance`](../user-methods.md#your-account)

```json
{
  "amount": 250
}
```

## MyName

The name of this account.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | First and last name |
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
| `description` | text | The bio |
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
| `short_description` | text | The bio |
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
| `limits` | object | The limits by name, in small letters as in [Settings](../settings.md), such as `requests_per_second`. 0: no limit |
| `used` | [LimitUse](#limituse) | What is used now |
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
| `updates` | number | Updates that wait to be fetched |
| `updates_bytes` | number | Their size |
| `requests_at_once` | number | Requests that are running |
| `known_people` | number | People whose [access hash](../access-hashes.md) is stored |
| `known_chats` | number | The same for groups and channels |
| `disk_bytes` | number | Size of the database |
{: .fields }

**Part of** [Limits](#limits)

