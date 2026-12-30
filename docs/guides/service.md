---
title: Keep it running
about: Start the program together with the computer, and again if it ever stops.
---

::: python
On a Linux server make your program a service in `/etc/systemd/system/mybot.service`. Start it once by hand before, to log in:

```ini
[Unit]
Description=My bot
Wants=network-online.target
After=network-online.target

[Service]
WorkingDirectory=/opt/mybot
ExecStart=/usr/bin/python3 bot.py
Restart=always

[Install]
WantedBy=multi-user.target
```
:::

::: javascript
On a Linux server make your program a service in `/etc/systemd/system/mybot.service`. Start it once by hand before, to log in:

```ini
[Unit]
Description=My bot
Wants=network-online.target
After=network-online.target

[Service]
WorkingDirectory=/opt/mybot
ExecStart=/usr/bin/node bot.mjs
Restart=always

[Install]
WantedBy=multi-user.target
```
:::

::: languages
On a Linux server make your program a service in `/etc/systemd/system/mybot.service`. Put the command that starts it behind `ExecStart`, and log in once by hand before:

```ini
[Unit]
Description=My bot
Wants=network-online.target
After=network-online.target

[Service]
WorkingDirectory=/opt/mybot
ExecStart=/opt/mybot/start
Restart=always

[Install]
WantedBy=multi-user.target
```

If your program ends or crashes, `userbot_api` ends too, and both start again. For the HTTP server there is a [service of its own](guide:server#keep-it-running).
:::

```bash
systemctl daemon-reload
systemctl enable --now mybot
```

What your program prints is then in `journalctl -u mybot`.

## What it takes care of itself

Lost connections, outages and changed servers need nothing from you. The program connects again by itself and fetches what was missed. [What else it takes care of](guide:behaviour)

## A new version

::: python
Stop the program and run the command from [Quick start](guide:home) again. Logins and waiting updates stay.
:::

::: javascript
Stop the program and run the command from [Quick start](guide:home) again. Logins and waiting updates stay.
:::

::: languages
Stop the program and unpack the new file over the old one. Logins and waiting updates stay.
:::
