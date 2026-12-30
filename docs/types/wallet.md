---
title: The TON wallet
description: "The wallet inside Telegram. What works and what does not: [Stars, gifts and wallet](../money.md#the-ton-wallet). Amounts of TON are texts with billionths, because many languages cannot hold such large numbers: Wallet, WalletAddress, TonAmount, WalletTransactions, WalletTransaction, WalletPartner, …"
parent: Types
nav_order: 12
generated: true
---

# The TON wallet

The wallet inside Telegram. What works and what does not: [Stars, gifts and wallet](../money.md#the-ton-wallet). Amounts of TON are texts with billionths, because many languages cannot hold such large numbers. A `?` means: the field is only there if there is something to say.

* [Wallet](#wallet)
* [WalletAddress](#walletaddress)
* [TonAmount](#tonamount)
* [WalletTransactions](#wallettransactions)
* [WalletTransaction](#wallettransaction)
* [WalletPartner](#walletpartner)
* [Nft](#nft)
* [NftAttribute](#nftattribute)
* [NftGift](#nftgift)
* [Nfts](#nfts)
* [WalletCard](#walletcard)
* [WalletSticker](#walletsticker)
* [StickerPosition](#stickerposition)
* [GaslessInfo](#gaslessinfo)
* [SentWalletTransfer](#sentwallettransfer)
* [ProofChallenge](#proofchallenge)
* [StakingInfo](#stakinginfo)
* [StakeMessage](#stakemessage)
* [WalletUpdate](#walletupdate)
* [WalletTransfer](#wallettransfer)
* [TonConnectRequest](#tonconnectrequest)
{: .names }

## Wallet

The wallet of this account.

| Field | Type | Meaning |
|---|---|---|
| `exists` | true or false | There is one. |
| `is_creating`? | true or false | It is being made. |
| `address`? | text | Its address. |
| `public_key`? | text | Its public key, in hexadecimal digits. |
| `amount`? | text | How much is in it, in billionths of a TON. |
| `has_backup`? | true or false | Telegram keeps the parts of its key. |
| `can_enable_backup`? | true or false | That can be switched on. |
| `can_export_phrase`? | true or false | The secret words can be shown. |
{: .fields }

**Answer of** [`getWallet`](../money.md#the-ton-wallet), [`replaceWallet`](../money.md#the-ton-wallet), [`enableWalletBackup`](../money.md#the-ton-wallet), [`disableWalletBackup`](../money.md#the-ton-wallet)

**Part of** [WalletUpdate](#walletupdate)

```json
{
  "exists": true,
  "address": "UQDx…7Kf",
  "amount": "1500000000"
}
```

## WalletAddress

The wallet of somebody.

| Field | Type | Meaning |
|---|---|---|
| `address` | text | The address. |
| `public_key` | text | The public key, in hexadecimal digits. |
| `user`? | [User](chats.md#user) | Whose it is. |
{: .fields }

**Answer of** [`createWallet`](../money.md#the-ton-wallet), [`getWalletAddresses`](../money.md#the-ton-wallet) (a list)

```json
{
  "address": "UQDx…7Kf",
  "public_key": "a1b2c3…"
}
```

## TonAmount

An amount of TON.

| Field | Type | Meaning |
|---|---|---|
| `currency` | text | Always `TON`. |
| `amount` | text | How much, in billionths. |
{: .fields }

**Answer of** [`getMyTonBalance`](../money.md#stars-and-invoices)

```json
{
  "currency": "TON",
  "amount": "1500000000"
}
```

## WalletTransactions

What has come in and gone out.

| Field | Type | Meaning |
|---|---|---|
| `amount` | text | How much is in the wallet now. |
| `transactions` | list of [WalletTransaction](#wallettransaction) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getWalletTransactions`](../money.md#the-ton-wallet)

```json
{
  "amount": "1500000000",
  "transactions": [
    {"id": "57823910000001:1", "date": 1798416000, "amount": "250000000", "fee": "2100000", "is_incoming": true, "partner": {"type": "user", "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}}
  ]
}
```

## WalletTransaction

Something that has come in or gone out.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number. |
| `date` | number | When. |
| `amount` | text | How much. |
| `fee` | text | What the transfer has cost. |
| `is_incoming` | true or false | It has come in. |
| `partner` | [WalletPartner](#walletpartner) | The other side. |
| `comment`? | text | What was written with it. |
| `hash`? | text | Its number on the blockchain. |
| `nft`? | [Nft](#nft) | What was sent, if it was not money. |
| `is_comment_encrypted`? | true or false | The text can only be read with the key of the wallet. |
| `is_gasless`? | true or false | Telegram has paid the fee. |
| `is_failed`? | true or false | It has not worked. |
| `is_key_change`? | true or false | It has changed the key of the wallet. |
| `is_suspected_spam`? | true or false | It looks like spam. |
{: .fields }

**Part of** [WalletTransactions](#wallettransactions), [SentWalletTransfer](#sentwallettransfer), [WalletUpdate](#walletupdate)

## WalletPartner

The other side of a transaction.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `user`, `channel`, `address`, `purchase` (bought with money), `gift`, `gift_trade`, `staking` or `other`. |
| `user`? | [User](chats.md#user) | Who, for `user`. |
| `chat`? | [Chat](chats.md#chat) | Who, for `channel`. |
| `address`? | text | The address. |
| `domain`? | text | Its name on the blockchain. |
| `provider_name`? | text | The company, for `purchase`. |
| `action`? | object | What was done, for `gift_trade` and `staking`. Its `type` is the name. |
{: .fields }

**Part of** [WalletTransaction](#wallettransaction)

## Nft

Something that exists only once on the blockchain.

| Field | Type | Meaning |
|---|---|---|
| `address` | text | Its address. |
| `owner_address` | text | The address of the owner. |
| `collection_address`? | text | The address of the collection it belongs to. |
| `index` | any value | Its number there. |
| `name` | text | Its name. |
| `description` | text | The text about it. |
| `image_url`? | text | The picture. |
| `small_image_url`? | text | The picture in small. |
| `content_url`? | text | The thing itself, such as a video. |
| `animation_url`? | text | A drawing that moves. |
| `attributes`? | list of [NftAttribute](#nftattribute) | What makes it special. |
| `gift`? | [NftGift](#nftgift) | The gift it was. |
{: .fields }

**Part of** [WalletTransaction](#wallettransaction), [Nfts](#nfts), [WalletSticker](#walletsticker)

## NftAttribute

Something that makes it special.

| Field | Type | Meaning |
|---|---|---|
| `trait_type` | text | What. |
| `value` | text | Which. |
{: .fields }

**Part of** [Nft](#nft)

## NftGift

The gift it was.

| Field | Type | Meaning |
|---|---|---|
| `base_name` | text | The name it shares with others. |
| `name`? | text | Its own name, as in `t.me/nft/name`. |
| `number`? | number | The number behind the name. |
{: .fields }

**Part of** [Nft](#nft)

## Nfts

What the wallet has beside money.

| Field | Type | Meaning |
|---|---|---|
| `nfts` | list of [Nft](#nft) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getWalletNfts`](../money.md#the-ton-wallet)

```json
{
  "nfts": [
    {"address": "UQDx…7Kf", "owner_address": "UQDx…7Kf", "index": "1023", "name": "Plush Pepe #1024", "description": "A unique gift from Telegram"}
  ]
}
```

## WalletCard

The wallet as it is shown in the profile.

| Field | Type | Meaning |
|---|---|---|
| `address` | text | The address. |
| `amount` | text | How much is in it. |
| `background_nft_address`? | text | What the background is made of. |
| `stickers` | list of [WalletSticker](#walletsticker) | What is stuck on it. |
{: .fields }

**Answer of** [`setWalletCard`](../money.md#the-ton-wallet)

**Part of** [Chat](chats.md#chat)

```json
{
  "address": "UQDx…7Kf",
  "amount": "1500000000",
  "stickers": [
    {"position": {"x_percentage": 30.0, "y_percentage": 55.0, "width_percentage": 20.0, "height_percentage": 20.0, "rotation_angle": 0.0, "corner_radius_percentage": 12.0}, "nft": {"address": "UQDx…7Kf", "owner_address": "UQDx…7Kf", "index": "1023", "name": "Plush Pepe #1024", "description": "A unique gift from Telegram"}}
  ]
}
```

## WalletSticker

Something that is stuck on the card.

| Field | Type | Meaning |
|---|---|---|
| `position` | [StickerPosition](#stickerposition) | Where. |
| `nft` | [Nft](#nft) | What. |
{: .fields }

**Part of** [WalletCard](#walletcard)

## StickerPosition

Where something stands on a card. All in percent of its size.

| Field | Type | Meaning |
|---|---|---|
| `x_percentage` | decimal number | From the left to its middle. |
| `y_percentage` | decimal number | From the top to its middle. |
| `width_percentage` | decimal number | Its width. |
| `height_percentage` | decimal number | Its height. |
| `rotation_angle` | decimal number | How much it is turned, from 0 to 360. |
| `corner_radius_percentage` | decimal number | How round the corners are. |
{: .fields }

**Part of** [WalletSticker](#walletsticker)

## GaslessInfo

Transfers for which Telegram pays the fee.

| Field | Type | Meaning |
|---|---|---|
| `is_available` | true or false | It is possible. |
| `left_count`? | number | How many are left. |
| `reset_date`? | number | When there will be more. |
| `min_amount`? | text | The smallest amount for it. |
| `relayer_address`? | text | The address that pays. |
{: .fields }

**Answer of** [`getWalletGaslessInfo`](../money.md#the-ton-wallet)

**Part of** [WalletUpdate](#walletupdate)

```json
{
  "is_available": true
}
```

## SentWalletTransfer

A transfer that was sent.

| Field | Type | Meaning |
|---|---|---|
| `message_hash`? | text | Its hash, for `getWalletTransactions`. |
| `is_gasless`? | true or false | Telegram has paid the fee. |
| `transaction`? | [WalletTransaction](#wallettransaction) | The transaction, if it is through already. |
| `message`? | [Message](messages.md#message) | The message about it. |
{: .fields }

**Answer of** [`sendWalletTransfer`](../money.md#the-ton-wallet)

```json
{

}
```

## ProofChallenge

What has to be signed to show that a wallet is yours.

| Field | Type | Meaning |
|---|---|---|
| `payload` | text | The text. |
| `domain` | text | The domain. |
| `expiration_date` | number | How long it counts. |
{: .fields }

**Answer of** [`getWalletProofChallenge`](../money.md#the-ton-wallet)

```json
{
  "payload": "8f3a…",
  "domain": "telegram.org",
  "expiration_date": 1801008000
}
```

## StakingInfo

TON that are lent for interest.

| Field | Type | Meaning |
|---|---|---|
| `annual_rate` | any value | The interest for a year. |
| `staked_amount` | text | How much is lent. |
| `available_amount` | text | How much could be lent. |
| `pending_amount` | text | How much is on its way. |
| `next_payout_date`? | number | When the next interest comes. |
| `is_halted` | true or false | It stands still. |
| `are_deposits_closed` | true or false | Nothing more can be lent now. |
{: .fields }

**Answer of** [`getWalletStakingInfo`](../money.md#the-ton-wallet)

```json
{
  "annual_rate": 3.4,
  "staked_amount": "5000000000",
  "available_amount": "1200000000",
  "pending_amount": "0",
  "is_halted": false,
  "are_deposits_closed": false
}
```

## StakeMessage

What has to be signed and sent to lend TON or to get them back.

| Field | Type | Meaning |
|---|---|---|
| `address` | text | To which address. |
| `amount` | text | How much, in billionths. |
| `body` | text | What goes with it, as base64. |
{: .fields }

**Answer of** [`stakeWallet`](../money.md#the-ton-wallet), [`unstakeWallet`](../money.md#the-ton-wallet)

```json
{
  "address": "UQDx…7Kf",
  "amount": "1000000000",
  "body": "te6cckEBAQEA…"
}
```

## WalletUpdate

Something has happened in the wallet.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `state`, `transaction`, `gasless_info`, `ton_connect_session` or `ton_connect_closed`. |
| `state`? | [Wallet](#wallet) | How it is now. |
| `message_hash`? | text | The hash of the transfer, for `transaction`. |
| `transaction`? | [WalletTransaction](#wallettransaction) | The transaction. |
| `is_gasless`? | true or false | Telegram has paid the fee. |
| `gasless_info`? | [GaslessInfo](#gaslessinfo) | What is left of it. |
| `session`? | object | The program that wants to use the wallet. |
| `session_ids`? | list of texts | Programs that no longer use it. |
{: .fields }

**Update** `wallet`

```json
{
  "type": "gasless_info",
  "gasless_info": {"is_available": true}
}
```

## WalletTransfer

TON were sent, as the message says it.

| Field | Type | Meaning |
|---|---|---|
| `transaction_id` | text | Its number. |
| `peer_address` | text | The address of the other side. |
| `amount` | text | How much, in billionths. |
| `comment`? | text | What was written with it. |
| `is_comment_encrypted`? | true or false | The text can only be read with the key of the wallet. |
| `provider_name`? | text | The company, if they were bought. |
{: .fields }

**Part of** [Message](messages.md#message)

## TonConnectRequest

A program asks the wallet for something.

| Field | Type | Meaning |
|---|---|---|
| `session_id` | text | Which program. |
| `state` | text | `pending`, `accepted` or `declined`. |
| `expiration_date` | number | How long it counts. |
| `topic`? | text | What it wants. |
| `trace_id`? | text | Its own number for it. |
| `app_name`? | text | Its name. |
{: .fields }

**Part of** [Message](messages.md#message)

