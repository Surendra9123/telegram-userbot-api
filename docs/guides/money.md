---
title: Stars, gifts and wallet
about: Telegram Stars, invoices, gifts, auctions, and what the TON wallet can and cannot do here.
---

::: warning
Many of these methods spend Telegram Stars or TON at once, without asking again.
:::

A price is an object: `{"currency": "XTR", "amount": 500}` for Telegram Stars, or `{"currency": "TON", "amount": 1500000000}` in billionths of a TON. Paying methods answer {true}. With `return_message` they answer with the message about it, if there is one.

## Pay an invoice

{getPaymentForm} says what it costs and what has to be known. {payInvoice} pays. With `star_count` it pays only if it costs exactly this:

```call
payInvoice {"chat_id": "@coffee_bot", "message_id": 42, "star_count": 50}
```

{getMyStarBalance} says how many Stars you have, {getStarTransactions} what came in and went out. All methods are under [Payments and Telegram Stars](page:methods#pay).

## Gifts

{getAvailableGifts} lists what can be bought, {sendGift} sends one, and {getMyGifts} shows your own.

* An `owned_gift_id` comes from the gifts of an account, or from the message about a gift.
* A `gift_name` is what stands in `t.me/nft/<name>`. Only unique gifts have one.
* {upgradeGift} makes a unique gift out of a normal one. {getGiftUpgradePreview} shows before what can come out.
* {searchResaleGifts} and {buyResaleGift} are for gifts of others, {setGiftResalePrice} is for your own.

All methods are under [Gifts](page:methods#gifts).

## Auctions

{getActiveGiftAuctions} shows those you take part in, {placeGiftAuctionBid} makes an offer. What happens in them comes as {on gift_auction}.

## The TON wallet

This is the wallet inside Telegram. Its key stays on the device that has made it, neither Telegram nor this program has it. Therefore nothing here can move TON by itself: {sendWalletTransfer} only passes on a transfer that was already signed with the key, for example with a TON library.

* {getWallet} shows it, {getWalletTransactions} what came in and went out.
* {createWallet} opens one for somebody who has none, so that TON can be sent to them.
* {replaceWallet} gives the account a new wallet. The account loses its current one.
* The secret words are only reachable with the [raw method](raw:) {raw wallet.exportSecretPhrase}, and never in a log.
* What happens in the wallet comes as {on wallet}.

All methods are under [TON wallet](page:methods#wallet).

## Programs that use the wallet

With TON Connect a website or program asks, and the wallet answers. {createTonConnectSession} and the others pass everything on as Telegram gives it. What is inside is encrypted for the wallet and explained in the [documentation of TON Connect](https://docs.ton.org/ecosystem/ton-connect/overview).

## Buy crypto

{getCryptoProviders} lists companies that sell it inside Telegram. {createCryptoPurchase} gives the address of a page where it is paid. Nothing is bought before that.

::: note
Telegram has not documented the methods of its wallet. They were built from the schema and tested against a server of our own, not with real money.
:::
