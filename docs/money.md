---
title: Stars, gifts and wallet
description: Telegram Stars, invoices, gifts, unique gifts, auctions, and the TON wallet inside Telegram
parent: Methods
nav_order: 2.2
---

# Stars, gifts and wallet

{: .warning }
Many of these methods spend Telegram Stars or TON at once, without asking again.

A price is an object: `{"currency":"XTR","amount":500}` for Telegram Stars, or `{"currency":"TON","amount":1500000000}` in billionths of a TON. Paying methods answer `true`. With `return_message=true` they answer with the message about it, if there is one.

## Stars and invoices

| Method | Parameters | Answer |
|---|---|---|
| `getStarTransactions`, `getTonTransactions` | `chat_id` of an own channel or bot, `direction`: `in` or `out`; `offset`, `limit` | [StarTransactions](types/money.md#startransactions) |
| `getMyTonBalance` | `chat_id` of an own channel or bot | [TonAmount](types/wallet.md#tonamount) |
| `getPaymentForm` | `invoice_link`, or `chat_id` and `message_id` | [PaymentForm](types/money.md#paymentform): what it costs and what has to be known |
| `payInvoice` | the same; `star_count`: pay only if it costs exactly this; `payment_form_id`, `credentials`, `tip_amount` for real money | [PaidInvoice](types/money.md#paidinvoice) |
| `getStarSubscriptions` | `offset`, `missing_balance` | [StarSubscriptions](types/money.md#starsubscriptions) |
| `editStarSubscription` | `subscription_id`, `is_canceled` | `true` |
| `reuseStarSubscription` | `subscription_id` | `true` |
| `sendPaidReaction` | `chat_id`, `message_id`, `star_count`, `privacy` | `true` |
| `getGiftCodeInfo` | `code` or link | [GiftCode](types/money.md#giftcode) |
| `applyGiftCode` | `code` or link: takes the Telegram Premium | `true` |

## Gifts

An `owned_gift_id` comes from the gifts of an account, or from the message about a gift.

| Method | Parameters | Answer |
|---|---|---|
| `getAvailableGifts` | | [AvailableGifts](types/money.md#availablegifts) |
| `canSendGift` | `gift_id` | [CanSendGift](types/money.md#cansendgift) |
| `sendGift` | `user_id` or `chat_id`, `gift_id`, `text`, `text_parse_mode`, `text_entities`, `is_private`, `pay_for_upgrade`, `star_count`: pay only if it costs exactly this | `true` |
| `giftPremiumSubscription` | `user_id`, `month_count` (3, 6 or 12), `star_count`, `text` | `true` |
| `getMyGifts`, `getUserGifts`, `getChatGifts` | `user_id` or `chat_id`; `limit`, `offset`, `collection_id`, `sort_by_price`, `exclude_unsaved`, `exclude_saved`, `exclude_unlimited`, `exclude_limited_upgradable`, `exclude_limited_non_upgradable`, `exclude_unique`, `exclude_from_blockchain`, `exclude_without_colors` | [OwnedGifts](types/money.md#ownedgifts) |
| `showGift`, `hideGift`, `convertGiftToStars`, `deleteGift` | `owned_gift_id` | `true` |
| `setPinnedGifts` | `owned_gift_ids`, `chat_id` | `true` |
| `setChatGiftNotifications` | `chat_id` of an own channel, `is_enabled` | `true` |
| `getGiftCollections` | `chat_id` | list of [GiftCollection](types/money.md#giftcollection) |
| `createGiftCollection` | `name`, `owned_gift_ids`, `chat_id` | [GiftCollection](types/money.md#giftcollection) |
| `editGiftCollection` | `collection_id`, `name`, `added_gift_ids`, `removed_gift_ids`, `owned_gift_ids` in their new order, `chat_id` | [GiftCollection](types/money.md#giftcollection) |
| `deleteGiftCollection` | `collection_id`, `chat_id` | `true` |
| `setGiftCollectionOrder` | `collection_ids`, `chat_id` | `true` |

## Unique gifts

A `gift_name` is what stands in `t.me/nft/<name>`.

| Method | Parameters | Answer |
|---|---|---|
| `getGiftUpgradePreview` | `gift_id` | [GiftUpgradePreview](types/money.md#giftupgradepreview): what can come out and what it costs |
| `getGiftUpgradeVariants` | `gift_id` | [GiftVariants](types/money.md#giftvariants): everything that can come out |
| `upgradeGift` | `owned_gift_id`, `keep_original_details`, `star_count` (0 if it is paid already) | `true` |
| `buyGiftUpgrade` | `user_id` or `chat_id`, `prepaid_upgrade_hash`, `star_count`: pays the upgrade for somebody else | `true` |
| `transferGift` | `owned_gift_id`, `new_owner_chat_id`, `star_count` | `true` |
| `dropGiftOriginalDetails` | `owned_gift_id`, `star_count`: forgets who has given it | `true` |
| `getUniqueGift` | `gift_name` | [UniqueGift](types/money.md#uniquegift) |
| `getUniqueGiftValue` | `gift_name` | [GiftValue](types/money.md#giftvalue) |
| `searchResaleGifts` | `gift_id`, `order`: `price`, `number` or `date`; `attributes`, `for_stars`, `for_toncoins`, `for_crafting`, `limit`, `offset` | [GiftsOnSale](types/money.md#giftsonsale) |
| `setGiftResalePrice` | `owned_gift_id`, `price`; without it the gift is no longer for sale | `true` |
| `buyResaleGift` | `gift_name`, `price`, `user_id` or `chat_id` of who gets it, `text`, `show_name` | `true` |
| `sendGiftPurchaseOffer` | `chat_id` of the owner, `gift_name`, `price`, `duration` in seconds, `paid_message_star_count` | `true` |
| `answerGiftPurchaseOffer` | `message_id` of the offer, `accept` | `true` |
| `getGiftsForCrafting` | `gift_id`, `limit`, `offset` | [OwnedGifts](types/money.md#ownedgifts) |
| `craftGift` | `owned_gift_ids`: makes one out of them. If it does not work, they are gone | `true` |

## Auctions

| Method | Parameters | Answer |
|---|---|---|
| `getActiveGiftAuctions` | those this account takes part in | list of [GiftAuction](types/money.md#giftauction) |
| `getGiftAuction` | `gift_id` or `auction_name` | [GiftAuction](types/money.md#giftauction) |
| `placeGiftAuctionBid` | `gift_id`, `star_count`, `user_id` or `chat_id` of who gets it, `text`, `is_private`; `is_increase=true` raises the own offer | `true` |
| `getGiftAuctionAcquiredGifts` | `gift_id` | list of [AcquiredGift](types/money.md#acquiredgift) |

The update `gift_auction` tells what happens in an auction.

## The TON wallet

This is the wallet inside Telegram. Its key stays on the device that has made it, neither Telegram nor this program has it. Therefore nothing here can move TON by itself: `sendWalletTransfer` only passes on a transfer that was already signed with the key, for example with a TON library.

| Method | Parameters | Answer |
|---|---|---|
| `getWallet` | | [Wallet](types/wallet.md#wallet) |
| `createWallet` | `user_id`: opens one for somebody who has none, so that TON can be sent to them | [WalletAddress](types/wallet.md#walletaddress) |
| `getWalletAddresses` | `user_ids` or `addresses` | list of [WalletAddress](types/wallet.md#walletaddress) |
| `getWalletTransactions` | `limit`, `offset`, `direction`: `in` or `out`; `transaction_ids`, `message_hashes` | [WalletTransactions](types/wallet.md#wallettransactions) |
| `getWalletNfts` | `limit`, `offset` | [Nfts](types/wallet.md#nfts) |
| `setWalletCard` | `stickers`: a list of `nft_address` and `position`; `background_nft_address` | [WalletCard](types/wallet.md#walletcard) |
| `getWalletGaslessInfo` | | [GaslessInfo](types/wallet.md#gaslessinfo) |
| `sendWalletTransfer` | `user_id`, `data`: the signed transfer as base64; `data_gasless` for the one without a fee | [SentWalletTransfer](types/wallet.md#sentwallettransfer) |
| `getWalletProofChallenge` | | [ProofChallenge](types/wallet.md#proofchallenge): what has to be signed for the next three |
| `replaceWallet` | `confirm=true`, `password`; for a wallet you have already `public_key`, `proof`, `anchor_public_key`. The account loses its current wallet | [Wallet](types/wallet.md#wallet) |
| `enableWalletBackup`, `disableWalletBackup` | `parts`, `new_public_key`, `proof`, `password` | [Wallet](types/wallet.md#wallet) |
| `getWalletStakingInfo` | | [StakingInfo](types/wallet.md#stakinginfo) |
| `stakeWallet`, `unstakeWallet` | `amount` in billionths, or `all=true` | [StakeMessage](types/wallet.md#stakemessage): what has to be signed and sent |
| `getWalletBackupDcs` | | list of objects |

The secret words are only reachable with the [raw method](raw.md) `wallet.exportSecretPhrase`, and never in a log. The update `wallet` tells what happens in the wallet.

## Programs that use the wallet

TON Connect: a website or program asks, the wallet answers. These methods pass everything on as Telegram gives it. What is inside is encrypted for the wallet and explained in the [documentation of TON Connect](https://docs.ton.org/ecosystem/ton-connect/overview).

| Method | Parameters | Answer |
|---|---|---|
| `getTonConnectSessions` | | list of objects |
| `createTonConnectSession` | `app_client_id`, `manifest_url` | object |
| `registerTonConnectKey` | `session_id`, `client_id` | object |
| `submitTonConnectResult` | `session_id`, `challenge_answer`, `body`, `is_error`, `trace_id` | `true` |
| `getTonConnectRequests` | `session_id`, `app_client_id` | object |
| `getTonConnectNextEventId` | `session_id` | object |
| `claimTonConnectRequest` | `session_id`, `message_id`, `request_id`, `challenge_answer`, `is_declined` | `true` |
| `submitTonConnectResponse` | `session_id`, `message_id`, `body`, `trace_id` | `true` |
| `closeTonConnectSession` | `session_id`, `body` | `true` |

## Buy crypto

Companies that sell it inside Telegram. `createCryptoPurchase` gives the address of a page where it is paid, nothing is bought before that.

| Method | Parameters | Answer |
|---|---|---|
| `getCurrencyRates` | | list of objects |
| `getCryptoProviders` | `crypto_currency` | list of objects |
| `getCryptoBaseCurrencies` | `provider`, `crypto_currency` | list of texts |
| `getCryptoAvailability` | `provider`, `crypto_currency`, `base_currency` | object |
| `getCryptoLimits` | `provider`, `crypto_currency`, `base_currency`, `payment_method` | object |
| `getCryptoQuote` | the same, and `base_amount` or `crypto_amount` | object |
| `createCryptoPurchase` | `provider`, `crypto_currency`, `address`, `base_currency`, `base_amount` or `crypto_amount`, `payment_method`, `memo`, `theme`, `success_url`, `fail_url` | object |

{: .note }
Telegram has not documented the methods of its wallet. They were built from the schema and tested against a server of our own, not with real money.
