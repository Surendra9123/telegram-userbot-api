---
title: Stars and gifts
description: "Telegram Stars, gifts, auctions and payments. How to use them: [Stars, gifts and wallet](../money.md): Price, UserRating, PaymentForm, PricePart, SavedCard, PaymentMethod, …"
parent: Types
nav_order: 11
generated: true
---

# Stars and gifts

Telegram Stars, gifts, auctions and payments. How to use them: [Stars, gifts and wallet](../money.md). A `?` means: the field is only there if there is something to say.

* [Price](#price)
* [UserRating](#userrating)
* [PaymentForm](#paymentform)
* [PricePart](#pricepart)
* [SavedCard](#savedcard)
* [PaymentMethod](#paymentmethod)
* [PaidInvoice](#paidinvoice)
* [StarSubscriptions](#starsubscriptions)
* [StarSubscription](#starsubscription)
* [StarTransactions](#startransactions)
* [StarTransaction](#startransaction)
* [TransactionPartner](#transactionpartner)
* [GiftCode](#giftcode)
* [Gift](#gift)
* [GiftBackground](#giftbackground)
* [AvailableGifts](#availablegifts)
* [CanSendGift](#cansendgift)
* [UniqueGift](#uniquegift)
* [GiftAttribute](#giftattribute)
* [GiftColors](#giftcolors)
* [UniqueGiftColors](#uniquegiftcolors)
* [GiftDetails](#giftdetails)
* [ReceivedGift](#receivedgift)
* [ReceivedUniqueGift](#receiveduniquegift)
* [GiftPurchaseOffer](#giftpurchaseoffer)
* [OwnedGifts](#ownedgifts)
* [OwnedGift](#ownedgift)
* [GiftCollection](#giftcollection)
* [GiftVariants](#giftvariants)
* [GiftUpgradePreview](#giftupgradepreview)
* [GiftUpgradePrice](#giftupgradeprice)
* [GiftValue](#giftvalue)
* [GiftsOnSale](#giftsonsale)
* [GiftAuction](#giftauction)
* [GiftAuctionState](#giftauctionstate)
* [GiftAuctionRound](#giftauctionround)
* [GiftAuctionLevel](#giftauctionlevel)
* [GiftAuctionBid](#giftauctionbid)
* [AcquiredGift](#acquiredgift)
* [GiftAuctionUpdate](#giftauctionupdate)
* [GiftCraftFailed](#giftcraftfailed)
{: .names }

## Price

What something costs.

| Field | Type | Meaning |
|---|---|---|
| `currency` | text | `XTR` for Telegram Stars or `TON`. |
| `amount` | number | How much. For `TON` in billionths. |
{: .fields }

**Part of** [SuggestedPostInfo](service.md#suggestedpostinfo), [SuggestedPostChange](service.md#suggestedpostchange), [UniqueGift](#uniquegift), [GiftPurchaseOffer](#giftpurchaseoffer)

## UserRating

The rating of somebody, from Telegram Stars that were spent.

| Field | Type | Meaning |
|---|---|---|
| `level` | number | The level. |
| `rating` | number | How many points. |
| `current_level_rating` | number | How many points this level needs. |
| `next_level_rating`? | number | How many points the next level needs. |
{: .fields }

**Part of** [Chat](chats.md#chat)

## PaymentForm

What has to be known to pay a bill.

| Field | Type | Meaning |
|---|---|---|
| `payment_form_id` | text | Give this to `payInvoice`. |
| `type` | text | `stars`, `star_subscription` or `regular` (with real money) |
| `title` | text | What it is for. |
| `description` | text | The text below it. |
| `photo_url`? | text | A picture of it. |
| `currency` | text | The currency. |
| `total_amount` | number | The price, in the smallest unit of the currency. |
| `prices` | list of [PricePart](#pricepart) | What the price is made of. |
| `seller_bot`? | [User](chats.md#user) | The bot that sells it. |
| `is_test`? | true or false | No real money is paid. |
| `is_recurring`? | true or false | It will be paid again and again. |
| `subscription_period`? | number | How many seconds lie between two payments. |
{: .fields }

**Only with real money**

| Field | Type | Meaning |
|---|---|---|
| `payment_provider`? | [User](chats.md#user) | The company that takes the money. |
| `payment_url`? | text | Where the card is entered. |
| `native_provider`? | text | The company, if the app can do that itself. |
| `can_save_credentials`? | true or false | The card can be saved. |
| `needs_password`? | true or false | For that the account needs a password. |
| `saved_credentials`? | list of [SavedCard](#savedcard) | Cards that were saved. |
| `additional_methods`? | list of [PaymentMethod](#paymentmethod) | Other ways to pay. |
| `max_tip_amount`? | number | The highest tip. |
| `suggested_tip_amounts`? | list of numbers | Tips that are suggested. |
| `needs_name`? | true or false | The name is needed. |
| `needs_phone_number`? | true or false | The phone number is needed. |
| `needs_email`? | true or false | The mail address is needed. |
| `needs_shipping_address`? | true or false | The address is needed. |
| `is_flexible`? | true or false | The price depends on the delivery. |
| `sends_phone_number_to_provider`? | true or false | The company gets the phone number. |
| `sends_email_to_provider`? | true or false | The company gets the mail address. |
| `terms_url`? | text | The terms. |
{: .fields }

**Answer of** [`getPaymentForm`](../money.md#stars-and-invoices)

```json
{
  "payment_form_id": "7293847562019283746",
  "type": "stars",
  "title": "Coffee",
  "description": "One cup",
  "currency": "XTR",
  "total_amount": 50,
  "prices": [{"label": "Coffee", "amount": 50}]
}
```

## PricePart

One part of a price.

| Field | Type | Meaning |
|---|---|---|
| `label` | text | What it is. |
| `amount` | number | How much, in the smallest unit of the currency. |
{: .fields }

**Part of** [PaymentForm](#paymentform)

## SavedCard

A card that was saved.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number. |
| `title` | text | Its name, such as `Visa *4242`. |
{: .fields }

**Part of** [PaymentForm](#paymentform)

## PaymentMethod

Another way to pay.

| Field | Type | Meaning |
|---|---|---|
| `url` | text | Its address. |
| `title` | text | Its name. |
{: .fields }

**Part of** [PaymentForm](#paymentform)

## PaidInvoice

What came out of paying a bill.

| Field | Type | Meaning |
|---|---|---|
| `message`? | [Message](messages.md#message) | The message about it. |
| `verification_url`? | text | The bank wants a confirmation there first. Then it is not paid yet. |
{: .fields }

**Answer of** [`payInvoice`](../money.md#stars-and-invoices)

```json
{

}
```

## StarSubscriptions

What this account pays for again and again.

| Field | Type | Meaning |
|---|---|---|
| `star_count` | number | How many Telegram Stars it has. |
| `subscriptions` | list of [StarSubscription](#starsubscription) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getStarSubscriptions`](../money.md#stars-and-invoices)

```json
{
  "star_count": 250,
  "subscriptions": [
    {"subscription_id": "stsub8Kq…", "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "star_count": 50, "subscription_period": 2592000, "expiration_date": 1801008000}
  ]
}
```

## StarSubscription

Something this account pays for again and again.

| Field | Type | Meaning |
|---|---|---|
| `subscription_id` | text | Its number. |
| `chat` | [Chat](chats.md#chat) | The channel or bot. |
| `star_count` | number | What it costs each time. |
| `subscription_period` | number | How many seconds lie between two payments. |
| `expiration_date` | number | Until when it is paid. |
| `title`? | text | What it is for. |
| `photo_url`? | text | A picture of it. |
| `invite_link`? | text | The link to the channel. |
| `invoice_link`? | text | The link to the bill of the bot. |
| `is_canceled`? | true or false | It will not be paid again. |
| `is_canceled_by_bot`? | true or false | The bot has ended it. |
| `can_be_reused`? | true or false | You can come back for free until it ends. |
| `is_balance_too_low`? | true or false | There were not enough stars. |
{: .fields }

**Part of** [StarSubscriptions](#starsubscriptions)

## StarTransactions

What has come in and gone out.

| Field | Type | Meaning |
|---|---|---|
| `transactions` | list of [StarTransaction](#startransaction) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getStarTransactions`](../money.md#stars-and-invoices), [`getTonTransactions`](../money.md#stars-and-invoices)

```json
{
  "transactions": [
    {"id": "stxE7hT…", "date": 1798416000, "amount": 250, "source": {"type": "user", "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}}
  ]
}
```

## StarTransaction

Telegram Stars or TON that were paid.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number. |
| `date` | number | When. |
| `amount` | any value | How much. A number for Telegram Stars, a text with billionths for TON. |
| `nanostar_amount`? | number | The rest, in billionths of a star. |
| `source`? | [TransactionPartner](#transactionpartner) | Who it comes from, if it has come in. |
| `receiver`? | [TransactionPartner](#transactionpartner) | Who has got it, if it has gone out. |
| `title`? | text | What it was for. |
| `description`? | text | The text below it. |
| `is_refund`? | true or false | It was given back. |
| `is_pending`? | true or false | It has not arrived yet. |
| `is_failed`? | true or false | It has not worked. |
| `is_gift`? | true or false | It was a gift. |
{: .fields }

**Part of** [StarTransactions](#startransactions)

## TransactionPartner

The other side of a payment.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `user`, `chat`, `fragment`, `telegram_ads`, `telegram_api`, `app_store`, `play_market`, `premium_bot` or `other`. |
| `user`? | [User](chats.md#user) | Who, for `user`. |
| `chat`? | [Chat](chats.md#chat) | Who, for `chat`. |
| `invoice_payload`? | text | The `payload` of the bill, for bots. |
| `subscription_period`? | number | How many seconds lie between two payments, for a subscription. |
| `withdrawal_date`? | number | When it was paid out. |
| `withdrawal_url`? | text | Where this can be seen. |
{: .fields }

**Part of** [StarTransaction](#startransaction)

## GiftCode

What a code for Telegram Premium is worth.

| Field | Type | Meaning |
|---|---|---|
| `creation_date` | number | When it was made. |
| `day_count`? | number | For how many days it is. |
| `is_from_giveaway` | true or false | It comes from a giveaway. |
| `creator`? | [Chat](chats.md#chat) | The channel that has given it. |
| `user`? | [User](chats.md#user) | Who can use it, if it is only for one person. |
| `use_date`? | number | When it was used. |
| `giveaway_message_id`? | number | Number of the message with the giveaway. |
{: .fields }

**Answer of** [`getGiftCodeInfo`](../money.md#stars-and-invoices)

```json
{
  "creation_date": 1798416000,
  "day_count": 90,
  "is_from_giveaway": true
}
```

## Gift

A gift that can be sent.

| Field | Type | Meaning |
|---|---|---|
| `id` | text | Its number, for `sendGift`. |
| `sticker` | [Sticker](media.md#sticker) | What it looks like. |
| `star_count` | number | What it costs. |
| `title`? | text | Its name. |
| `total_count`? | number | How many of it there are, if not everybody can have one. |
| `remaining_count`? | number | How many are left. |
| `upgrade_star_count`? | number | What it costs to turn it into a unique one. |
| `convert_star_count`? | number | How many Telegram Stars somebody gets who does not want to keep it. |
| `unique_gift_variant_count`? | number | How many different unique ones there are. |
| `personal_total_count`? | number | How many one person can buy. |
| `personal_remaining_count`? | number | How many of them are left. |
| `resale_count`? | number | How many people want to sell theirs. |
| `min_resale_star_count`? | number | What the cheapest of them costs. |
| `first_sale_date`? | number | When the first one was sold. |
| `last_sale_date`? | number | When the last one was sold. |
| `locked_until_date`? | number | Before this date you cannot buy it. |
| `background`? | [GiftBackground](#giftbackground) | The colours behind it. |
| `publisher_chat`? | [Chat](chats.md#chat) | Who has brought it out. |
| `is_premium`? | true or false | Only with Telegram Premium. |
| `is_sold_out`? | true or false | There is none left. |
| `is_for_birthday`? | true or false | It is for birthdays. |
| `is_new`? | true or false | It is new. |
| `has_colors`? | true or false | A unique one brings its colours for the name. |
| `is_auction`? | true or false | It is sold in an auction. |
| `auction_name`? | text | The name of the auction, for `getGiftAuction`. |
| `auction_start_date`? | number | When that begins. |
| `gifts_per_round`? | number | How many are sold in one round. |
{: .fields }

**Part of** [AvailableGifts](#availablegifts), [ReceivedGift](#receivedgift), [GiftAuction](#giftauction)

## GiftBackground

The colours behind a gift.

| Field | Type | Meaning |
|---|---|---|
| `center_color` | number | The colour in the middle. |
| `edge_color` | number | The colour at the edge. |
| `text_color` | number | The colour of the text. |
{: .fields }

**Part of** [Gift](#gift)

## AvailableGifts

The gifts that can be sent.

| Field | Type | Meaning |
|---|---|---|
| `gifts` | list of [Gift](#gift) | The gifts. |
{: .fields }

**Answer of** [`getAvailableGifts`](../money.md#gifts)

```json
{
  "gifts": [
    {"id": "5170145012310081615", "sticker": {"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "type": "regular", "width": 1280, "height": 720, "is_animated": false, "is_video": false}, "star_count": 50}
  ]
}
```

## CanSendGift

Whether this account can send a gift.

| Field | Type | Meaning |
|---|---|---|
| `can_send` | true or false | It can. |
| `reason`? | text | Why not. |
{: .fields }

**Answer of** [`canSendGift`](../money.md#gifts)

```json
{
  "can_send": true
}
```

## UniqueGift

A gift that exists only once.

| Field | Type | Meaning |
|---|---|---|
| `gift_id` | text | Number of the gift it was made from. |
| `base_name` | text | The name it shares with others. |
| `name` | text | Its own name, as in `t.me/nft/name`. |
| `number` | number | The number behind the name. |
| `model`? | [GiftAttribute](#giftattribute) | What it looks like. |
| `symbol`? | [GiftAttribute](#giftattribute) | The small pictures in the background. |
| `backdrop`? | [GiftAttribute](#giftattribute) | The colours of the background. |
| `original_details`? | [GiftDetails](#giftdetails) | Who has given it to whom when it was still a normal gift. |
| `owner_user`? | [User](chats.md#user) | Who it belongs to, if it is a person. |
| `owner_chat`? | [Chat](chats.md#chat) | Who it belongs to, if it is a channel. |
| `owner_name`? | text | The name of the owner. |
| `owner_address`? | text | The owner on the TON blockchain. |
| `gift_address`? | text | Its address on the TON blockchain. |
| `issued_count`? | number | How many like it were made. |
| `total_count`? | number | How many like it can be made. |
| `value_currency`? | text | The currency of its value. |
| `value_amount`? | number | What it is worth, in the smallest unit of the currency. |
| `resale_prices`? | list of [Price](#price) | What it costs, if the owner wants to sell it. |
| `is_resale_for_ton_only`? | true or false | It can only be paid with TON. |
| `crafting_chance_per_mille`? | number | How likely it is to become a rarer one, of 1000. |
| `colors`? | [UniqueGiftColors](#uniquegiftcolors) | Colours it brings for the name. |
| `collectible_id`? | text | Its number, for `setMyAccentColor`. |
| `publisher_chat`? | [Chat](chats.md#chat) | Who has brought it out. |
| `is_premium`? | true or false | The gift it was made from needs Telegram Premium. |
| `is_theme_available`? | true or false | It can give its colours to a chat. |
| `is_from_blockchain`? | true or false | It is on the TON blockchain. |
| `is_burned`? | true or false | It no longer exists, others were made from it. |
| `is_crafted`? | true or false | It was made from others. |
{: .fields }

**Answer of** [`getUniqueGift`](../money.md#unique-gifts)

**Part of** [ChatTheme](service.md#chattheme), [ReceivedUniqueGift](#receiveduniquegift), [GiftPurchaseOffer](#giftpurchaseoffer), [GiftsOnSale](#giftsonsale)

```json
{
  "gift_id": "5936013938331222567",
  "base_name": "Plush Pepe",
  "name": "PlushPepe-1024",
  "number": 1024
}
```

## GiftAttribute

Something that makes a gift special.

| Field | Type | Meaning |
|---|---|---|
| `name` | text | Its name. |
| `rarity_per_mille` | number | How often it exists, of 1000. 0 for those that are only made by hand. |
| `rarity`? | text | `uncommon`, `rare`, `epic` or `legendary`, for those that are only made by hand. |
| `sticker`? | [Sticker](media.md#sticker) | The picture, for a model and a symbol. |
| `backdrop_id`? | number | Its number, for a background. |
| `colors`? | [GiftColors](#giftcolors) | The colours, for a background. |
| `is_crafted`? | true or false | It only exists for gifts made from others. |
{: .fields }

**Part of** [UniqueGift](#uniquegift), [GiftVariants](#giftvariants), [GiftUpgradePreview](#giftupgradepreview)

## GiftColors

The colours of a background.

| Field | Type | Meaning |
|---|---|---|
| `center_color` | number | The colour in the middle. |
| `edge_color` | number | The colour at the edge. |
| `symbol_color` | number | The colour of the small pictures. |
| `text_color` | number | The colour of the text. |
{: .fields }

**Part of** [ShareBackdrop](members.md#sharebackdrop), [GiftAttribute](#giftattribute)

## UniqueGiftColors

Colours a gift brings for the name.

| Field | Type | Meaning |
|---|---|---|
| `model_custom_emoji_id` | text | The custom emoji of the gift. |
| `symbol_custom_emoji_id` | text | The custom emoji of the small pictures. |
| `light_theme_main_color` | number | The colour by day. |
| `light_theme_other_colors` | list of numbers | More colours by day. |
| `dark_theme_main_color` | number | The colour at night. |
| `dark_theme_other_colors` | list of numbers | More colours at night. |
{: .fields }

**Part of** [UniqueGift](#uniquegift)

## GiftDetails

Who has given a gift to whom.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When. |
| `sender_user`? | [User](chats.md#user) | Who has given it, if it was a person. |
| `sender_chat`? | [Chat](chats.md#chat) | Who has given it, if it was a channel. |
| `receiver_user`? | [User](chats.md#user) | Who has got it, if it was a person. |
| `receiver_chat`? | [Chat](chats.md#chat) | Who has got it, if it was a channel. |
| `text`? | text | What the giver has said. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
{: .fields }

**Part of** [UniqueGift](#uniquegift)

## ReceivedGift

A gift somebody has got, as the message says it.

| Field | Type | Meaning |
|---|---|---|
| `gift` | [Gift](#gift) | The gift. |
| `owned_gift_id`? | text | Its number, for `upgradeGift` and others. |
| `text`? | text | What the giver says. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `convert_star_count`? | number | How many Telegram Stars you get if you do not keep it. |
| `prepaid_upgrade_star_count`? | number | How much was paid for the upgrade already. |
| `prepaid_upgrade_hash`? | text | With this anybody can pay the upgrade, see `buyGiftUpgrade`. |
| `unique_gift_number`? | number | The number it will have as a unique one. |
| `can_be_upgraded`? | true or false | It can be turned into a unique one. |
| `is_upgrade_separate`? | true or false | The upgrade was paid later. |
| `is_private`? | true or false | Only you see who it is from. |
| `is_saved`? | true or false | It is in the profile. |
| `is_from_auction`? | true or false | It was bought in an auction. |
| `was_converted`? | true or false | It was turned into Telegram Stars. |
| `was_upgraded`? | true or false | It was turned into a unique one. |
| `was_refunded`? | true or false | The money was given back. |
{: .fields }

**Part of** [Message](messages.md#message)

## ReceivedUniqueGift

A unique gift somebody has got, as the message says it.

| Field | Type | Meaning |
|---|---|---|
| `gift` | [UniqueGift](#uniquegift) | The gift. |
| `origin` | text | How: `upgrade`, `transfer`, `resale`, `offer`, `craft`, `blockchain` or `gifted_upgrade`. |
| `owned_gift_id`? | text | Its number, for `transferGift` and others. |
| `text`? | text | What the giver says. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `transfer_star_count`? | number | What it costs to give it away. |
| `next_transfer_date`? | number | Before this date it cannot be given away. |
| `next_resale_date`? | number | Before this date it cannot be sold. |
| `export_date`? | number | Before this date it cannot be moved to the TON blockchain. |
| `last_resale_currency`? | text | In what it was paid. |
| `last_resale_amount`? | number | What it has cost. |
| `is_private`? | true or false | Only you see who it is from. |
| `is_saved`? | true or false | It is in the profile. |
| `was_refunded`? | true or false | The money was given back. |
{: .fields }

**Part of** [Message](messages.md#message)

## GiftPurchaseOffer

Somebody wants to buy a gift.

| Field | Type | Meaning |
|---|---|---|
| `gift` | [UniqueGift](#uniquegift) | The gift. |
| `price` | [Price](#price) | What they pay. |
| `state`? | text | `pending`, `accepted` or `rejected`. |
| `expiration_date`? | number | How long it counts. |
| `was_expired`? | true or false | It has ended before anybody has answered, for `gift_purchase_offer_rejected`. |
{: .fields }

**Part of** [Message](messages.md#message)

## OwnedGifts

Gifts of somebody.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `gifts` | list of [OwnedGift](#ownedgift) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`getBusinessAccountGifts`](../bots.md#business-accounts), [`getMyGifts`](../bots.md#business-accounts), [`getUserGifts`](../money.md#gifts), [`getChatGifts`](../money.md#gifts), [`getGiftsForCrafting`](../money.md#unique-gifts)

```json
{
  "total_count": 128,
  "gifts": [
    {"type": "regular", "gift": {"id": "5170145012310081615", "star_count": 15, "sticker": {"file_id": "CAACAgIAAxkB…", "emoji": "💝"}}, "owned_gift_id": "42", "send_date": 1798416000}
  ]
}
```

## OwnedGift

A gift that belongs to somebody.

| Field | Type | Meaning |
|---|---|---|
| `type` | text | `regular` or `unique`. |
| `gift` | any value | A [Gift](#gift), or for `unique` a [UniqueGift](#uniquegift) |
| `owned_gift_id`? | text | Its number, for `upgradeGift`, `transferGift` and others. Only for own gifts and those of channels. |
| `sender_user`? | [User](chats.md#user) | Who has given it, if it was a person. |
| `sender_chat`? | [Chat](chats.md#chat) | Who has given it, if it was a channel. |
| `send_date` | number | When. |
| `text`? | text | What the giver says. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `is_private`? | true or false | Only the owner sees who it is from. |
| `is_saved`? | true or false | It is in the profile. |
| `is_pinned`? | true or false | It stands at the top. |
| `collection_ids`? | list of numbers | The collections it belongs to. |
| `was_refunded`? | true or false | The money was given back. |
{: .fields }

**Only for a normal gift**

| Field | Type | Meaning |
|---|---|---|
| `can_be_upgraded`? | true or false | It can be turned into a unique one. |
| `convert_star_count`? | number | How many Telegram Stars you get if you do not keep it. |
| `prepaid_upgrade_star_count`? | number | How much was paid for the upgrade already. |
| `prepaid_upgrade_hash`? | text | With this anybody can pay the upgrade, see `buyGiftUpgrade`. |
| `is_upgrade_separate`? | true or false | The upgrade was paid later. |
| `unique_gift_number`? | number | The number it will have as a unique one. |
{: .fields }

**Only for a unique gift**

| Field | Type | Meaning |
|---|---|---|
| `can_be_transferred`? | true or false | It can be given away. |
| `transfer_star_count`? | number | What that costs. |
| `next_transfer_date`? | number | Before this date it cannot be given away. |
| `next_resale_date`? | number | Before this date it cannot be sold. |
| `next_crafting_date`? | number | Before this date it cannot be used for `craftGift`. |
| `export_date`? | number | Before this date it cannot be moved to the TON blockchain. |
| `drop_original_details_star_count`? | number | What it costs to forget who has given it. |
{: .fields }

**Part of** [OwnedGifts](#ownedgifts)

## GiftCollection

Gifts shown together in a profile.

| Field | Type | Meaning |
|---|---|---|
| `collection_id` | number | Its number. |
| `name` | text | Its name. |
| `gift_count` | number | How many gifts it has. |
| `icon`? | [Sticker](media.md#sticker) | The picture of it. |
{: .fields }

**Answer of** [`getGiftCollections`](../money.md#gifts) (a list), [`createGiftCollection`](../money.md#gifts), [`editGiftCollection`](../money.md#gifts)

```json
{
  "collection_id": 3,
  "name": "Favourites",
  "gift_count": 8
}
```

## GiftVariants

Everything a gift can become.

| Field | Type | Meaning |
|---|---|---|
| `models` | list of [GiftAttribute](#giftattribute) | What it can look like. |
| `symbols` | list of [GiftAttribute](#giftattribute) | The small pictures it can have. |
| `backdrops` | list of [GiftAttribute](#giftattribute) | The backgrounds it can have. |
{: .fields }

**Answer of** [`getGiftUpgradeVariants`](../money.md#unique-gifts)

**Part of** [GiftsOnSale](#giftsonsale)

```json
{
  "models": [{"name": "Raindrops", "rarity_per_mille": 15}],
  "symbols": [{"name": "Raindrops", "rarity_per_mille": 15}],
  "backdrops": [{"name": "Raindrops", "rarity_per_mille": 15}]
}
```

## GiftUpgradePreview

What an upgrade costs, and examples of what comes out.

| Field | Type | Meaning |
|---|---|---|
| `models` | list of [GiftAttribute](#giftattribute) | What it can look like. |
| `symbols` | list of [GiftAttribute](#giftattribute) | The small pictures it can have. |
| `backdrops` | list of [GiftAttribute](#giftattribute) | The backgrounds it can have. |
| `prices` | list of [GiftUpgradePrice](#giftupgradeprice) | How the price changes. |
| `next_prices` | list of [GiftUpgradePrice](#giftupgradeprice) | The next prices, more exactly. |
{: .fields }

**Answer of** [`getGiftUpgradePreview`](../money.md#unique-gifts)

```json
{
  "models": [{"name": "Raindrops", "rarity_per_mille": 15}],
  "symbols": [{"name": "Raindrops", "rarity_per_mille": 15}],
  "backdrops": [{"name": "Raindrops", "rarity_per_mille": 15}],
  "prices": [{"date": 1798416000, "star_count": 50}],
  "next_prices": [{"date": 1798416000, "star_count": 50}]
}
```

## GiftUpgradePrice

The price of an upgrade from a certain time on.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | From when. |
| `star_count` | number | What it costs. |
{: .fields }

**Part of** [GiftUpgradePreview](#giftupgradepreview)

## GiftValue

What a unique gift is worth.

| Field | Type | Meaning |
|---|---|---|
| `currency` | text | The currency of all amounts. |
| `value` | number | What it is worth, in the smallest unit of the currency. |
| `is_value_average` | true or false | It is the average of others like it. |
| `initial_sale_date` | number | When it was sold as a normal gift. |
| `initial_sale_star_count` | number | What it cost then. |
| `initial_sale_price` | number | The same in the currency. |
| `last_sale_date`? | number | When it was sold the last time. |
| `last_sale_price`? | number | What it cost then. |
| `is_last_sale_on_fragment` | true or false | That was on Fragment. |
| `minimum_price`? | number | What the cheapest of its kind costs. |
| `average_sale_price`? | number | What its kind costs on average. |
| `telegram_listed_gift_count`? | number | How many of its kind are for sale in Telegram. |
| `fragment_listed_gift_count`? | number | How many are for sale on Fragment. |
| `fragment_url`? | text | Where that is. |
{: .fields }

**Answer of** [`getUniqueGiftValue`](../money.md#unique-gifts)

```json
{
  "currency": "USD",
  "value": 1850,
  "is_value_average": false,
  "initial_sale_date": 1735689600,
  "initial_sale_star_count": 200,
  "initial_sale_price": 260,
  "is_last_sale_on_fragment": false
}
```

## GiftsOnSale

Unique gifts people want to sell.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `gifts` | list of [UniqueGift](#uniquegift) | This page. |
| `attributes`? | [GiftVariants](#giftvariants) | What they look like, to choose from. |
| `next_offset`? | text | Give this as `offset` to get the next page. |
{: .fields }

**Answer of** [`searchResaleGifts`](../money.md#unique-gifts)

```json
{
  "total_count": 128,
  "gifts": [{"gift_id": "5936013938331222567", "base_name": "Plush Pepe", "name": "PlushPepe-1024", "number": 1024}]
}
```

## GiftAuction

An auction for gifts.

| Field | Type | Meaning |
|---|---|---|
| `gift` | [Gift](#gift) | The gift. |
| `state` | [GiftAuctionState](#giftauctionstate) | How it stands. |
| `my_bid` | [GiftAuctionBid](#giftauctionbid) | What this account has offered. |
{: .fields }

**Answer of** [`getActiveGiftAuctions`](../money.md#auctions) (a list), [`getGiftAuction`](../money.md#auctions)

```json
{
  "gift": {
    "id": "5170145012310081615",
    "sticker": {"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "type": "regular", "width": 1280, "height": 720, "is_animated": false, "is_video": false},
    "star_count": 50
  },
  "state": {"is_finished": false},
  "my_bid": {"acquired_count": 0, "was_returned": false}
}
```

## GiftAuctionState

How an auction stands.

| Field | Type | Meaning |
|---|---|---|
| `is_finished` | true or false | It is over. |
| `start_date`? | number | When it has begun. |
| `end_date`? | number | When it ends. |
| `current_round`? | number | The round that goes on. |
| `round_count`? | number | How many rounds there are. |
| `next_round_date`? | number | When the next one begins. |
| `rounds`? | list of [GiftAuctionRound](#giftauctionround) | How long the rounds are. |
| `remaining_count`? | number | How many gifts are left. |
| `last_gift_number`? | number | The number of the last gift that was won. |
| `min_bid`? | number | The lowest offer that can win, in Telegram Stars. |
| `bid_levels`? | list of [GiftAuctionLevel](#giftauctionlevel) | Which offer has which place. |
| `top_bidders`? | list of [User](chats.md#user) | Who has offered most. |
| `average_price`? | number | What they have cost on average, if it is over. |
| `telegram_listed_gift_count`? | number | How many of them are for sale in Telegram, if it is over. |
| `fragment_listed_gift_count`? | number | How many of them are for sale on Fragment, if it is over. |
| `fragment_url`? | text | Where that is. |
{: .fields }

**Part of** [GiftAuction](#giftauction), [GiftAuctionUpdate](#giftauctionupdate)

## GiftAuctionRound

From this round on every round takes this long.

| Field | Type | Meaning |
|---|---|---|
| `number` | number | The first of them. |
| `duration` | number | How many seconds it takes. |
{: .fields }

**Part of** [GiftAuctionState](#giftauctionstate)

## GiftAuctionLevel

Which offer has which place.

| Field | Type | Meaning |
|---|---|---|
| `position` | number | The place. |
| `star_count` | number | How many Telegram Stars. |
| `date` | number | When it was offered. |
{: .fields }

**Part of** [GiftAuctionState](#giftauctionstate)

## GiftAuctionBid

What this account has offered.

| Field | Type | Meaning |
|---|---|---|
| `star_count`? | number | How many Telegram Stars. |
| `date`? | number | When. |
| `next_star_count`? | number | The lowest it can offer next. |
| `acquired_count` | number | How many gifts it has won. |
| `receiver`? | [Chat](chats.md#chat) | Who gets the gift. |
| `was_returned` | true or false | The stars were given back, the offer was too low. |
{: .fields }

**Part of** [GiftAuction](#giftauction), [GiftAuctionUpdate](#giftauctionupdate)

## AcquiredGift

A gift that was won in an auction.

| Field | Type | Meaning |
|---|---|---|
| `receiver` | [Chat](chats.md#chat) | Who has got it. |
| `date` | number | When. |
| `star_count` | number | What it has cost. |
| `round` | number | In which round. |
| `position` | number | In which place. |
| `unique_gift_number`? | number | The number it will have as a unique one. |
| `text`? | text | What was written with it. |
| `entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in it. |
| `is_private`? | true or false | Only the receiver sees who it is from. |
{: .fields }

**Answer of** [`getGiftAuctionAcquiredGifts`](../money.md#auctions) (a list)

```json
{
  "receiver": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "date": 1798416000,
  "star_count": 50,
  "round": 2,
  "position": 17
}
```

## GiftAuctionUpdate

Something has happened in an auction.

| Field | Type | Meaning |
|---|---|---|
| `gift_id` | text | Which gift. |
| `state`? | [GiftAuctionState](#giftauctionstate) | How it stands now. |
| `my_bid`? | [GiftAuctionBid](#giftauctionbid) | What this account has offered. |
{: .fields }

**Update** `gift_auction`

```json
{
  "gift_id": "5936013938331222567"
}
```

## GiftCraftFailed

A gift could not be made out of others. They are gone.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When. |
{: .fields }

