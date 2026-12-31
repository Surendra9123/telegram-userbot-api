---
title: Proxies
about: SOCKS, HTTP, MTProto and web proxies, several at once, and how packets are packed.
---

For one account:

```python
app = Client("my_account", proxy="socks5://user:password@10.0.0.1:1080")
```

```js
const app = new Client("my_account", {
  proxy: ["mtproxy://secret@10.0.0.2:443", "direct"],
});
```

::: languages
```call
setProxy {"proxy": "socks5://user:password@10.0.0.1:1080"}
```

`login` takes `proxy` too, so the first connection already goes through it.
:::

The account keeps its proxy for later starts. {setProxy} saves another one, and {deleteProxy} goes back to the settings. Both also work when the saved proxy refuses the connection.

For all accounts of a program, in the [settings](guide:settings):

```ini
PROXY=socks5://user:password@10.0.0.1:1080 https://proxy.example.com mtproxy://secret@10.0.0.2:443
```

## Kinds

| Kind | Written as |
|---|---|
| SOCKS 4 and 5 | `socks4://name@host:port`, `socks5://user:password@host:port` |
| HTTP | `http://user:password@host:port` |
| HTTP over TLS | `https://user:password@host:port` |
| MTProto | `mtproxy://secret@host:port`. All secrets work: the plain one, `dd…` with random lengths, and `ee…` that looks like a visit to a website. |
| Web | `web://secret@host/path`, the MTProto proxy behind a normal website. |
| None | `direct` |

Links work too: `tg://proxy?…`, `tg://socks?…`, `https://t.me/proxy?…` and `https://t.me/socks?…`. So does an object as Pyrogram has it:

```json
{
  "scheme": "socks5",
  "hostname": "10.0.0.1",
  "port": 1080,
  "username": "user",
  "password": "password"
}
```

## Several proxies

Give up to 20, separated by spaces or as a list. The quickest that works is used. If it fails, all others are tried at the same time and the quickest takes over, without a restart and without losing an update. With `direct` in the list, the connection without a proxy is one of them.

One account never uses two of them at the same time, because Telegram can end a login that comes from two addresses at once.

## Transports

How the packets are packed on the way to Telegram, as `TRANSPORT` in the settings or `transport` beside `proxy`:

| Name | How it looks |
|---|---|
| `abridged` | The usual one, the smallest. |
| `intermediate` | Four bytes of length in front of every packet. |
| `padded` | The same with a random number of bytes behind it. |
| `full` | With a number and a checksum. |
| `obfuscated_abridged`, `obfuscated_intermediate`, `obfuscated_padded` | The first three, encrypted once more, so nobody on the way sees that it is Telegram. |

For an MTProto or a web proxy the program takes care of this itself.

## When a proxy does not work

Requests wait up to 30 seconds for the connection. The error then names the proxy and the reason, for example `no connection to Telegram over socks5://10.0.0.1:1080: Telegram refused the connection with code -429 because too many come from this address.` It comes sooner if waiting makes no sense:

| What is wrong | The error comes after |
|---|---|
| The proxy refuses the username, the password or the secret. | 1 to 2 seconds |
| An MTProto proxy does not answer at all. Its secret may be wrong. | 10 to 15 seconds |
| Telegram refuses the proxy from the start. | 10 to 15 seconds |

The program goes on trying in all cases, so requests work again as soon as the proxy does.

{{In the first two cases `start()` raises the error, and its `proxy_refused` is `True`. If there is just no connection at the moment and the account is already logged in, `start()` prints a warning and returns, so a program may start before the network does.||In the first two cases `start()` throws the error, and its `proxyRefused` is `true`. If there is just no connection at the moment and the account is already logged in, `start()` prints a warning and returns, so a program may start before the network does.||In the first two cases the answer has `"parameters": {"proxy_refused": true}`.}}

## Change and check

* {setProxy} changes the proxy of an account while it runs. `default` goes back to the settings of the program.
* {deleteProxy} does the same as `default`.
* {getProxy} says which one is used, {checkProxy} which ones work and how long it takes.

Passwords and secrets are never in an answer or in the log. They are stored in the encrypted database of the account.
