---
title: Proxies
description: SOCKS, HTTP, MTProto and web proxies, several at once, and how the packets are packed
nav_order: 9.5
---

# Proxies

For all accounts, in the [settings](settings.md):

```
PROXY=socks5://user:password@10.0.0.1:1080 https://proxy.example.com mtproxy://secret@10.0.0.2:443
```

For one account, with the first login or at any time:

```bash
curl -s localhost:8090/login -d phone_number=+15551234567 -d proxy=socks5://10.0.0.1:1080
curl -s localhost:8090/user<token>/setProxy -d proxy=socks5://10.0.0.1:1080
```

```python
app = Client("my_account", proxy="socks5://user:password@10.0.0.1:1080")
```

```js
const app = new Client("my_account", { proxy: ["mtproxy://secret@10.0.0.2:443", "direct"] });
```

## Kinds

| Kind | Written as |
|---|---|
| SOCKS 4 and 5 | `socks4://name@host:port`, `socks5://user:password@host:port` |
| HTTP | `http://user:password@host:port` |
| HTTP over TLS | `https://user:password@host:port` |
| MTProto | `mtproxy://secret@host:port`. All secrets work: the plain one, `dd…` with random lengths, and `ee…` that looks like a visit to a website |
| Web | `web://secret@host/path`: the MTProto proxy behind a normal website |
| none | `direct` |

Links work too: `tg://proxy?…`, `tg://socks?…`, `https://t.me/proxy?…`, `https://t.me/socks?…`. So does an object as Pyrogram has it: `{"scheme":"socks5","hostname":"10.0.0.1","port":1080,"username":"…","password":"…"}`.

## Several proxies

Give up to 20, separated by spaces or as a list. The quickest that works is used. If it fails, all others are tried at the same time and the quickest takes over, without a restart and without losing an update. With `direct` in the list, the connection without a proxy is one of them.

One account never uses two of them at the same time, because Telegram can end a login that comes from two addresses at once.

## Transports

How the packets are packed on the way to Telegram, as `TRANSPORT` in the settings or `transport` beside `proxy`:

| Name | |
|---|---|
| `abridged` | the usual one, the smallest |
| `intermediate` | four bytes of length in front of every packet |
| `padded` | the same with a random number of bytes behind it |
| `full` | with a number and a checksum |
| `obfuscated_abridged`, `obfuscated_intermediate`, `obfuscated_padded` | the first three, encrypted once more, so nobody on the way sees that it is Telegram |

For an MTProto or a web proxy the program takes care of this itself.

## Methods

| Method | Parameters | Answer |
|---|---|---|
| `setProxy` | `proxy`, `transport`. `default` goes back to the settings of the program | `true` |
| `deleteProxy` | back to the settings of the program | `true` |
| `getProxy` | | [ProxyState](types/account.md#proxystate) |
| `checkProxy` | `proxy`; without it those in use | list of [ProxyCheck](types/account.md#proxycheck): which ones work, and how long it takes |
| `reconnect` | ends all connections of the account and opens new ones. Nothing is lost. It is never needed, lost connections are noticed and opened again by themselves | `true` |

Passwords and secrets are never in an answer or in the log. They are stored in the encrypted database of the account.
