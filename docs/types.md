---
title: Types
description: "What the methods answer with: every type, every field, with examples"
has_toc: false
nav_order: 6.5
generated: true
---

# Types

What a method answers is one of these types, a list of them, or simply `true`, a number or a text: [the answers of all methods](#what-every-method-answers). Where `true` is written, `false` means that Telegram did nothing, for example since there was nothing to change. The updates are made of these types too. Where it can be, names and fields are those of the Bot API.

The same fields are there in every language:

| | The name of the sender |
|---|---|
| HTTP and JSON | `answer["result"]["from"]["first_name"]` |
| [Python](python.md) | `message.from_user.first_name`. Only `from` has another name there, because Python needs that word itself. What is missing is `None` |
| [JavaScript](javascript.md) | `message.from.first_name`. What is missing is `undefined` |

A date is a Unix time: the seconds since 1970.

## Messages and reactions

| Type | |
|---|---|
| [Message](types/messages.md#message) | A message in a chat. |
| [MessageEntity](types/messages.md#messageentity) | A part of a text that is more than plain text. |
| [MessageId](types/messages.md#messageid) | The number of a message that was copied or forwarded. |
| [Messages](types/messages.md#messages) | A page of messages, the newest first. |
| [Quote](types/messages.md#quote) | The part of a message that somebody quotes in an answer. |
| [ExternalReply](types/messages.md#externalreply) | The message somebody answers from another chat. |
| [Origin](types/messages.md#origin) | Where a forwarded or quoted message comes from. |
| [LinkPreviewOptions](types/messages.md#linkpreviewoptions) | How the preview of a link is shown. |
| [StoryLink](types/messages.md#storylink) | A story, only by its number. |
| [ReactionType](types/messages.md#reactiontype) | One reaction. |
| [ReactionCount](types/messages.md#reactioncount) | How many people have given the same reaction. |
| [GivenReactions](types/messages.md#givenreactions) | Who has reacted to a message. |
| [GivenReaction](types/messages.md#givenreaction) | A reaction and who has given it. |
| [MessageViewer](types/messages.md#messageviewer) | Somebody who has read a message. |
| [Translation](types/messages.md#translation) | A translated text. |
| [Transcription](types/messages.md#transcription) | The words of a voice or video message. |
| [AvailableReaction](types/messages.md#availablereaction) | An emoji that can be used as a reaction. |
| [AutoDeleteTimer](types/messages.md#autodeletetimer) | After how long messages of a chat are deleted. |
| [TopicChange](types/messages.md#topicchange) | What was set when a topic was opened or changed. |
| [VideoChatScheduled](types/messages.md#videochatscheduled) | A planned video chat. |
| [VideoChatEnded](types/messages.md#videochatended) | A video chat that is over. |
| [BoostAdded](types/messages.md#boostadded) | Somebody has boosted the group. |

## Buttons and bots

| Type | |
|---|---|
| [ReplyMarkup](types/buttons.md#replymarkup) | The buttons under a message. |
| [ReplyKeyboard](types/buttons.md#replykeyboard) | The keyboard of a bot. |
| [Button](types/buttons.md#button) | A button. |
| [ChosenChat](types/buttons.md#chosenchat) | Which chats can be chosen after a button was pressed. |
| [ButtonLink](types/buttons.md#buttonlink) | The address behind a button. |
| [ButtonText](types/buttons.md#buttontext) | The text a button copies. |
| [Clicked](types/buttons.md#clicked) | What happened after a button was pressed. |
| [InlineResults](types/buttons.md#inlineresults) | What a bot offers in inline mode. |
| [InlineResult](types/buttons.md#inlineresult) | One thing a bot offers in inline mode. |
| [WebAppUrl](types/buttons.md#webappurl) | The address of a web app. |

## Files and media

| Type | |
|---|---|
| [PhotoSize](types/media.md#photosize) | A photo in one size, or a small picture of another file. |
| [LivePhoto](types/media.md#livephoto) | A photo that moves. |
| [Video](types/media.md#video) | A video. |
| [Animation](types/media.md#animation) | A GIF or a video without sound. |
| [Audio](types/media.md#audio) | A piece of music. |
| [Document](types/media.md#document) | Any other file. |
| [Voice](types/media.md#voice) | A voice message. |
| [VideoNote](types/media.md#videonote) | A round video message. |
| [Sticker](types/media.md#sticker) | A sticker or a custom emoji. |
| [StickerSet](types/media.md#stickerset) | A set of stickers with everything in it. |
| [StickerSetInfo](types/media.md#stickersetinfo) | A set of stickers of this account. |
| [StickerSets](types/media.md#stickersets) | The sticker sets this account has made. |
| [FoundStickers](types/media.md#foundstickers) | What a search for stickers has found. |
| [StickerSetName](types/media.md#stickersetname) | A name for a sticker set that is still free. |
| [File](types/media.md#file) | A file that is ready for download. |
| [Location](types/media.md#location) | A place on the map. |
| [Venue](types/media.md#venue) | A place with name and address. |
| [Contact](types/media.md#contact) | A phone number that was sent. |
| [Dice](types/media.md#dice) | An emoji with a random value. |
| [Poll](types/media.md#poll) | A poll or a quiz. |
| [PollAnswer](types/media.md#pollanswer) | Who has voted for what in a poll that is not anonymous. |
| [PollOption](types/media.md#polloption) | One answer of a poll. |
| [Checklist](types/media.md#checklist) | A list of tasks. |
| [ChecklistTask](types/media.md#checklisttask) | One task of a list. |
| [PaidMediaInfo](types/media.md#paidmediainfo) | Photos and videos that cost Telegram Stars. |
| [PaidMedia](types/media.md#paidmedia) | One photo or video that costs Telegram Stars. |

## People and chats

| Type | |
|---|---|
| [User](types/chats.md#user) | A person or a bot. |
| [Chat](types/chats.md#chat) | A chat with a person, a group, a supergroup or a channel. |
| [ChatPhoto](types/chats.md#chatphoto) | The photo of a chat, in two sizes. |
| [Birthdate](types/chats.md#birthdate) | A birthday. |
| [ChatLocation](types/chats.md#chatlocation) | The place a group belongs to. |
| [GiftTypes](types/chats.md#gifttypes) | Which gifts somebody takes. |
| [ChatInfo](types/chats.md#chatinfo) | One line of the list of chats. |
| [Chats](types/chats.md#chats) | A page of the list of chats. |
| [ChatFolder](types/chats.md#chatfolder) | A folder of the list of chats. |
| [FoundChats](types/chats.md#foundchats) | What a search for chats has found. |
| [SimilarChats](types/chats.md#similarchats) | Channels with similar readers. |
| [JoinedChat](types/chats.md#joinedchat) | What came out of joining. |
| [InviteLinkInfo](types/chats.md#invitelinkinfo) | What is behind an invite link. |
| [Peer](types/chats.md#peer) | A person or chat with everything the raw methods need. |
| [AvailableName](types/chats.md#availablename) | Whether a name for a bot is free. |
| [SendAsChat](types/chats.md#sendaschat) | Somebody in whose name this account can write in a chat. |
| [ImportedContacts](types/chats.md#importedcontacts) | What came out of adding phone numbers. |
| [BlockedUsers](types/chats.md#blockedusers) | A page of everybody this account has blocked. |
| [Blocked](types/chats.md#blocked) | Somebody this account has blocked. |
| [UserProfilePhotos](types/chats.md#userprofilephotos) | The profile photos of somebody. |

## Managing chats

| Type | |
|---|---|
| [ChatMember](types/members.md#chatmember) | Somebody in a chat, and what they may do. |
| [ChatAdministratorRights](types/members.md#chatadministratorrights) | What an administrator may do. |
| [ChatPermissions](types/members.md#chatpermissions) | What members of a group may do. |
| [ChatMembers](types/members.md#chatmembers) | A page of the members of a chat. |
| [MissingUsers](types/members.md#missingusers) | Who could not be added. |
| [ChatInviteLink](types/members.md#chatinvitelink) | An invite link. |
| [ChatInviteLinks](types/members.md#chatinvitelinks) | The invite links of an administrator. |
| [InviteLinkMembers](types/members.md#invitelinkmembers) | Who has joined with an invite link. |
| [InviteLinkMember](types/members.md#invitelinkmember) | Somebody who has joined with an invite link. |
| [JoinRequests](types/members.md#joinrequests) | Who wants to join a chat. |
| [JoinRequest](types/members.md#joinrequest) | Somebody who wants to join a chat. |
| [ForumTopic](types/members.md#forumtopic) | A topic of a forum. |
| [ForumTopics](types/members.md#forumtopics) | A page of the topics of a forum. |
| [DirectMessagesTopic](types/members.md#directmessagestopic) | Somebody who writes to a channel. |
| [DirectMessagesTopics](types/members.md#directmessagestopics) | A page of everybody who writes to a channel. |
| [LinkOwner](types/members.md#linkowner) | An administrator who has made invite links. |
| [FolderLink](types/members.md#folderlink) | A link to a folder with chats. |
| [FolderLinkInfo](types/members.md#folderlinkinfo) | What is behind a link to a folder. |
| [ChatSettings](types/members.md#chatsettings) | What the app offers at the top of a chat with somebody new. |
| [ShareBackdrops](types/members.md#sharebackdrops) | Colours for the picture with which a chat is shared. |
| [ShareBackdrop](types/members.md#sharebackdrop) | The colours of one background. |
| [ChatEvents](types/members.md#chatevents) | What administrators and members have done, the newest first. |
| [ChatEvent](types/members.md#chatevent) | One thing somebody has done in a chat. |
| [UserChatBoosts](types/members.md#userchatboosts) | The boosts somebody has given to a chat. |
| [ChatBoost](types/members.md#chatboost) | One boost. |
| [ChatBoostSource](types/members.md#chatboostsource) | Where a boost comes from. |
| [BoostSlot](types/members.md#boostslot) | One of the boosts this account can give. |
| [ChatBoostStatus](types/members.md#chatbooststatus) | How far a chat has come with its boosts. |
| [StartedVideoChat](types/members.md#startedvideochat) | A video chat that was started or planned. |
| [VideoChatMembers](types/members.md#videochatmembers) | A page of everybody in a video chat. |
| [VideoChatMember](types/members.md#videochatmember) | Somebody in a video chat. |

## Stories

| Type | |
|---|---|
| [Story](types/stories.md#story) | A story. |
| [StoryLimit](types/stories.md#storylimit) | How many stories can still be posted. |
| [StealthMode](types/stories.md#stealthmode) | Stories can be watched without being seen. |
| [ChatStories](types/stories.md#chatstories) | The stories of a person or channel. |
| [ActiveStories](types/stories.md#activestories) | The stories of everybody this account follows. |
| [StoryViewers](types/stories.md#storyviewers) | Who has seen a story of this account. |
| [StoryViewer](types/stories.md#storyviewer) | Somebody who has seen, forwarded or reposted a story. |

## Your account

| Type | |
|---|---|
| [Session](types/account.md#session) | A device or program that is logged in to this account. |
| [Privacy](types/account.md#privacy) | Who may see something or do something. |
| [StarAmount](types/account.md#staramount) | An amount of Telegram Stars. |
| [GlobalPrivacy](types/account.md#globalprivacy) | What happens with messages of strangers, and more. |
| [PasswordState](types/account.md#passwordstate) | What is known about the password of this account. |
| [AccountLifetime](types/account.md#accountlifetime) | How long this account lives without being used. |
| [EmojiStatus](types/account.md#emojistatus) | An emoji behind the name. |
| [MyName](types/account.md#myname) | The name of this account. |
| [MyDescription](types/account.md#mydescription) | What the profile says. |
| [MyShortDescription](types/account.md#myshortdescription) | The same as MyDescription, under the other name the Bot API has for it. |
| [Limits](types/account.md#limits) | What this account may use here, and what it uses. |
| [LimitUse](types/account.md#limituse) | What an account uses now. |
| [ProxyState](types/account.md#proxystate) | How this account reaches Telegram. |
| [Proxy](types/account.md#proxy) | A proxy. |
| [ProxyCheck](types/account.md#proxycheck) | Whether a proxy works. |

## Messages of Telegram itself

| Type | |
|---|---|
| [InvitedUsers](types/service.md#invitedusers) | People were invited to a video chat. |
| [PhoneCall](types/service.md#phonecall) | A phone call. |
| [ChatBackground](types/service.md#chatbackground) | The background of a chat was changed. |
| [Background](types/service.md#background) | What a background looks like. |
| [BackgroundFill](types/service.md#backgroundfill) | Colours of a background. |
| [ChatTheme](types/service.md#chattheme) | The colours of a chat were changed. |
| [NewOwner](types/service.md#newowner) | A chat gets another owner. |
| [CommunityLink](types/service.md#communitylink) | A chat belongs to a community. |
| [Community](types/service.md#community) | Chats that belong together. |
| [ProximityAlert](types/service.md#proximityalert) | Somebody with a moving place has come near. |
| [ChecklistTasksDone](types/service.md#checklisttasksdone) | Tasks were ticked off or opened again. |
| [ChecklistTasksAdded](types/service.md#checklisttasksadded) | Tasks were added. |
| [PollOptionChange](types/service.md#polloptionchange) | An answer was added to a poll or removed. |
| [GameScore](types/service.md#gamescore) | Somebody has scored in a game. |
| [ProtectedContentChange](types/service.md#protectedcontentchange) | Forwarding in a private chat was allowed or forbidden. |
| [SuggestedPostInfo](types/service.md#suggestedpostinfo) | Price and date of a suggested post. |
| [SuggestedPostChange](types/service.md#suggestedpostchange) | Something has happened with a suggested post. |
| [PaidMessagePrice](types/service.md#paidmessageprice) | What a message in this chat costs. |
| [DirectMessagePrice](types/service.md#directmessageprice) | What a message to a channel costs. |
| [PaidMessagesRefunded](types/service.md#paidmessagesrefunded) | Stars for messages were given back. |
| [GiftedPremium](types/service.md#giftedpremium) | Telegram Premium as a gift. |
| [GiftedAmount](types/service.md#giftedamount) | Telegram Stars or TON as a gift. |
| [Giveaway](types/service.md#giveaway) | Prizes are given away. |
| [GiveawayWinners](types/service.md#giveawaywinners) | Who has won in a giveaway. |
| [GiveawayCompleted](types/service.md#giveawaycompleted) | A giveaway without public winners is over. |
| [GiveawayPrizeStars](types/service.md#giveawayprizestars) | Telegram Stars won in a giveaway. |
| [WebPage](types/service.md#webpage) | What the preview of a link shows. |
| [Game](types/service.md#game) | A game of a bot. |
| [Invoice](types/service.md#invoice) | A bill that can be paid. |
| [Widget](types/service.md#widget) | A small web page inside a message. |

## Bots

| Type | |
|---|---|
| [CallbackQuery](types/bots.md#callbackquery) | A button was pressed. |
| [InlineQuery](types/bots.md#inlinequery) | Somebody asks in inline mode. |
| [ChosenInlineResult](types/bots.md#choseninlineresult) | Somebody has sent a result of the inline mode. |
| [SuccessfulPayment](types/bots.md#successfulpayment) | A bill was paid. |
| [PreCheckoutQuery](types/bots.md#precheckoutquery) | Somebody wants to pay. |
| [ShippingQuery](types/bots.md#shippingquery) | Somebody has entered an address. |
| [OrderInfo](types/bots.md#orderinfo) | Name and address for a delivery. |
| [ShippingAddress](types/bots.md#shippingaddress) | An address. |
| [PurchasedPaidMedia](types/bots.md#purchasedpaidmedia) | Somebody has bought photos or videos of the bot. |
| [BotSubscription](types/bots.md#botsubscription) | A subscription of the bot has changed. |
| [BotCommand](types/bots.md#botcommand) | A command in the menu of a bot. |
| [MenuButton](types/bots.md#menubutton) | The button beside the text field. |
| [GameHighScore](types/bots.md#gamehighscore) | One line of the best players of a game. |
| [SentInlineMessage](types/bots.md#sentinlinemessage) | A message that was sent for somebody. |
| [PreparedInlineMessage](types/bots.md#preparedinlinemessage) | A message somebody can send from a web app. |
| [PreparedKeyboardButton](types/bots.md#preparedkeyboardbutton) | A button a web app can use. |
| [WebAppData](types/bots.md#webappdata) | What a web app has sent to the bot. |
| [WriteAccessAllowed](types/bots.md#writeaccessallowed) | A bot may write now. |
| [UsersShared](types/bots.md#usersshared) | People were chosen with a button. |
| [SharedUser](types/bots.md#shareduser) | Somebody who was chosen. |
| [ChatShared](types/bots.md#chatshared) | A chat was chosen with a button. |
| [ManagedBotCreated](types/bots.md#managedbotcreated) | A bot was made that this bot manages. |
| [ManagedBotUpdated](types/bots.md#managedbotupdated) | A bot this bot manages was made or changed. |
| [BotAccess](types/bots.md#botaccess) | Who can use a bot. |
| [StoppedGeneration](types/bots.md#stoppedgeneration) | Somebody does not want to see the rest of a message that is being written. |
| [WidgetQuery](types/bots.md#widgetquery) | A widget asks for data. |
| [WidgetAnswer](types/bots.md#widgetanswer) | What a bot has answered to a widget. |
| [PassportData](types/bots.md#passportdata) | Papers from Telegram Passport. |
| [PassportCredentials](types/bots.md#passportcredentials) | The keys for the papers. |
| [PassportElement](types/bots.md#passportelement) | One paper. |
| [PassportFile](types/bots.md#passportfile) | A page of a paper. |

## Business accounts

| Type | |
|---|---|
| [BusinessConnection](types/business.md#businessconnection) | A business account has connected a bot. |
| [BusinessRights](types/business.md#businessrights) | What a bot may do for a business account. |
| [DeletedBusinessMessages](types/business.md#deletedbusinessmessages) | Messages in a chat of a business account were deleted. |
| [ConnectedBot](types/business.md#connectedbot) | A bot that works for this account. |
| [BusinessChatLink](types/business.md#businesschatlink) | A link that opens a chat with this account and has a text ready. |
| [BusinessIntro](types/business.md#businessintro) | The greeting in an empty chat. |
| [BusinessLocation](types/business.md#businesslocation) | Where a business is. |
| [BusinessOpeningHours](types/business.md#businessopeninghours) | When a business is open. |
| [OpeningHours](types/business.md#openinghours) | One time a business is open. |

## Stars and gifts

| Type | |
|---|---|
| [Price](types/money.md#price) | What something costs. |
| [UserRating](types/money.md#userrating) | The rating of somebody, from Telegram Stars that were spent. |
| [PaymentForm](types/money.md#paymentform) | What has to be known to pay a bill. |
| [PricePart](types/money.md#pricepart) | One part of a price. |
| [SavedCard](types/money.md#savedcard) | A card that was saved. |
| [PaymentMethod](types/money.md#paymentmethod) | Another way to pay. |
| [PaidInvoice](types/money.md#paidinvoice) | What came out of paying a bill. |
| [StarSubscriptions](types/money.md#starsubscriptions) | What this account pays for again and again. |
| [StarSubscription](types/money.md#starsubscription) | Something this account pays for again and again. |
| [StarTransactions](types/money.md#startransactions) | What has come in and gone out. |
| [StarTransaction](types/money.md#startransaction) | Telegram Stars or TON that were paid. |
| [TransactionPartner](types/money.md#transactionpartner) | The other side of a payment. |
| [GiftCode](types/money.md#giftcode) | What a code for Telegram Premium is worth. |
| [Gift](types/money.md#gift) | A gift that can be sent. |
| [GiftBackground](types/money.md#giftbackground) | The colours behind a gift. |
| [AvailableGifts](types/money.md#availablegifts) | The gifts that can be sent. |
| [CanSendGift](types/money.md#cansendgift) | Whether this account can send a gift. |
| [UniqueGift](types/money.md#uniquegift) | A gift that exists only once. |
| [GiftAttribute](types/money.md#giftattribute) | Something that makes a gift special. |
| [GiftColors](types/money.md#giftcolors) | The colours of a background. |
| [UniqueGiftColors](types/money.md#uniquegiftcolors) | Colours a gift brings for the name. |
| [GiftDetails](types/money.md#giftdetails) | Who has given a gift to whom. |
| [ReceivedGift](types/money.md#receivedgift) | A gift somebody has got, as the message says it. |
| [ReceivedUniqueGift](types/money.md#receiveduniquegift) | A unique gift somebody has got, as the message says it. |
| [GiftPurchaseOffer](types/money.md#giftpurchaseoffer) | Somebody wants to buy a gift. |
| [OwnedGifts](types/money.md#ownedgifts) | Gifts of somebody. |
| [OwnedGift](types/money.md#ownedgift) | A gift that belongs to somebody. |
| [GiftCollection](types/money.md#giftcollection) | Gifts shown together in a profile. |
| [GiftVariants](types/money.md#giftvariants) | Everything a gift can become. |
| [GiftUpgradePreview](types/money.md#giftupgradepreview) | What an upgrade costs, and examples of what comes out. |
| [GiftUpgradePrice](types/money.md#giftupgradeprice) | The price of an upgrade from a certain time on. |
| [GiftValue](types/money.md#giftvalue) | What a unique gift is worth. |
| [GiftsOnSale](types/money.md#giftsonsale) | Unique gifts people want to sell. |
| [GiftAuction](types/money.md#giftauction) | An auction for gifts. |
| [GiftAuctionState](types/money.md#giftauctionstate) | How an auction stands. |
| [GiftAuctionRound](types/money.md#giftauctionround) | From this round on every round takes this long. |
| [GiftAuctionLevel](types/money.md#giftauctionlevel) | Which offer has which place. |
| [GiftAuctionBid](types/money.md#giftauctionbid) | What this account has offered. |
| [AcquiredGift](types/money.md#acquiredgift) | A gift that was won in an auction. |
| [GiftAuctionUpdate](types/money.md#giftauctionupdate) | Something has happened in an auction. |
| [GiftCraftFailed](types/money.md#giftcraftfailed) | A gift could not be made out of others. |

## The TON wallet

| Type | |
|---|---|
| [Wallet](types/wallet.md#wallet) | The wallet of this account. |
| [WalletAddress](types/wallet.md#walletaddress) | The wallet of somebody. |
| [TonAmount](types/wallet.md#tonamount) | An amount of TON. |
| [WalletTransactions](types/wallet.md#wallettransactions) | What has come in and gone out. |
| [WalletTransaction](types/wallet.md#wallettransaction) | Something that has come in or gone out. |
| [WalletPartner](types/wallet.md#walletpartner) | The other side of a transaction. |
| [Nft](types/wallet.md#nft) | Something that exists only once on the blockchain. |
| [NftAttribute](types/wallet.md#nftattribute) | Something that makes it special. |
| [NftGift](types/wallet.md#nftgift) | The gift it was. |
| [Nfts](types/wallet.md#nfts) | What the wallet has beside money. |
| [WalletCard](types/wallet.md#walletcard) | The wallet as it is shown in the profile. |
| [WalletSticker](types/wallet.md#walletsticker) | Something that is stuck on the card. |
| [StickerPosition](types/wallet.md#stickerposition) | Where something stands on a card. |
| [GaslessInfo](types/wallet.md#gaslessinfo) | Transfers for which Telegram pays the fee. |
| [SentWalletTransfer](types/wallet.md#sentwallettransfer) | A transfer that was sent. |
| [ProofChallenge](types/wallet.md#proofchallenge) | What has to be signed to show that a wallet is yours. |
| [StakingInfo](types/wallet.md#stakinginfo) | TON that are lent for interest. |
| [StakeMessage](types/wallet.md#stakemessage) | What has to be signed and sent to lend TON or to get them back. |
| [WalletUpdate](types/wallet.md#walletupdate) | Something has happened in the wallet. |
| [WalletTransfer](types/wallet.md#wallettransfer) | TON were sent, as the message says it. |
| [TonConnectRequest](types/wallet.md#tonconnectrequest) | A program asks the wallet for something. |

## Rich messages

| Type | |
|---|---|
| [RichMessage](types/rich.md#richmessage) | The content of a rich message. |
| [RichBlock](types/rich.md#richblock) | One part of a rich message. |
| [RichListItem](types/rich.md#richlistitem) | One line of a list. |
| [RichCell](types/rich.md#richcell) | One field of a table. |
| [RichCaption](types/rich.md#richcaption) | The words under media. |
| [RichText](types/rich.md#richtext) | Words that are more than plain text. |
| [RichButton](types/rich.md#richbutton) | A button inside the text. |
| [FormattedText](types/rich.md#formattedtext) | A text, and what is bold or a link in it. |

## Newsfeed and search

| Type | |
|---|---|
| [Newsfeed](types/feed.md#newsfeed) | A part of the newsfeed, the newest first. |
| [FeedPosition](types/feed.md#feedposition) | A place in the newsfeed. |
| [RecommendedNewsfeed](types/feed.md#recommendednewsfeed) | Posts Telegram recommends. |
| [FeedItem](types/feed.md#feeditem) | One recommendation. |
| [NewsfeedCategories](types/feed.md#newsfeedcategories) | What the recommendations can be about. |
| [NewsfeedCategory](types/feed.md#newsfeedcategory) | Something the recommendations can be about. |
| [SponsoredMessages](types/feed.md#sponsoredmessages) | Advertisements. |
| [SponsoredMessage](types/feed.md#sponsoredmessage) | An advertisement. |
| [SponsoredReport](types/feed.md#sponsoredreport) | What came out of reporting an advertisement. |
| [ReportOption](types/feed.md#reportoption) | One answer. |
| [MessageEffect](types/feed.md#messageeffect) | An animation that can be sent with a message. |
| [ProfileAudios](types/feed.md#profileaudios) | The music in a profile. |
| [ViewCount](types/feed.md#viewcount) | How often a post was seen. |

## Updates

| Type | |
|---|---|
| [Update](types/updates.md#update) | One update. |
| [RawUpdate](types/updates.md#rawupdate) | What Telegram has sent, unchanged. |
| [DeletedMessages](types/updates.md#deletedmessages) | Messages were deleted. |
| [DeletedScheduledMessages](types/updates.md#deletedscheduledmessages) | Planned messages were deleted or sent. |
| [Album](types/updates.md#album) | Photos or files that were sent together, once for all of them. |
| [MessageReaction](types/updates.md#messagereaction) | Somebody has reacted to a message of this account. |
| [MessageReactionCount](types/updates.md#messagereactioncount) | The reactions to a message have changed. |
| [MessageViews](types/updates.md#messageviews) | A post was seen or forwarded more often. |
| [MessagesRead](types/updates.md#messagesread) | Messages were read. |
| [PinnedMessages](types/updates.md#pinnedmessages) | Messages were pinned or unpinned. |
| [ChatAction](types/updates.md#chataction) | Somebody is doing something in a chat right now. |
| [ChatJoinRequest](types/updates.md#chatjoinrequest) | Somebody wants to join a chat. |
| [ChatUpdated](types/updates.md#chatupdated) | This account has joined or left a chat, or the chat has changed. |
| [DraftMessage](types/updates.md#draftmessage) | A draft was changed on another device. |
| [UserStatus](types/updates.md#userstatus) | Somebody came online or went offline. |
| [UserUpdated](types/updates.md#userupdated) | Somebody has changed the profile. |
| [UserBlocked](types/updates.md#userblocked) | This account has blocked or unblocked somebody. |
| [Call](types/updates.md#call) | A phone call. |
| [VideoChat](types/updates.md#videochat) | A video chat of a group or channel. |
| [NewLogin](types/updates.md#newlogin) | Somebody has logged in to this account. |
| [Connection](types/updates.md#connection) | The connection to Telegram was lost or is there again. |
| [ChatMemberUpdated](types/updates.md#chatmemberupdated) | Somebody has joined, left, was promoted or restricted. |
| [ChatBoostUpdated](types/updates.md#chatboostupdated) | A chat was boosted. |
| [ChatBoostRemoved](types/updates.md#chatboostremoved) | A boost has ended. |
| [WebhookInfo](types/updates.md#webhookinfo) | Where updates are sent to. |

## What every method answers

| Method | Answer |
|---|---|
| [`addChatMembers`](user-methods.md#chats-history-and-members) | [MissingUsers](types/members.md#missingusers) |
| [`addChatsToFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`addChecklistTasks`](user-methods.md#people-and-messages) | `true` |
| [`addContact`](user-methods.md#chats-history-and-members) | [User](types/chats.md#user) |
| [`addFavoriteSticker`](user-methods.md#stickers) | `true` |
| [`addGif`](user-methods.md#people-and-messages) | `true` |
| [`addPollOption`](user-methods.md#people-and-messages) | `true` |
| [`addProfileAudio`](user-methods.md#your-account) | `true` |
| [`addRecentSticker`](user-methods.md#stickers) | `true` |
| [`addStickerSet`](user-methods.md#stickers) | `true` |
| [`addStickerToSet`](user-methods.md#stickers) | `true` |
| [`answerCallbackQuery`](bots.md#answers-to-questions) | `true` |
| [`answerChatJoinRequestQuery`](bots.md#answers-to-questions) | `true` |
| [`answerChatProtectedContentRequest`](user-methods.md#people-and-messages) | `true` |
| [`answerGiftPurchaseOffer`](money.md#unique-gifts) | `true` |
| [`answerGuestQuery`](bots.md#answers-to-questions) | [SentInlineMessage](types/bots.md#sentinlinemessage) |
| [`answerInlineQuery`](bots.md#answers-to-questions) | `true` |
| [`answerPreCheckoutQuery`](bots.md#answers-to-questions) | `true` |
| [`answerShippingQuery`](bots.md#answers-to-questions) | `true` |
| [`answerWebAppQuery`](bots.md#answers-to-questions) | [SentInlineMessage](types/bots.md#sentinlinemessage) |
| [`answerWidgetQuery`](bots.md#widgets) | `true` |
| [`applyGiftCode`](money.md#stars-and-invoices) | `true` |
| [`approveAllChatJoinRequests`](user-methods.md#manage-a-chat) | `true` |
| [`approveChatJoinRequest`](bot-methods.md#everything-else) | `true` |
| [`approveSuggestedPost`](user-methods.md#people-and-messages) | `true` |
| [`archiveChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`archiveStickerSet`](user-methods.md#stickers) | `true` |
| [`banChatMember`](bot-methods.md#everything-else) | `true` |
| [`banChatSenderChat`](bot-methods.md#everything-else) | `true` |
| [`blockUser`](user-methods.md#chats-history-and-members) | `true` |
| [`boostChat`](user-methods.md#manage-a-chat) | list of [BoostSlot](types/members.md#boostslot) |
| [`buyGiftUpgrade`](money.md#unique-gifts) | `true` |
| [`buyResaleGift`](money.md#unique-gifts) | `true` |
| [`canSendGift`](money.md#gifts) | [CanSendGift](types/money.md#cansendgift) |
| [`checkBotUsername`](bots.md#your-own-bots) | [AvailableName](types/chats.md#availablename) |
| [`checkProxy`](proxies.md#methods) | list of [ProxyCheck](types/account.md#proxycheck) |
| [`checkUsername`](user-methods.md#people-and-messages) | true or false |
| [`claimTonConnectRequest`](money.md#programs-that-use-the-wallet) | `true` |
| [`clearRecentStickers`](user-methods.md#stickers) | `true` |
| [`clickButton`](user-methods.md#using-bots) | [Clicked](types/buttons.md#clicked) |
| [`clickSponsoredMessage`](user-methods.md#newsfeed-and-advertisements) | `true` |
| [`closeForumTopic`](bot-methods.md#everything-else) | `true` |
| [`closeGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`closeTonConnectSession`](money.md#programs-that-use-the-wallet) | `true` |
| [`composeText`](user-methods.md#people-and-messages) | [FormattedText](types/rich.md#formattedtext) |
| [`confirmMyRecoveryEmail`](user-methods.md#your-account) | `true` |
| [`confirmSession`](user-methods.md#your-account) | `true` |
| [`convertGiftToStars`](money.md#gifts) | `true` |
| [`copyMediaGroup`](user-methods.md#people-and-messages) | list of [MessageId](types/messages.md#messageid) |
| [`copyMessage`](bot-methods.md#everything-else) | [MessageId](types/messages.md#messageid) |
| [`copyMessages`](bot-methods.md#everything-else) | list of [MessageId](types/messages.md#messageid) |
| [`craftGift`](money.md#unique-gifts) | `true` |
| [`createBot`](bots.md#your-own-bots) | [User](types/chats.md#user) |
| [`createBusinessChatLink`](bots.md#business-accounts) | [BusinessChatLink](types/business.md#businesschatlink) |
| [`createChannel`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`createChatFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`createChatFolderInviteLink`](user-methods.md#folders-of-the-chat-list) | [FolderLink](types/members.md#folderlink) |
| [`createChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`createChatSubscriptionInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`createCryptoPurchase`](money.md#buy-crypto) | object |
| [`createForumTopic`](bot-methods.md#everything-else) | [ForumTopic](types/members.md#forumtopic) |
| [`createGiftCollection`](money.md#gifts) | [GiftCollection](types/money.md#giftcollection) |
| [`createGroup`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`createInvoiceLink`](bots.md#payments) | text |
| [`createNewStickerSet`](user-methods.md#stickers) | `true` |
| [`createSupergroup`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`createTonConnectSession`](money.md#programs-that-use-the-wallet) | object |
| [`createWallet`](money.md#the-ton-wallet) | [WalletAddress](types/wallet.md#walletaddress) |
| [`declineAllChatJoinRequests`](user-methods.md#manage-a-chat) | `true` |
| [`declineCall`](user-methods.md#your-account) | `true` |
| [`declineChatJoinRequest`](bot-methods.md#everything-else) | `true` |
| [`declineSuggestedPost`](user-methods.md#people-and-messages) | `true` |
| [`deleteAllMessageReactions`](bot-methods.md#everything-else) | `true` |
| [`deleteBusinessAccountGift`](bots.md#business-accounts) | `true` |
| [`deleteBusinessChatLink`](bots.md#business-accounts) | `true` |
| [`deleteBusinessMessages`](bots.md#business-accounts) | `true` |
| [`deleteChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`deleteChatFolder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`deleteChatFolderInviteLink`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`deleteChatHistory`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`deleteChatInviteLink`](user-methods.md#manage-a-chat) | `true` |
| [`deleteChatPhoto`](bot-methods.md#everything-else) | `true` |
| [`deleteChatStickerSet`](bot-methods.md#everything-else) | `true` |
| [`deleteContacts`](user-methods.md#chats-history-and-members) | `true` |
| [`deleteDirectMessagesTopicHistory`](user-methods.md#direct-messages-of-a-channel) | `true` |
| [`deleteEphemeralMessage`](bots.md#messages-only-one-person-sees) | `true` |
| [`deleteForumTopic`](bot-methods.md#everything-else) | `true` |
| [`deleteGift`](money.md#gifts) | `true` |
| [`deleteGiftCollection`](money.md#gifts) | `true` |
| [`deleteMessage`](bot-methods.md#everything-else) | `true` |
| [`deleteMessageReaction`](bot-methods.md#everything-else) | `true` |
| [`deleteMessages`](bot-methods.md#everything-else) | `true` |
| [`deleteMyCommands`](bots.md#commands-and-profile) | `true` |
| [`deletePollOption`](user-methods.md#people-and-messages) | `true` |
| [`deleteProfilePhotos`](user-methods.md#your-account) | `true` |
| [`deleteProxy`](proxies.md#methods) | `true` |
| [`deleteRevokedChatInviteLinks`](user-methods.md#manage-a-chat) | `true` |
| [`deleteScheduledMessages`](user-methods.md#later) | `true` |
| [`deleteStickerFromSet`](user-methods.md#stickers) | `true` |
| [`deleteStickerSet`](user-methods.md#stickers) | `true` |
| [`deleteStories`](user-methods.md#stories) | `true` |
| [`deleteStory`](user-methods.md#stories) | `true` |
| [`deleteUserHistory`](user-methods.md#manage-a-chat) | `true` |
| [`deleteWebhook`](bot-methods.md#sending-files-and-updates) | `true` |
| [`disableWalletBackup`](money.md#the-ton-wallet) | [Wallet](types/wallet.md#wallet) |
| [`dropGiftOriginalDetails`](money.md#unique-gifts) | `true` |
| [`editBusinessChatLink`](bots.md#business-accounts) | [BusinessChatLink](types/business.md#businesschatlink) |
| [`editChatFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`editChatFolderInviteLink`](user-methods.md#folders-of-the-chat-list) | [FolderLink](types/members.md#folderlink) |
| [`editChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`editChatSubscriptionInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`editEphemeralMessageCaption`](bots.md#messages-only-one-person-sees) | `true` |
| [`editEphemeralMessageMedia`](bots.md#messages-only-one-person-sees) | `true` |
| [`editEphemeralMessageReplyMarkup`](bots.md#messages-only-one-person-sees) | `true` |
| [`editEphemeralMessageText`](bots.md#messages-only-one-person-sees) | `true` |
| [`editForumTopic`](bot-methods.md#everything-else) | `true` |
| [`editGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`editGiftCollection`](money.md#gifts) | [GiftCollection](types/money.md#giftcollection) |
| [`editMessageCaption`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageChecklist`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageLiveLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageMedia`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageReplyMarkup`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageText`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageWidgetData`](bots.md#widgets) | `true` |
| [`editSharedWidgetData`](bots.md#widgets) | `true` |
| [`editStarSubscription`](money.md#stars-and-invoices) | `true` |
| [`editStory`](user-methods.md#stories) | [Story](types/stories.md#story) |
| [`editUserStarSubscription`](bots.md#payments) | `true` |
| [`enableWalletBackup`](money.md#the-ton-wallet) | [Wallet](types/wallet.md#wallet) |
| [`endVideoChat`](user-methods.md#manage-a-chat) | `true` |
| [`exportChatInviteLink`](bot-methods.md#everything-else) | text |
| [`exportSessionString`](bot-methods.md#sending-files-and-updates) | text |
| [`fixText`](user-methods.md#people-and-messages) | [FormattedText](types/rich.md#formattedtext) |
| [`forwardMediaGroup`](user-methods.md#people-and-messages) | list of [MessageId](types/messages.md#messageid) |
| [`forwardMessage`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`forwardMessages`](bot-methods.md#everything-else) | list of [MessageId](types/messages.md#messageid) |
| [`forwardStory`](user-methods.md#stories) | [Message](types/messages.md#message) |
| [`getAccountLifetime`](user-methods.md#your-account) | [AccountLifetime](types/account.md#accountlifetime) |
| [`getActiveGiftAuctions`](money.md#auctions) | list of [GiftAuction](types/money.md#giftauction) |
| [`getActiveStories`](user-methods.md#stories) | [ActiveStories](types/stories.md#activestories) |
| [`getAppConfig`](user-methods.md#your-account) | object |
| [`getAvailableEffects`](user-methods.md#people-and-messages) | list of [MessageEffect](types/feed.md#messageeffect) |
| [`getAvailableGifts`](money.md#gifts) | [AvailableGifts](types/money.md#availablegifts) |
| [`getAvailableReactions`](user-methods.md#people-and-messages) | list of [AvailableReaction](types/messages.md#availablereaction) |
| [`getBlockedUsers`](user-methods.md#chats-history-and-members) | [BlockedUsers](types/chats.md#blockedusers) |
| [`getBotProfileWidgetData`](bots.md#widgets) | object |
| [`getBotProfileWidgetQueryAnswer`](bots.md#widgets) | [WidgetAnswer](types/bots.md#widgetanswer) |
| [`getBusinessAccountGifts`](bots.md#business-accounts) | [OwnedGifts](types/money.md#ownedgifts) |
| [`getBusinessAccountStarBalance`](bots.md#business-accounts) | [StarAmount](types/account.md#staramount) |
| [`getBusinessChatLinks`](bots.md#business-accounts) | list of [BusinessChatLink](types/business.md#businesschatlink) |
| [`getBusinessConnection`](bots.md#business-accounts) | [BusinessConnection](types/business.md#businessconnection) |
| [`getBusinessConnections`](bots.md#business-accounts) | list of [ConnectedBot](types/business.md#connectedbot) |
| [`getChat`](bot-methods.md#everything-else) | [Chat](types/chats.md#chat) |
| [`getChatAdministrators`](bot-methods.md#everything-else) | list of [ChatMember](types/members.md#chatmember) |
| [`getChatAdministratorsWithInviteLinks`](user-methods.md#manage-a-chat) | list of [LinkOwner](types/members.md#linkowner) |
| [`getChatBoostStatus`](user-methods.md#manage-a-chat) | [ChatBoostStatus](types/members.md#chatbooststatus) |
| [`getChatEventLog`](user-methods.md#manage-a-chat) | [ChatEvents](types/members.md#chatevents) |
| [`getChatFolderInviteLinkInfo`](user-methods.md#folders-of-the-chat-list) | [FolderLinkInfo](types/members.md#folderlinkinfo) |
| [`getChatFolderInviteLinks`](user-methods.md#folders-of-the-chat-list) | list of [FolderLink](types/members.md#folderlink) |
| [`getChatFolderNewChats`](user-methods.md#folders-of-the-chat-list) | list of [Chat](types/chats.md#chat) |
| [`getChatFolders`](user-methods.md#folders-of-the-chat-list) | list of [ChatFolder](types/chats.md#chatfolder) |
| [`getChatGifts`](money.md#gifts) | [OwnedGifts](types/money.md#ownedgifts) |
| [`getChatHistory`](user-methods.md#chats-history-and-members) | [Messages](types/messages.md#messages) |
| [`getChatInviteLink`](user-methods.md#manage-a-chat) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`getChatInviteLinkMembers`](user-methods.md#manage-a-chat) | [InviteLinkMembers](types/members.md#invitelinkmembers) |
| [`getChatInviteLinks`](user-methods.md#chats-history-and-members) | [ChatInviteLinks](types/members.md#chatinvitelinks) |
| [`getChatJoinRequests`](user-methods.md#chats-history-and-members) | [JoinRequests](types/members.md#joinrequests) |
| [`getChatMember`](bot-methods.md#everything-else) | [ChatMember](types/members.md#chatmember) |
| [`getChatMemberCount`](bot-methods.md#everything-else) | number |
| [`getChatMembers`](user-methods.md#chats-history-and-members) | [ChatMembers](types/members.md#chatmembers) |
| [`getChatMenuButton`](bots.md#commands-and-profile) | [MenuButton](types/bots.md#menubutton) |
| [`getChatOnlineCount`](user-methods.md#manage-a-chat) | number |
| [`getChats`](user-methods.md#chats-history-and-members) | [Chats](types/chats.md#chats) |
| [`getChatSettings`](user-methods.md#chat-list-and-settings-of-a-chat) | [ChatSettings](types/members.md#chatsettings) |
| [`getChatShareThemeBackdrops`](user-methods.md#manage-a-chat) | [ShareBackdrops](types/members.md#sharebackdrops) |
| [`getChatsToLeaveWithFolder`](user-methods.md#folders-of-the-chat-list) | list of [Chat](types/chats.md#chat) |
| [`getChatStories`](user-methods.md#stories) | [ChatStories](types/stories.md#chatstories) |
| [`getCommonChats`](user-methods.md#chats-history-and-members) | list of [Chat](types/chats.md#chat) |
| [`getContacts`](user-methods.md#chats-history-and-members) | list of [User](types/chats.md#user) |
| [`getCryptoAvailability`](money.md#buy-crypto) | object |
| [`getCryptoBaseCurrencies`](money.md#buy-crypto) | list of texts |
| [`getCryptoLimits`](money.md#buy-crypto) | object |
| [`getCryptoProviders`](money.md#buy-crypto) | list of object |
| [`getCryptoQuote`](money.md#buy-crypto) | object |
| [`getCurrencyRates`](money.md#buy-crypto) | list of object |
| [`getCustomEmojiStickers`](bot-methods.md#everything-else) | list of [Sticker](types/media.md#sticker) |
| [`getDefaultEmojiStatuses`](user-methods.md#your-account) | list of [EmojiStatus](types/account.md#emojistatus) |
| [`getDirectMessagesTopicHistory`](user-methods.md#direct-messages-of-a-channel) | [Messages](types/messages.md#messages) |
| [`getDirectMessagesTopics`](user-methods.md#direct-messages-of-a-channel) | [DirectMessagesTopics](types/members.md#directmessagestopics) |
| [`getDirectMessagesTopicsById`](user-methods.md#direct-messages-of-a-channel) | [DirectMessagesTopics](types/members.md#directmessagestopics) |
| [`getDiscussionMessage`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`getFavoriteStickers`](user-methods.md#stickers) | list of [Sticker](types/media.md#sticker) |
| [`getFeaturedStickerSets`](user-methods.md#stickers) | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| [`getFile`](bot-methods.md#sending-files-and-updates) | [File](types/media.md#file) |
| [`getForumTopicIconStickers`](bot-methods.md#everything-else) | list of [Sticker](types/media.md#sticker) |
| [`getForumTopics`](user-methods.md#chats-history-and-members) | [ForumTopics](types/members.md#forumtopics) |
| [`getForumTopicsById`](user-methods.md#manage-a-chat) | list of [ForumTopic](types/members.md#forumtopic) |
| [`getGameHighScores`](bots.md#games) | list of [GameHighScore](types/bots.md#gamehighscore) |
| [`getGifs`](user-methods.md#people-and-messages) | list of [Animation](types/media.md#animation) |
| [`getGiftAuction`](money.md#auctions) | [GiftAuction](types/money.md#giftauction) |
| [`getGiftAuctionAcquiredGifts`](money.md#auctions) | list of [AcquiredGift](types/money.md#acquiredgift) |
| [`getGiftCodeInfo`](money.md#stars-and-invoices) | [GiftCode](types/money.md#giftcode) |
| [`getGiftCollections`](money.md#gifts) | list of [GiftCollection](types/money.md#giftcollection) |
| [`getGiftsForCrafting`](money.md#unique-gifts) | [OwnedGifts](types/money.md#ownedgifts) |
| [`getGiftUpgradePreview`](money.md#unique-gifts) | [GiftUpgradePreview](types/money.md#giftupgradepreview) |
| [`getGiftUpgradeVariants`](money.md#unique-gifts) | [GiftVariants](types/money.md#giftvariants) |
| [`getGlobalPrivacySettings`](user-methods.md#your-account) | [GlobalPrivacy](types/account.md#globalprivacy) |
| [`getInlineBotResults`](user-methods.md#using-bots) | [InlineResults](types/buttons.md#inlineresults) |
| [`getInviteLinkInfo`](user-methods.md#chats-history-and-members) | [InviteLinkInfo](types/chats.md#invitelinkinfo) |
| [`getLimits`](bot-methods.md#sending-files-and-updates) | [Limits](types/account.md#limits) |
| [`getManagedBotAccessSettings`](bots.md#your-own-bots) | [BotAccess](types/bots.md#botaccess) |
| [`getManagedBotToken`](bots.md#your-own-bots) | text |
| [`getMe`](bot-methods.md#sending-files-and-updates) | [User](types/chats.md#user) |
| [`getMediaGroup`](user-methods.md#people-and-messages) | list of [Message](types/messages.md#message) |
| [`getMessageByLink`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`getMessageLink`](user-methods.md#people-and-messages) | text |
| [`getMessageReactions`](user-methods.md#people-and-messages) | [GivenReactions](types/messages.md#givenreactions) |
| [`getMessages`](user-methods.md#chats-history-and-members) | list of [Message](types/messages.md#message) |
| [`getMessageViewers`](user-methods.md#people-and-messages) | list of [MessageViewer](types/messages.md#messageviewer) |
| [`getMyBoosts`](user-methods.md#manage-a-chat) | list of [BoostSlot](types/members.md#boostslot) |
| [`getMyBots`](bots.md#your-own-bots) | list of [User](types/chats.md#user) |
| [`getMyCommands`](bots.md#commands-and-profile) | list of [BotCommand](types/bots.md#botcommand) |
| [`getMyDefaultAdministratorRights`](bots.md#commands-and-profile) | [ChatAdministratorRights](types/members.md#chatadministratorrights) |
| [`getMyDescription`](bot-methods.md#everything-else) | [MyDescription](types/account.md#mydescription) |
| [`getMyGifts`](bots.md#business-accounts) | [OwnedGifts](types/money.md#ownedgifts) |
| [`getMyName`](bot-methods.md#everything-else) | [MyName](types/account.md#myname) |
| [`getMyPasswordState`](user-methods.md#your-account) | [PasswordState](types/account.md#passwordstate) |
| [`getMyPublicChats`](user-methods.md#chats-history-and-members) | list of [Chat](types/chats.md#chat) |
| [`getMySessions`](user-methods.md#your-account) | list of [Session](types/account.md#session) |
| [`getMyShortDescription`](bot-methods.md#everything-else) | [MyShortDescription](types/account.md#myshortdescription) |
| [`getMyStarBalance`](user-methods.md#your-account) | [StarAmount](types/account.md#staramount) |
| [`getMyStickerSets`](user-methods.md#stickers) | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| [`getMyTonBalance`](money.md#stars-and-invoices) | [TonAmount](types/wallet.md#tonamount) |
| [`getNewsfeed`](user-methods.md#newsfeed-and-advertisements) | [Newsfeed](types/feed.md#newsfeed) |
| [`getNewsfeedCategories`](user-methods.md#newsfeed-and-advertisements) | [NewsfeedCategories](types/feed.md#newsfeedcategories) |
| [`getNewsfeedSponsoredMessages`](user-methods.md#newsfeed-and-advertisements) | [SponsoredMessages](types/feed.md#sponsoredmessages) |
| [`getOwnedStickerSets`](user-methods.md#stickers) | [StickerSets](types/media.md#stickersets) |
| [`getPaymentForm`](money.md#stars-and-invoices) | [PaymentForm](types/money.md#paymentform) |
| [`getPostSearchLimits`](user-methods.md#chats-history-and-members) | object |
| [`getPrivacy`](user-methods.md#your-account) | [Privacy](types/account.md#privacy) |
| [`getProxy`](proxies.md#methods) | [ProxyState](types/account.md#proxystate) |
| [`getRecentStickers`](user-methods.md#stickers) | list of [Sticker](types/media.md#sticker) |
| [`getRecommendedNewsfeed`](user-methods.md#newsfeed-and-advertisements) | [RecommendedNewsfeed](types/feed.md#recommendednewsfeed) |
| [`getRichMessage`](rich.md#) | [Message](types/messages.md#message) |
| [`getScheduledMessages`](user-methods.md#later) | list of [Message](types/messages.md#message) |
| [`getSendAsChats`](user-methods.md#chat-list-and-settings-of-a-chat) | list of [SendAsChat](types/chats.md#sendaschat) |
| [`getSimilarChats`](user-methods.md#chats-history-and-members) | [SimilarChats](types/chats.md#similarchats) |
| [`getSponsoredMessages`](user-methods.md#newsfeed-and-advertisements) | [SponsoredMessages](types/feed.md#sponsoredmessages) |
| [`getStarSubscriptions`](money.md#stars-and-invoices) | [StarSubscriptions](types/money.md#starsubscriptions) |
| [`getStarTransactions`](money.md#stars-and-invoices) | [StarTransactions](types/money.md#startransactions) |
| [`getStickerSet`](bot-methods.md#everything-else) | [StickerSet](types/media.md#stickerset) |
| [`getStories`](user-methods.md#stories) | list of [Story](types/stories.md#story) |
| [`getStoryLimit`](user-methods.md#stories) | [StoryLimit](types/stories.md#storylimit) |
| [`getStoryViewers`](user-methods.md#stories) | [StoryViewers](types/stories.md#storyviewers) |
| [`getSuggestedStickerSetName`](user-methods.md#stickers) | [StickerSetName](types/media.md#stickersetname) |
| [`getSuitableDiscussionChats`](user-methods.md#manage-a-chat) | list of [Chat](types/chats.md#chat) |
| [`getTonConnectNextEventId`](money.md#programs-that-use-the-wallet) | object |
| [`getTonConnectRequests`](money.md#programs-that-use-the-wallet) | object |
| [`getTonConnectSessions`](money.md#programs-that-use-the-wallet) | list of object |
| [`getTonTransactions`](money.md#stars-and-invoices) | [StarTransactions](types/money.md#startransactions) |
| [`getTopChats`](user-methods.md#chats-history-and-members) | list of [Chat](types/chats.md#chat) |
| [`getUniqueGift`](money.md#unique-gifts) | [UniqueGift](types/money.md#uniquegift) |
| [`getUniqueGiftValue`](money.md#unique-gifts) | [GiftValue](types/money.md#giftvalue) |
| [`getUpdates`](bot-methods.md#sending-files-and-updates) | list of [Update](types/updates.md#update) |
| [`getUserChatBoosts`](bot-methods.md#everything-else) | [UserChatBoosts](types/members.md#userchatboosts) |
| [`getUserGifts`](money.md#gifts) | [OwnedGifts](types/money.md#ownedgifts) |
| [`getUserPersonalChatMessages`](user-methods.md#people-and-messages) | list of [Message](types/messages.md#message) |
| [`getUserProfileAudios`](user-methods.md#people-and-messages) | [ProfileAudios](types/feed.md#profileaudios) |
| [`getUserProfilePhotos`](bot-methods.md#everything-else) | [UserProfilePhotos](types/chats.md#userprofilephotos) |
| [`getUsers`](user-methods.md#people-and-messages) | list of [User](types/chats.md#user) |
| [`getVideoChatMembers`](user-methods.md#manage-a-chat) | [VideoChatMembers](types/members.md#videochatmembers) |
| [`getWallet`](money.md#the-ton-wallet) | [Wallet](types/wallet.md#wallet) |
| [`getWalletAddresses`](money.md#the-ton-wallet) | list of [WalletAddress](types/wallet.md#walletaddress) |
| [`getWalletBackupDcs`](money.md#the-ton-wallet) | list of object |
| [`getWalletGaslessInfo`](money.md#the-ton-wallet) | [GaslessInfo](types/wallet.md#gaslessinfo) |
| [`getWalletNfts`](money.md#the-ton-wallet) | [Nfts](types/wallet.md#nfts) |
| [`getWalletProofChallenge`](money.md#the-ton-wallet) | [ProofChallenge](types/wallet.md#proofchallenge) |
| [`getWalletStakingInfo`](money.md#the-ton-wallet) | [StakingInfo](types/wallet.md#stakinginfo) |
| [`getWalletTransactions`](money.md#the-ton-wallet) | [WalletTransactions](types/wallet.md#wallettransactions) |
| [`getWebAppUrl`](user-methods.md#using-bots) | [WebAppUrl](types/buttons.md#webappurl) |
| [`getWebhookInfo`](bot-methods.md#sending-files-and-updates) | [WebhookInfo](types/updates.md#webhookinfo) |
| [`getWidgetQueryAnswer`](bots.md#widgets) | [WidgetAnswer](types/bots.md#widgetanswer) |
| [`giftPremiumSubscription`](money.md#gifts) | `true` |
| [`hideChatStories`](user-methods.md#stories) | `true` |
| [`hideGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`hideGift`](money.md#gifts) | `true` |
| [`importContacts`](user-methods.md#chats-history-and-members) | [ImportedContacts](types/chats.md#importedcontacts) |
| [`inviteToVideoChat`](user-methods.md#manage-a-chat) | `true` |
| [`joinChat`](user-methods.md#chats-history-and-members) | [JoinedChat](types/chats.md#joinedchat) |
| [`joinChatFolder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`joinChatFolderNewChats`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`leaveChat`](bot-methods.md#everything-else) | `true` |
| [`leaveChatFolder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`logOut`](bot-methods.md#sending-files-and-updates) | `true` |
| [`markChatUnread`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`markChecklistTasks`](user-methods.md#people-and-messages) | `true` |
| [`markDirectMessagesTopicUnread`](user-methods.md#direct-messages-of-a-channel) | `true` |
| [`muteChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`pauseBusinessBot`](bots.md#business-accounts) | `true` |
| [`payInvoice`](money.md#stars-and-invoices) | [PaidInvoice](types/money.md#paidinvoice) |
| [`pinChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`pinChatMessage`](bot-methods.md#everything-else) | `true` |
| [`pinForumTopic`](user-methods.md#manage-a-chat) | `true` |
| [`pinStories`](user-methods.md#stories) | `true` |
| [`placeGiftAuctionBid`](money.md#auctions) | `true` |
| [`postStory`](bots.md#business-accounts) | [Story](types/stories.md#story) |
| [`promoteChatMember`](bot-methods.md#everything-else) | `true` |
| [`readBusinessMessage`](bots.md#business-accounts) | `true` |
| [`readChatHistory`](user-methods.md#chats-history-and-members) | `true` |
| [`readMentions`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`readNewsfeed`](user-methods.md#newsfeed-and-advertisements) | `true` |
| [`readReactions`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`readStories`](user-methods.md#stories) | `true` |
| [`reconnect`](proxies.md#methods) | `true` |
| [`refundStarPayment`](bots.md#payments) | `true` |
| [`registerTonConnectKey`](money.md#programs-that-use-the-wallet) | object |
| [`removeBusinessAccountProfilePhoto`](bots.md#business-accounts) | `true` |
| [`removeBusinessBotFromChat`](bots.md#business-accounts) | `true` |
| [`removeChatsFromFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`removeChatUsernames`](user-methods.md#manage-a-chat) | `true` |
| [`removeChatVerification`](bots.md#commands-and-profile) | `true` |
| [`removeFavoriteSticker`](user-methods.md#stickers) | `true` |
| [`removeGif`](user-methods.md#people-and-messages) | `true` |
| [`removeMyProfilePhoto`](bot-methods.md#everything-else) | `true` |
| [`removeProfileAudio`](user-methods.md#your-account) | `true` |
| [`removeRecentSticker`](user-methods.md#stickers) | `true` |
| [`removeStickerSet`](user-methods.md#stickers) | `true` |
| [`removeUserVerification`](bots.md#commands-and-profile) | `true` |
| [`reopenForumTopic`](bot-methods.md#everything-else) | `true` |
| [`reopenGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`replaceManagedBotToken`](bots.md#your-own-bots) | text |
| [`replaceStickerInSet`](user-methods.md#stickers) | `true` |
| [`replaceWallet`](money.md#the-ton-wallet) | [Wallet](types/wallet.md#wallet) |
| [`reportSponsoredMessage`](user-methods.md#newsfeed-and-advertisements) | [SponsoredReport](types/feed.md#sponsoredreport) |
| [`repostStory`](bots.md#business-accounts) | [Story](types/stories.md#story) |
| [`resolvePeer`](user-methods.md#people-and-messages) | [Peer](types/chats.md#peer) |
| [`restrictChatMember`](bot-methods.md#everything-else) | `true` |
| [`reuseStarSubscription`](money.md#stars-and-invoices) | `true` |
| [`revokeChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`saveDraft`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`savePreparedInlineMessage`](bots.md#answers-to-questions) | [PreparedInlineMessage](types/bots.md#preparedinlinemessage) |
| [`savePreparedKeyboardButton`](bots.md#answers-to-questions) | [PreparedKeyboardButton](types/bots.md#preparedkeyboardbutton) |
| [`searchChats`](user-methods.md#chats-history-and-members) | [FoundChats](types/chats.md#foundchats) |
| [`searchEmojiStickerSets`](user-methods.md#stickers) | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| [`searchMessages`](user-methods.md#chats-history-and-members) | [Messages](types/messages.md#messages) |
| [`searchPosts`](user-methods.md#chats-history-and-members) | [Messages](types/messages.md#messages) |
| [`searchResaleGifts`](money.md#unique-gifts) | [GiftsOnSale](types/money.md#giftsonsale) |
| [`searchStickers`](user-methods.md#stickers) | [FoundStickers](types/media.md#foundstickers) |
| [`searchStickerSets`](user-methods.md#stickers) | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| [`sendAnimation`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendAudio`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendCachedMedia`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`sendChatAction`](bot-methods.md#everything-else) | `true` |
| [`sendChatJoinRequestWebApp`](bots.md#answers-to-questions) | `true` |
| [`sendChecklist`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendContact`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendDice`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendDocument`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendGame`](bots.md#games) | [Message](types/messages.md#message) |
| [`sendGift`](money.md#gifts) | `true` |
| [`sendGiftPurchaseOffer`](money.md#unique-gifts) | `true` |
| [`sendInlineBotResult`](user-methods.md#using-bots) | [Message](types/messages.md#message) |
| [`sendInvoice`](bots.md#payments) | [Message](types/messages.md#message) |
| [`sendLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendMediaGroup`](bot-methods.md#sending-files-and-updates) | list of [Message](types/messages.md#message) |
| [`sendMessage`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendMessageDraft`](bots.md#messages-that-are-still-being-written) | `true` |
| [`sendPaidMedia`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendPaidReaction`](money.md#stars-and-invoices) | `true` |
| [`sendPhoto`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendPoll`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendRichMessage`](rich.md#) | [Message](types/messages.md#message) |
| [`sendRichMessageDraft`](bots.md#messages-that-are-still-being-written) | `true` |
| [`sendScheduledMessages`](user-methods.md#later) | list of [Message](types/messages.md#message) |
| [`sendScreenshotNotification`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`sendSharedWidget`](bots.md#widgets) | [Message](types/messages.md#message) |
| [`sendSticker`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendStory`](user-methods.md#stories) | [Story](types/stories.md#story) |
| [`sendVenue`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendVideo`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendVideoNote`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendVoice`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendWalletTransfer`](money.md#the-ton-wallet) | [SentWalletTransfer](types/wallet.md#sentwallettransfer) |
| [`sendWidget`](bots.md#widgets) | [Message](types/messages.md#message) |
| [`setAccountLifetime`](user-methods.md#your-account) | `true` |
| [`setBotProfileWidgetChatData`](bots.md#widgets) | `true` |
| [`setBotProfileWidgetData`](bots.md#widgets) | `true` |
| [`setBotSettings`](bots.md#your-own-bots) | [User](types/chats.md#user) |
| [`setBusinessAccountBio`](bots.md#business-accounts) | `true` |
| [`setBusinessAccountGiftSettings`](bots.md#business-accounts) | `true` |
| [`setBusinessAccountName`](bots.md#business-accounts) | `true` |
| [`setBusinessAccountProfilePhoto`](bots.md#business-accounts) | `true` |
| [`setBusinessAccountUsername`](bots.md#business-accounts) | `true` |
| [`setChatAccentColor`](user-methods.md#manage-a-chat) | `true` |
| [`setChatAdministratorCustomTitle`](bot-methods.md#everything-else) | `true` |
| [`setChatAvailableReactions`](user-methods.md#manage-a-chat) | `true` |
| [`setChatDescription`](bot-methods.md#everything-else) | `true` |
| [`setChatDirectMessages`](user-methods.md#direct-messages-of-a-channel) | `true` |
| [`setChatDiscussionGroup`](user-methods.md#manage-a-chat) | `true` |
| [`setChatEmojiStatus`](user-methods.md#manage-a-chat) | `true` |
| [`setChatFolderOrder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`setChatFolderTags`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`setChatForumTopics`](user-methods.md#manage-a-chat) | `true` |
| [`setChatGiftNotifications`](money.md#gifts) | `true` |
| [`setChatMainProfileTab`](user-methods.md#manage-a-chat) | `true` |
| [`setChatMemberTag`](bot-methods.md#everything-else) | `true` |
| [`setChatMenuButton`](bots.md#commands-and-profile) | `true` |
| [`setChatMessageAutoDeleteTime`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatNotificationSettings`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatOptions`](user-methods.md#manage-a-chat) | `true` |
| [`setChatPermissions`](bot-methods.md#everything-else) | `true` |
| [`setChatPhoto`](bot-methods.md#everything-else) | `true` |
| [`setChatProfileAccentColor`](user-methods.md#manage-a-chat) | `true` |
| [`setChatProtectedContent`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatStickerSet`](bot-methods.md#everything-else) | `true` |
| [`setChatTitle`](bot-methods.md#everything-else) | `true` |
| [`setChatUsername`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatUsernameActive`](user-methods.md#manage-a-chat) | `true` |
| [`setChatUsernamesOrder`](user-methods.md#manage-a-chat) | `true` |
| [`setContactNote`](user-methods.md#chats-history-and-members) | `true` |
| [`setCustomEmojiStickerSetThumbnail`](user-methods.md#stickers) | `true` |
| [`setGameScore`](bots.md#games) | [Message](types/messages.md#message) |
| [`setGiftCollectionOrder`](money.md#gifts) | `true` |
| [`setGiftResalePrice`](money.md#unique-gifts) | `true` |
| [`setGlobalPrivacySettings`](user-methods.md#your-account) | [GlobalPrivacy](types/account.md#globalprivacy) |
| [`setManagedBotAccessSettings`](bots.md#your-own-bots) | `true` |
| [`setMessageReaction`](bot-methods.md#everything-else) | `true` |
| [`setMyAccentColor`](user-methods.md#your-account) | `true` |
| [`setMyBirthday`](user-methods.md#your-account) | `true` |
| [`setMyCommands`](bots.md#commands-and-profile) | `true` |
| [`setMyDefaultAdministratorRights`](bots.md#commands-and-profile) | `true` |
| [`setMyDescription`](bot-methods.md#everything-else) | `true` |
| [`setMyEmojiStatus`](user-methods.md#your-account) | `true` |
| [`setMyMainProfileTab`](user-methods.md#your-account) | `true` |
| [`setMyName`](bot-methods.md#everything-else) | `true` |
| [`setMyPassword`](user-methods.md#your-account) | [PasswordState](types/account.md#passwordstate) |
| [`setMyPersonalChannel`](user-methods.md#your-account) | `true` |
| [`setMyProfileAccentColor`](user-methods.md#your-account) | `true` |
| [`setMyProfilePhoto`](bot-methods.md#everything-else) | `true` |
| [`setMyShortDescription`](bot-methods.md#everything-else) | `true` |
| [`setMyUsername`](user-methods.md#chats-history-and-members) | `true` |
| [`setMyUsernameActive`](user-methods.md#your-account) | `true` |
| [`setMyUsernamesOrder`](user-methods.md#your-account) | `true` |
| [`setNewsfeedCategories`](user-methods.md#newsfeed-and-advertisements) | `true` |
| [`setNewsfeedMessageInterest`](user-methods.md#newsfeed-and-advertisements) | `true` |
| [`setOnlineStatus`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setPassportDataErrors`](bots.md#commands-and-profile) | `true` |
| [`setPinnedGifts`](money.md#gifts) | `true` |
| [`setPrivacy`](user-methods.md#your-account) | [Privacy](types/account.md#privacy) |
| [`setProfileAudioPosition`](user-methods.md#your-account) | `true` |
| [`setProxy`](proxies.md#methods) | `true` |
| [`setSendAsChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setSessionLifetime`](user-methods.md#your-account) | `true` |
| [`setSlowMode`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setStickerEmojiList`](user-methods.md#stickers) | `true` |
| [`setStickerKeywords`](user-methods.md#stickers) | `true` |
| [`setStickerMaskPosition`](user-methods.md#stickers) | `true` |
| [`setStickerPositionInSet`](user-methods.md#stickers) | `true` |
| [`setStickerSetOrder`](user-methods.md#stickers) | `true` |
| [`setStickerSetThumbnail`](user-methods.md#stickers) | `true` |
| [`setStickerSetTitle`](user-methods.md#stickers) | `true` |
| [`setStoryReaction`](user-methods.md#stories) | `true` |
| [`setStoryStealthMode`](user-methods.md#stories) | [StealthMode](types/stories.md#stealthmode) |
| [`setUserEmojiStatus`](bots.md#commands-and-profile) | `true` |
| [`setVideoChatTitle`](user-methods.md#manage-a-chat) | `true` |
| [`setWalletCard`](money.md#the-ton-wallet) | [WalletCard](types/wallet.md#walletcard) |
| [`setWebhook`](bot-methods.md#sending-files-and-updates) | `true` |
| [`showChatStories`](user-methods.md#stories) | `true` |
| [`showGift`](money.md#gifts) | `true` |
| [`stakeWallet`](money.md#the-ton-wallet) | [StakeMessage](types/wallet.md#stakemessage) |
| [`startBot`](user-methods.md#using-bots) | [Message](types/messages.md#message) |
| [`startVideoChat`](user-methods.md#manage-a-chat) | [StartedVideoChat](types/members.md#startedvideochat) |
| [`stopMessageLiveLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`stopPoll`](bot-methods.md#everything-else) | [Poll](types/media.md#poll) |
| [`submitTonConnectResponse`](money.md#programs-that-use-the-wallet) | `true` |
| [`submitTonConnectResult`](money.md#programs-that-use-the-wallet) | `true` |
| [`suggestBirthday`](user-methods.md#chats-history-and-members) | `true` |
| [`summarizeMessage`](user-methods.md#people-and-messages) | [FormattedText](types/rich.md#formattedtext) |
| [`terminateOtherSessions`](user-methods.md#your-account) | `true` |
| [`terminateSession`](user-methods.md#your-account) | `true` |
| [`transcribeAudio`](user-methods.md#people-and-messages) | [Transcription](types/messages.md#transcription) |
| [`transferBusinessAccountStars`](bots.md#business-accounts) | `true` |
| [`transferChatOwnership`](user-methods.md#manage-a-chat) | `true` |
| [`transferGift`](money.md#unique-gifts) | `true` |
| [`translateText`](user-methods.md#people-and-messages) | [Translation](types/messages.md#translation) |
| [`unarchiveChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`unbanChatMember`](bot-methods.md#everything-else) | `true` |
| [`unbanChatSenderChat`](bot-methods.md#everything-else) | `true` |
| [`unblockUser`](user-methods.md#chats-history-and-members) | `true` |
| [`unhideGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`unmuteChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`unpinAllChatMessages`](bot-methods.md#everything-else) | `true` |
| [`unpinAllForumTopicMessages`](bot-methods.md#everything-else) | `true` |
| [`unpinAllGeneralForumTopicMessages`](bot-methods.md#everything-else) | `true` |
| [`unpinChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`unpinChatMessage`](bot-methods.md#everything-else) | `true` |
| [`unpinForumTopic`](user-methods.md#manage-a-chat) | `true` |
| [`unpinStories`](user-methods.md#stories) | `true` |
| [`unstakeWallet`](money.md#the-ton-wallet) | [StakeMessage](types/wallet.md#stakemessage) |
| [`upgradeGift`](money.md#unique-gifts) | `true` |
| [`uploadStickerFile`](user-methods.md#stickers) | [File](types/media.md#file) |
| [`verifyChat`](bots.md#commands-and-profile) | `true` |
| [`verifyUser`](bots.md#commands-and-profile) | `true` |
| [`viewMessages`](user-methods.md#people-and-messages) | list of [ViewCount](types/feed.md#viewcount) |
| [`viewSponsoredMessage`](user-methods.md#newsfeed-and-advertisements) | `true` |
| [`viewStories`](user-methods.md#stories) | `true` |
| [`votePoll`](user-methods.md#chats-history-and-members) | [Poll](types/media.md#poll) |

[Raw methods](raw.md) answer with Telegram's own types. They are explained there.
