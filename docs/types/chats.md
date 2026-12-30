---
title: People and chats
description: "Who you write with, and the lists of them: User, Chat, ChatPhoto, Birthdate, ChatLocation, GiftTypes, …"
parent: Types
nav_order: 4
generated: true
---

# People and chats

Who you write with, and the lists of them. A `?` means: the field is only there if there is something to say.

* [User](#user)
* [Chat](#chat)
* [ChatPhoto](#chatphoto)
* [Birthdate](#birthdate)
* [ChatLocation](#chatlocation)
* [GiftTypes](#gifttypes)
* [ChatInfo](#chatinfo)
* [Chats](#chats)
* [ChatFolder](#chatfolder)
* [FoundChats](#foundchats)
* [SimilarChats](#similarchats)
* [JoinedChat](#joinedchat)
* [InviteLinkInfo](#invitelinkinfo)
* [Peer](#peer)
* [AvailableName](#availablename)
* [SendAsChat](#sendaschat)
* [ImportedContacts](#importedcontacts)
* [BlockedUsers](#blockedusers)
* [Blocked](#blocked)
* [UserProfilePhotos](#userprofilephotos)
{: .names }

## User

A person or a bot.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | The number of the account. It never changes. |
| `is_bot` | true or false | It is a bot. |
| `first_name` | text | First name. Empty for deleted accounts. |
| `last_name`? | text | Last name. |
| `username`? | text | The name in `t.me/name`, without `@`. |
| `language_code`? | text | The language of the app. |
| `is_premium`? | true or false | Has Telegram Premium. |
| `is_contact`? | true or false | In your contacts. |
| `is_mutual_contact`? | true or false | You are in their contacts too. |
| `is_close_friend`? | true or false | One of your close friends. |
| `is_deleted`? | true or false | The account was deleted. |
| `is_verified`? | true or false | Checked by Telegram, with the blue mark. |
| `is_restricted`? | true or false | Restricted by Telegram. |
| `is_scam`? | true or false | Many have reported it as a fraud. |
| `is_fake`? | true or false | Many have reported it as somebody else. |
| `is_support`? | true or false | Belongs to the support of Telegram. |
| `is_stories_hidden`? | true or false | Their stories are in the archive. |
{: .fields }

**Only from getUsers, getContacts, addContact and importContacts**

| Field | Type | Meaning |
|---|---|---|
| `photo`? | [ChatPhoto](#chatphoto) | The photo. |
| `active_usernames`? | list of texts | All names they have in `t.me/name`. |
| `status`? | text | `online`, `offline`, `recently`, `last_week`, `last_month` or `long_ago`. Not for bots. |
| `last_online_date`? | number | When they were last here, for `offline`. |
| `next_offline_date`? | number | Until when they count as online, for `online`. |
| `phone_number`? | text | The phone number, if you may see it. |
| `is_stories_unavailable`? | true or false | They have no stories you can see. |
| `is_contact_require_premium`? | true or false | Only people with Telegram Premium can write to them. |
| `paid_message_star_count`? | number | How many Telegram Stars a message to them costs. |
| `accent_color_id`? | number | Number of the colour of the name. |
| `background_custom_emoji_id`? | text | The custom emoji behind answers and links. |
| `profile_accent_color_id`? | number | Number of the colour of the profile. |
| `profile_background_custom_emoji_id`? | text | The custom emoji behind the profile. |
| `emoji_status_custom_emoji_id`? | text | The custom emoji behind the name. |
| `emoji_status_expiration_date`? | number | How long that emoji stays there. |
| `community_id`? | number | The community it belongs to. |
{: .fields }

**Only for bots, from getMe and getUsers. For a person getMe always says the same**

| Field | Type | Meaning |
|---|---|---|
| `can_join_groups`? | true or false | It can be added to groups. |
| `can_read_all_group_messages`? | true or false | It sees all messages of a group, not only those that are meant for it. |
| `supports_inline_queries`? | true or false | It has an inline mode. |
| `supports_guest_queries`? | true or false | It answers in chats it is not in. |
| `supports_join_request_queries`? | true or false | It can decide who may join a chat. |
| `needs_inline_query_location`? | true or false | Its inline mode asks for the place. |
| `can_connect_to_business`? | true or false | It can work for a business account. |
| `can_manage_bots`? | true or false | It can manage other bots. |
| `has_main_web_app`? | true or false | It has a web app. |
| `has_topics_enabled`? | true or false | The chat with it has topics. |
| `has_topic_sidebar`? | true or false | They are shown at the side. |
| `allows_users_to_create_topics`? | true or false | People can open topics there. |
| `can_be_edited`? | true or false | It belongs to this account. |
| `can_be_added_to_attachment_menu`? | true or false | It can be added to the attachment menu. |
| `added_to_attachment_menu`? | true or false | It was added there. |
| `active_users_count`? | number | How many people use it every month. |
| `inline_query_placeholder`? | text | What is written in the text field in inline mode. |
{: .fields }

**Answer of** [`getMe`](../bot-methods.md#sending-files-and-updates), [`getUsers`](../user-methods.md#people-and-messages) (a list), [`getContacts`](../user-methods.md#chats-history-and-members) (a list), [`addContact`](../user-methods.md#chats-history-and-members), [`getMyBots`](../bots.md#your-own-bots) (a list), [`createBot`](../bots.md#your-own-bots), [`setBotSettings`](../bots.md#your-own-bots)

**Part of** [Message](messages.md#message), [MessageEntity](messages.md#messageentity), [Origin](messages.md#origin), [GivenReaction](messages.md#givenreaction), [MessageViewer](messages.md#messageviewer), [PollAnswer](media.md#pollanswer), [ChecklistTask](media.md#checklisttask), [Chat](#chat), [JoinedChat](#joinedchat), [SendAsChat](#sendaschat), [ImportedContacts](#importedcontacts), [Blocked](#blocked), [ChatMember](members.md#chatmember), [ChatInviteLink](members.md#chatinvitelink), [InviteLinkMember](members.md#invitelinkmember), [JoinRequest](members.md#joinrequest), [DirectMessagesTopic](members.md#directmessagestopic), [LinkOwner](members.md#linkowner), [ChatSettings](members.md#chatsettings), [ChatEvent](members.md#chatevent), [ChatBoostSource](members.md#chatboostsource), [VideoChatMember](members.md#videochatmember), [Story](stories.md#story), [StoryViewer](stories.md#storyviewer), [InvitedUsers](service.md#invitedusers), [NewOwner](service.md#newowner), [ProximityAlert](service.md#proximityalert), [GiveawayWinners](service.md#giveawaywinners), [CallbackQuery](bots.md#callbackquery), [InlineQuery](bots.md#inlinequery), [ChosenInlineResult](bots.md#choseninlineresult), [PreCheckoutQuery](bots.md#precheckoutquery), [ShippingQuery](bots.md#shippingquery), [PurchasedPaidMedia](bots.md#purchasedpaidmedia), [BotSubscription](bots.md#botsubscription), [GameHighScore](bots.md#gamehighscore), [ManagedBotCreated](bots.md#managedbotcreated), [ManagedBotUpdated](bots.md#managedbotupdated), [BotAccess](bots.md#botaccess), [WidgetQuery](bots.md#widgetquery), [BusinessConnection](business.md#businessconnection), [ConnectedBot](business.md#connectedbot), [PaymentForm](money.md#paymentform), [TransactionPartner](money.md#transactionpartner), [GiftCode](money.md#giftcode), [UniqueGift](money.md#uniquegift), [GiftDetails](money.md#giftdetails), [OwnedGift](money.md#ownedgift), [GiftAuctionState](money.md#giftauctionstate), [WalletAddress](wallet.md#walletaddress), [WalletPartner](wallet.md#walletpartner), [RichText](rich.md#richtext), [Album](updates.md#album), [MessageReaction](updates.md#messagereaction), [ChatAction](updates.md#chataction), [ChatJoinRequest](updates.md#chatjoinrequest), [UserStatus](updates.md#userstatus), [UserUpdated](updates.md#userupdated), [UserBlocked](updates.md#userblocked), [Call](updates.md#call), [ChatMemberUpdated](updates.md#chatmemberupdated)

```json
{
  "id": 1234567,
  "is_bot": false,
  "first_name": "Anna",
  "last_name": "Smith",
  "username": "anna"
}
```

## Chat

A chat with a person, a group, a supergroup or a channel.

| Field | Type | Meaning |
|---|---|---|
| `id` | number | Its number, for `chat_id`. People have positive numbers, everything else negative ones. |
| `type` | text | `private`, `group`, `supergroup` or `channel`. |
| `title`? | text | The name of a group or channel. |
| `username`? | text | The name in `t.me/name`, without `@`. |
| `first_name`? | text | First name of the person. |
| `last_name`? | text | Last name of the person. |
| `is_forum`? | true or false | It has topics. |
| `is_direct_messages`? | true or false | People write here to a channel. |
| `is_bot`? | true or false | It is the chat with a bot. |
| `is_verified`? | true or false | Checked by Telegram, with the blue mark. |
| `is_restricted`? | true or false | Restricted by Telegram. |
| `is_scam`? | true or false | Many have reported it as a fraud. |
| `is_fake`? | true or false | Many have reported it as somebody else. |
| `is_support`? | true or false | Belongs to the support of Telegram. |
| `is_creator`? | true or false | It belongs to this account. |
| `is_admin`? | true or false | This account is an administrator there. |
| `is_stories_hidden`? | true or false | Its stories are in the archive. |
| `is_call_active`? | true or false | It has a video chat. |
| `is_call_not_empty`? | true or false | Somebody is in the video chat. |
| `has_protected_content`? | true or false | Nothing can be forwarded or saved. |
| `sign_messages`? | true or false | Posts have the name of their author. |
| `show_message_sender_name`? | true or false | Posts show the profile of their author. |
| `has_automatic_translation`? | true or false | Posts are translated by themselves. |
| `has_forum_tabs`? | true or false | Topics are shown as tabs. |
| `has_forum_sidebar`? | true or false | Topics are shown at the side. |
| `has_direct_messages_group`? | true or false | People can write to the channel. |
| `denied_permissions`? | list of texts | What members of the group may not do, with the names of [ChatPermissions](#chatpermissions). Empty if they may do everything, missing if it is not known. |
| `member_count`? | number | How many members it has. Only from `getChat` and `getSimilarChats`. |
| `missing_user_ids`? | list of numbers | Who could not be added because of their privacy settings. Only from `createGroup`. |
| `administrator_rights`? | [ChatAdministratorRights](members.md#chatadministratorrights) | What this account may do there. Only from `getChat`. |
| `level`? | number | Its level, from boosts. Only from `getChat`. |
{: .fields }

**Only from getChat**

| Field | Type | Meaning |
|---|---|---|
| `photo`? | [ChatPhoto](#chatphoto) | The photo. |
| `active_usernames`? | list of texts | All names it has in `t.me/name`. |
| `pinned_message`? | [Message](messages.md#message) | The pinned message. |
| `message_auto_delete_time`? | number | Messages are deleted after this many seconds. |
| `max_reaction_count`? | number | How many different reactions a message can have. |
| `paid_message_star_count`? | number | How many Telegram Stars a message costs. |
| `accepted_gift_types`? | [GiftTypes](#gifttypes) | Which gifts it takes. |
| `accent_color_id`? | number | Number of the colour of the name. |
| `background_custom_emoji_id`? | text | The custom emoji behind answers and links. |
| `profile_accent_color_id`? | number | Number of the colour of the profile. |
| `profile_background_custom_emoji_id`? | text | The custom emoji behind the profile. |
| `emoji_status_custom_emoji_id`? | text | The custom emoji behind the name. |
| `emoji_status_expiration_date`? | number | How long that emoji stays there. |
| `theme_name`? | text | The emoji of its colours. |
| `gift_count`? | number | How many gifts it shows. |
| `folder_id`? | number | 1: it is in the archive. |
| `community_id`? | number | The community it belongs to. |
| `is_translations_disabled`? | true or false | The app does not offer to translate it. |
| `can_schedule_messages`? | true or false | There are messages waiting, see [Later](../user-methods.md#later) |
| `is_stories_unavailable`? | true or false | It has no stories you can see. |
| `is_pinned_stories_available`? | true or false | It has stories in its profile. |
{: .fields }

**Only from getChat, for a person**

| Field | Type | Meaning |
|---|---|---|
| `bio`? | text | What they write about themselves. |
| `phone_number`? | text | The phone number, if you may see it. |
| `is_contact`? | true or false | In your contacts. |
| `is_blocked`? | true or false | You have blocked them. |
| `common_chat_count`? | number | How many groups you have in common. |
| `birthdate`? | [Birthdate](#birthdate) | The birthday. |
| `personal_chat`? | [Chat](#chat) | The channel in the profile. |
| `has_private_forwards`? | true or false | Forwarded messages do not lead to the profile. |
| `has_restricted_voice_and_video_messages`? | true or false | Does not take voice and video messages. |
| `has_private_read_dates`? | true or false | Does not show when a message was read. |
| `private_forward_name`? | text | The name on forwarded messages, if they do not lead to the profile. |
| `settings`? | [ChatSettings](members.md#chatsettings) | What the app offers at the top of the chat. |
| `note`? | text | Your note about this contact. |
| `note_entities`? | list of [MessageEntity](messages.md#messageentity) | Bold words, links and so on in the note. |
| `rating`? | [UserRating](money.md#userrating) | The rating, from Telegram Stars that were spent. |
| `pending_rating`? | [UserRating](money.md#userrating) | The rating it will be, only for this account. |
| `pending_rating_date`? | number | When that will be. |
| `first_profile_audio`? | [Audio](media.md#audio) | The first piece of music in the profile. |
| `business_intro`? | [BusinessIntro](business.md#businessintro) | The greeting of a business. |
| `business_location`? | [BusinessLocation](business.md#businesslocation) | The address of a business. |
| `business_opening_hours`? | [BusinessOpeningHours](business.md#businessopeninghours) | When a business is open. |
| `ton_wallet_card`? | [WalletCard](wallet.md#walletcard) | The [wallet](wallet.md) in the profile. |
| `display_gifts_button`? | true or false | The app shows a button for gifts. |
| `is_phone_calls_available`? | true or false | You can call them. |
| `is_phone_calls_private`? | true or false | They do not take calls from you. |
| `is_video_calls_available`? | true or false | You can call them with video. |
| `can_pin_message`? | true or false | Messages can be pinned in this chat. |
| `is_contact_require_premium`? | true or false | Only people with Telegram Premium can write to them. |
| `is_blocked_my_stories_from`? | true or false | They do not see your stories. |
| `is_wallpaper_overridden`? | true or false | They have chosen the background of the chat for both of you. |
| `is_ads_enabled`? | true or false | They see advertisements. |
| `can_view_revenue`? | true or false | You may see what this bot earns. |
| `bot_can_manage_emoji_status`? | true or false | This bot may change the emoji behind your name. |
| `uses_unofficial_app`? | true or false | They use a program Telegram warns about. |
{: .fields }

**Only from getChat, for a group or channel**

| Field | Type | Meaning |
|---|---|---|
| `description`? | text | The description. |
| `invite_link`? | text | The invite link, for administrators. |
| `online_count`? | number | How many members are online. |
| `permissions`? | [ChatPermissions](members.md#chatpermissions) | What members may do. |
| `available_reactions`? | list of [ReactionType](messages.md#reactiontype) | The reactions that are allowed, empty for none. Missing if all are. |
| `slow_mode_delay`? | number | Seconds between two messages of the same member. |
| `linked_chat_id`? | number | The discussion group of the channel, or the channel of the group. |
| `location`? | [ChatLocation](#chatlocation) | The place it belongs to. |
| `pending_join_request_count`? | number | How many people wait to be let in. |
| `sticker_set_name`? | text | The stickers of the group. |
| `custom_emoji_sticker_set_name`? | text | The custom emoji of the group. |
| `can_set_sticker_set`? | true or false | You may change the stickers of the group. |
| `unrestrict_boost_count`? | number | With this many boosts a member is free of slow mode and permissions. |
| `join_to_send_messages`? | true or false | Only members can write. |
| `join_by_request`? | true or false | An administrator has to let people in. |
| `has_hidden_members`? | true or false | Only administrators see the members. |
| `has_visible_history`? | true or false | New members can read older messages. |
| `has_aggressive_anti_spam_enabled`? | true or false | Telegram removes spam strictly. |
| `can_send_paid_media`? | true or false | Media that costs Telegram Stars can be sent. |
| `can_send_gift`? | true or false | Gifts can be sent to it. |
| `administrator_count`? | number | How many administrators it has. |
| `kicked_count`? | number | How many people are banned. |
| `banned_count`? | number | How many people are restricted. |
| `subscription_until_date`? | number | Until when your subscription is paid. |
| `unread_count`? | number | How many messages are not read. |
| `read_inbox_max_id`? | number | Up to here this account has read. |
| `read_outbox_max_id`? | number | Up to here the others have read. |
| `available_min_id`? | number | Older messages were hidden from this account. |
| `boosts_applied`? | number | How many boosts you have given it. |
| `slow_mode_next_send_date`? | number | When you can write again. |
| `migrate_from_chat_id`? | number | Its number when it was a group. |
| `migrated_from_max_message_id`? | number | The last message from that time. |
| `send_as_chat`? | [Chat](#chat) | In whose name you write there. |
| `guard_bot`? | [User](#user) | The bot that decides who may join. |
| `stats_dc_id`? | number | Where Telegram keeps its statistics. |
| `can_view_participants`? | true or false | You may see the members. |
| `can_set_username`? | true or false | You may change its public name. |
| `can_set_location`? | true or false | You may change its place. |
| `can_view_stats`? | true or false | You may see its statistics. |
| `can_view_revenue`? | true or false | You may see what it earns. |
| `can_view_stars_revenue`? | true or false | The same for Telegram Stars. |
| `can_delete_channel`? | true or false | You may delete it. |
| `is_ads_restricted`? | true or false | It shows no advertisements. |
| `is_paid_reactions_available`? | true or false | People can react with Telegram Stars. |
| `is_paid_messages_available`? | true or false | Messages can be made to cost something. |
| `view_forum_as_messages`? | true or false | You see its topics as one chat. |
| `has_welcome_messages`? | true or false | New members are greeted. |
{: .fields }

**Answer of** [`getTopChats`](../user-methods.md#chats-history-and-members) (a list), [`getChatFolderNewChats`](../user-methods.md#folders-of-the-chat-list) (a list), [`getChatsToLeaveWithFolder`](../user-methods.md#folders-of-the-chat-list) (a list), [`getChat`](../bot-methods.md#everything-else), [`createGroup`](../user-methods.md#chats-history-and-members), [`createSupergroup`](../user-methods.md#chats-history-and-members), [`createChannel`](../user-methods.md#chats-history-and-members), [`getSuitableDiscussionChats`](../user-methods.md#manage-a-chat) (a list), [`getMyPublicChats`](../user-methods.md#chats-history-and-members) (a list), [`getCommonChats`](../user-methods.md#chats-history-and-members) (a list)

**Part of** [Message](messages.md#message), [ExternalReply](messages.md#externalreply), [Origin](messages.md#origin), [StoryLink](messages.md#storylink), [GivenReaction](messages.md#givenreaction), [PollAnswer](media.md#pollanswer), [ChecklistTask](media.md#checklisttask), [ChatInfo](#chatinfo), [ChatFolder](#chatfolder), [FoundChats](#foundchats), [SimilarChats](#similarchats), [JoinedChat](#joinedchat), [InviteLinkInfo](#invitelinkinfo), [Peer](#peer), [SendAsChat](#sendaschat), [Blocked](#blocked), [ChatMember](members.md#chatmember), [DirectMessagesTopic](members.md#directmessagestopic), [FolderLink](members.md#folderlink), [FolderLinkInfo](members.md#folderlinkinfo), [BoostSlot](members.md#boostslot), [VideoChatMember](members.md#videochatmember), [Story](stories.md#story), [ChatStories](stories.md#chatstories), [StoryViewer](stories.md#storyviewer), [Privacy](account.md#privacy), [PhoneCall](service.md#phonecall), [GiftedPremium](service.md#giftedpremium), [Giveaway](service.md#giveaway), [GiveawayWinners](service.md#giveawaywinners), [GiveawayPrizeStars](service.md#giveawayprizestars), [StoppedGeneration](bots.md#stoppedgeneration), [WidgetQuery](bots.md#widgetquery), [DeletedBusinessMessages](business.md#deletedbusinessmessages), [StarSubscription](money.md#starsubscription), [TransactionPartner](money.md#transactionpartner), [GiftCode](money.md#giftcode), [Gift](money.md#gift), [UniqueGift](money.md#uniquegift), [GiftDetails](money.md#giftdetails), [OwnedGift](money.md#ownedgift), [GiftAuctionBid](money.md#giftauctionbid), [AcquiredGift](money.md#acquiredgift), [WalletPartner](wallet.md#walletpartner), [DeletedMessages](updates.md#deletedmessages), [DeletedScheduledMessages](updates.md#deletedscheduledmessages), [Album](updates.md#album), [MessageReaction](updates.md#messagereaction), [MessageReactionCount](updates.md#messagereactioncount), [MessageViews](updates.md#messageviews), [MessagesRead](updates.md#messagesread), [PinnedMessages](updates.md#pinnedmessages), [ChatAction](updates.md#chataction), [ChatJoinRequest](updates.md#chatjoinrequest), [ChatUpdated](updates.md#chatupdated), [DraftMessage](updates.md#draftmessage), [UserBlocked](updates.md#userblocked), [VideoChat](updates.md#videochat), [ChatMemberUpdated](updates.md#chatmemberupdated), [ChatBoostUpdated](updates.md#chatboostupdated), [ChatBoostRemoved](updates.md#chatboostremoved)

```json
{
  "id": -1001234567890,
  "type": "supergroup",
  "title": "Team",
  "username": "team_room"
}
```

## ChatPhoto

The photo of a chat, in two sizes.

| Field | Type | Meaning |
|---|---|---|
| `small_file_id` | text | Downloads it with 160 x 160 pixels. |
| `small_file_unique_id` | text | Always the same for the same file. |
| `big_file_id` | text | Downloads it with 640 x 640 pixels. |
| `big_file_unique_id` | text | Always the same for the same file. |
{: .fields }

**Part of** [User](#user), [Chat](#chat)

## Birthdate

A birthday.

| Field | Type | Meaning |
|---|---|---|
| `day` | number | The day. |
| `month` | number | The month. |
| `year`? | number | The year, if it is shown. |
{: .fields }

**Part of** [Message](messages.md#message), [Chat](#chat)

## ChatLocation

The place a group belongs to.

| Field | Type | Meaning |
|---|---|---|
| `location` | [Location](media.md#location) | Where it is. |
| `address` | text | Its address. |
{: .fields }

**Part of** [Chat](#chat)

## GiftTypes

Which gifts somebody takes.

| Field | Type | Meaning |
|---|---|---|
| `unlimited_gifts` | true or false | Gifts everybody can buy. |
| `limited_gifts` | true or false | Gifts of which there are only some. |
| `unique_gifts` | true or false | Gifts that exist only once. |
| `premium_subscription` | true or false | Telegram Premium. |
| `gifts_from_channels` | true or false | Gifts from channels. |
{: .fields }

**Part of** [Chat](#chat), [GlobalPrivacy](account.md#globalprivacy)

## ChatInfo

One line of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](#chat) | The chat. |
| `last_message`? | [Message](messages.md#message) | The newest message. |
| `unread_count` | number | How many messages are not read. |
| `unread_mention_count` | number | How many of them mention this account. |
| `last_read_message_id` | number | Up to here this account has read. |
| `last_read_outgoing_message_id` | number | Up to here the others have read. |
| `is_pinned` | true or false | Pinned to the top. |
| `is_muted` | true or false | Without notifications. |
| `is_marked_as_unread` | true or false | Marked as unread by hand. |
{: .fields }

**Part of** [Chats](#chats)

## Chats

A page of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `chats` | list of [ChatInfo](#chatinfo) | This page. |
| `next_offset`? | text | Give this as `offset` to get the next page. Missing at the end. |
{: .fields }

**Answer of** [`getChats`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "chats": [
    {"chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}, "unread_count": 3, "unread_mention_count": 0, "last_read_message_id": 39, "last_read_outgoing_message_id": 41, "is_pinned": false, "is_muted": false, "is_marked_as_unread": false}
  ],
  "next_offset": "1798416000_42_-1001234567890"
}
```

## ChatFolder

A folder of the list of chats.

| Field | Type | Meaning |
|---|---|---|
| `folder_id` | number | Its number. |
| `name` | text | Its name. |
| `is_shared` | true or false | It came from a link or was shared with one. |
| `icon_emoji`? | text | The emoji of its icon. |
| `color`? | number | Number of its colour. |
| `pinned_chats` | list of [Chat](#chat) | Pinned to its top. |
| `included_chats` | list of [Chat](#chat) | Always in it. |
| `excluded_chats` | list of [Chat](#chat) | Never in it. |
| `include_contacts` | true or false | All chats with contacts. |
| `include_non_contacts` | true or false | All chats with other people. |
| `include_groups` | true or false | All groups. |
| `include_channels` | true or false | All channels. |
| `include_bots` | true or false | All bots. |
| `exclude_muted` | true or false | Without those that are muted. |
| `exclude_read` | true or false | Without those that have nothing new. |
| `exclude_archived` | true or false | Without those in the archive. |
{: .fields }

**Answer of** [`getChatFolders`](../user-methods.md#folders-of-the-chat-list) (a list), [`createChatFolder`](../user-methods.md#folders-of-the-chat-list), [`editChatFolder`](../user-methods.md#folders-of-the-chat-list), [`addChatsToFolder`](../user-methods.md#folders-of-the-chat-list), [`removeChatsFromFolder`](../user-methods.md#folders-of-the-chat-list)

```json
{
  "folder_id": 2,
  "name": "Work",
  "is_shared": false,
  "pinned_chats": [],
  "included_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "excluded_chats": [],
  "include_contacts": false,
  "include_non_contacts": false,
  "include_groups": false,
  "include_channels": false,
  "include_bots": false,
  "exclude_muted": false,
  "exclude_read": false,
  "exclude_archived": false
}
```

## FoundChats

What a search for chats has found.

| Field | Type | Meaning |
|---|---|---|
| `my_chats` | list of [Chat](#chat) | Those this account already knows. |
| `chats` | list of [Chat](#chat) | All others that are public. |
{: .fields }

**Answer of** [`searchChats`](../user-methods.md#chats-history-and-members)

```json
{
  "my_chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}],
  "chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## SimilarChats

Channels with similar readers.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are. Without Telegram Premium not all are named. |
| `chats` | list of [Chat](#chat) | The channels. |
{: .fields }

**Answer of** [`getSimilarChats`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "chats": [{"id": -1001234567890, "type": "supergroup", "title": "Team"}]
}
```

## JoinedChat

What came out of joining.

| Field | Type | Meaning |
|---|---|---|
| `status` | text | `joined`, `requested` if an administrator has to agree first, or `bot_check` if a bot of the chat wants to see you first. |
| `chat`? | [Chat](#chat) | The chat, for `joined`. |
| `bot`? | [User](#user) | The bot, for `bot_check`. |
| `url`? | text | The address of its Mini App, for `bot_check`. Open it in a browser view. |
| `query_id`? | text | The number of this question, for `bot_check`. |
{: .fields }

**Answer of** [`joinChat`](../user-methods.md#chats-history-and-members)

```json
{
  "status": "joined",
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"}
}
```

## InviteLinkInfo

What is behind an invite link.

| Field | Type | Meaning |
|---|---|---|
| `is_member` | true or false | This account is in it already. |
| `chat`? | [Chat](#chat) | The chat, if this account can see it already. |
{: .fields }

**Only if this account cannot see it yet**

| Field | Type | Meaning |
|---|---|---|
| `title`? | text | Its name. |
| `type`? | text | `group`, `supergroup` or `channel`. |
| `member_count`? | number | How many members it has. |
| `description`? | text | Its description. |
| `creates_join_request`? | true or false | An administrator has to agree. |
{: .fields }

**Answer of** [`getInviteLinkInfo`](../user-methods.md#chats-history-and-members)

```json
{
  "is_member": false,
  "title": "Team",
  "type": "supergroup",
  "member_count": 128,
  "creates_join_request": false
}
```

## Peer

A person or chat with everything the [raw methods](../raw.md) need.

| Field | Type | Meaning |
|---|---|---|
| `chat` | [Chat](#chat) | Who it is. |
| `access_hash`? | text | The key to it, only good for this account. As text, because many languages cannot hold such a large number. See [Access hashes](../access-hashes.md) |
| `input_peer` | object | The same in the way raw methods take it. |
{: .fields }

**Answer of** [`resolvePeer`](../user-methods.md#people-and-messages)

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "access_hash": "7162534152436475869",
  "input_peer": {"_": "inputPeerChannel", "channel_id": 1234567890, "access_hash": 7162534152436475869}
}
```

## AvailableName

Whether a name for a bot is free.

| Field | Type | Meaning |
|---|---|---|
| `is_free` | true or false | Nobody has it. |
{: .fields }

**Answer of** [`checkBotUsername`](../bots.md#your-own-bots)

```json
{
  "is_free": false
}
```

## SendAsChat

Somebody in whose name this account can write in a chat.

| Field | Type | Meaning |
|---|---|---|
| `user`? | [User](#user) | This account itself. |
| `chat`? | [Chat](#chat) | A channel or the group. |
| `needs_premium` | true or false | Only with Telegram Premium. |
{: .fields }

**Answer of** [`getSendAsChats`](../user-methods.md#chat-list-and-settings-of-a-chat) (a list)

```json
{
  "chat": {"id": -1001234567890, "type": "supergroup", "title": "Team"},
  "needs_premium": false
}
```

## ImportedContacts

What came out of adding phone numbers.

| Field | Type | Meaning |
|---|---|---|
| `users` | list of [User](#user) | Who was found and is now in the contacts. |
| `not_found` | list of texts | Numbers without an account, or that cannot be found by number. |
| `try_later` | list of texts | Numbers Telegram wants to look at later. Send them again in a few hours. |
{: .fields }

**Answer of** [`importContacts`](../user-methods.md#chats-history-and-members)

```json
{
  "users": [{"id": 1234567, "is_bot": false, "first_name": "Anna"}],
  "not_found": ["15551234567"],
  "try_later": []
}
```

## BlockedUsers

A page of everybody this account has blocked.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `blocked` | list of [Blocked](#blocked) | This page. |
{: .fields }

**Answer of** [`getBlockedUsers`](../user-methods.md#chats-history-and-members)

```json
{
  "total_count": 128,
  "blocked": [{"date": 1798416000, "user": {"id": 1234567, "is_bot": false, "first_name": "Anna"}}]
}
```

## Blocked

Somebody this account has blocked.

| Field | Type | Meaning |
|---|---|---|
| `date` | number | When. |
| `user`? | [User](#user) | Who, if it is a person or a bot. |
| `chat`? | [Chat](#chat) | Who, if it is a channel or a group. |
{: .fields }

**Part of** [BlockedUsers](#blockedusers)

## UserProfilePhotos

The profile photos of somebody.

| Field | Type | Meaning |
|---|---|---|
| `total_count` | number | How many there are altogether. |
| `photos` | list of lists of [PhotoSize](media.md#photosize) | The photos, each in all its sizes. |
{: .fields }

**Answer of** [`getUserProfilePhotos`](../bot-methods.md#everything-else)

```json
{
  "total_count": 128,
  "photos": [[{"file_id": "AgACAgIAAxkB…", "file_unique_id": "AQADuL0xG8", "width": 1280, "height": 720}]]
}
```

