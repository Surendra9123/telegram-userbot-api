---
title: Types
description: "What the methods answer with: every type, every field, with examples"
has_toc: false
nav_order: 6.5
generated: true
---

# Types

What a method answers is one of these types, a list of them, or simply `true`, a number or a text: [the answers of all methods](#what-every-method-answers). The updates are made of these types too. Where it can be, names and fields are those of the Bot API.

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
| [Message](types/messages.md#message) | A message in a chat |
| [MessageEntity](types/messages.md#messageentity) | A part of a text that is more than plain text |
| [MessageId](types/messages.md#messageid) | The number of a message that was copied or forwarded |
| [Messages](types/messages.md#messages) | A page of messages, the newest first |
| [Quote](types/messages.md#quote) | The part of a message that somebody quotes in an answer |
| [ExternalReply](types/messages.md#externalreply) | The message somebody answers from another chat |
| [Origin](types/messages.md#origin) | Where a forwarded or quoted message comes from |
| [LinkPreviewOptions](types/messages.md#linkpreviewoptions) | How the preview of a link is shown |
| [StoryLink](types/messages.md#storylink) | A story, only by its number |
| [ReactionType](types/messages.md#reactiontype) | One reaction |
| [ReactionCount](types/messages.md#reactioncount) | How many people have given the same reaction |
| [GivenReactions](types/messages.md#givenreactions) | Who has reacted to a message |
| [GivenReaction](types/messages.md#givenreaction) | A reaction and who has given it |
| [MessageViewer](types/messages.md#messageviewer) | Somebody who has read a message |
| [Translation](types/messages.md#translation) | A translated text |
| [Transcription](types/messages.md#transcription) | The words of a voice or video message |
| [AvailableReaction](types/messages.md#availablereaction) | An emoji that can be used as a reaction |
| [AutoDeleteTimer](types/messages.md#autodeletetimer) | After how long messages of a chat are deleted |
| [TopicChange](types/messages.md#topicchange) | What was set when a topic was opened or changed |
| [VideoChatScheduled](types/messages.md#videochatscheduled) | A planned video chat |
| [VideoChatEnded](types/messages.md#videochatended) | A video chat that is over |
| [BoostAdded](types/messages.md#boostadded) | Somebody has boosted the group |

## Buttons and bots

| Type | |
|---|---|
| [ReplyMarkup](types/buttons.md#replymarkup) | The buttons under a message |
| [ReplyKeyboard](types/buttons.md#replykeyboard) | The keyboard of a bot |
| [Button](types/buttons.md#button) | A button |
| [ButtonLink](types/buttons.md#buttonlink) | The address behind a button |
| [ButtonText](types/buttons.md#buttontext) | The text a button copies |
| [Clicked](types/buttons.md#clicked) | What happened after a button was pressed |
| [InlineResults](types/buttons.md#inlineresults) | What a bot offers in inline mode |
| [InlineResult](types/buttons.md#inlineresult) | One thing a bot offers in inline mode |
| [WebAppUrl](types/buttons.md#webappurl) | The address of a web app |

## Files and media

| Type | |
|---|---|
| [PhotoSize](types/media.md#photosize) | A photo in one size, or a small picture of another file |
| [Video](types/media.md#video) | A video |
| [Animation](types/media.md#animation) | A GIF or a video without sound |
| [Audio](types/media.md#audio) | A piece of music |
| [Document](types/media.md#document) | Any other file |
| [Voice](types/media.md#voice) | A voice message |
| [VideoNote](types/media.md#videonote) | A round video message |
| [Sticker](types/media.md#sticker) | A sticker or a custom emoji |
| [StickerSet](types/media.md#stickerset) | A set of stickers with everything in it |
| [StickerSetInfo](types/media.md#stickersetinfo) | A set of stickers of this account |
| [File](types/media.md#file) | A file that is ready for download |
| [Location](types/media.md#location) | A place on the map |
| [Venue](types/media.md#venue) | A place with name and address |
| [Contact](types/media.md#contact) | A phone number that was sent |
| [Dice](types/media.md#dice) | An emoji with a random value |
| [Poll](types/media.md#poll) | A poll or a quiz |
| [PollOption](types/media.md#polloption) | One answer of a poll |
| [Checklist](types/media.md#checklist) | A list of tasks |
| [ChecklistTask](types/media.md#checklisttask) | One task of a list |
| [PaidMediaInfo](types/media.md#paidmediainfo) | Photos and videos that cost Telegram Stars |
| [PaidMedia](types/media.md#paidmedia) | One photo or video that costs Telegram Stars |

## People and chats

| Type | |
|---|---|
| [User](types/chats.md#user) | A person or a bot |
| [Chat](types/chats.md#chat) | A chat with a person, a group, a supergroup or a channel |
| [ChatPhoto](types/chats.md#chatphoto) | The photo of a chat, in two sizes |
| [Birthdate](types/chats.md#birthdate) | A birthday |
| [ChatLocation](types/chats.md#chatlocation) | The place a group belongs to |
| [GiftTypes](types/chats.md#gifttypes) | Which gifts somebody takes |
| [ChatInfo](types/chats.md#chatinfo) | One line of the list of chats |
| [Chats](types/chats.md#chats) | A page of the list of chats |
| [ChatFolder](types/chats.md#chatfolder) | A folder of the list of chats |
| [FoundChats](types/chats.md#foundchats) | What a search for chats has found |
| [SimilarChats](types/chats.md#similarchats) | Channels with similar readers |
| [JoinedChat](types/chats.md#joinedchat) | What came out of joining |
| [InviteLinkInfo](types/chats.md#invitelinkinfo) | What is behind an invite link |
| [Peer](types/chats.md#peer) | A person or chat with everything the raw methods need |
| [SendAsChat](types/chats.md#sendaschat) | Somebody in whose name this account can write in a chat |
| [ImportedContacts](types/chats.md#importedcontacts) | What came out of adding phone numbers |
| [BlockedUsers](types/chats.md#blockedusers) | A page of everybody this account has blocked |
| [Blocked](types/chats.md#blocked) | Somebody this account has blocked |
| [UserProfilePhotos](types/chats.md#userprofilephotos) | The profile photos of somebody |

## Managing chats

| Type | |
|---|---|
| [ChatMember](types/members.md#chatmember) | Somebody in a chat, and what they may do |
| [ChatPermissions](types/members.md#chatpermissions) | What members of a group may do |
| [ChatMembers](types/members.md#chatmembers) | A page of the members of a chat |
| [MissingUsers](types/members.md#missingusers) | Who could not be added |
| [ChatInviteLink](types/members.md#chatinvitelink) | An invite link |
| [ChatInviteLinks](types/members.md#chatinvitelinks) | The invite links of an administrator |
| [InviteLinkMembers](types/members.md#invitelinkmembers) | Who has joined with an invite link |
| [InviteLinkMember](types/members.md#invitelinkmember) | Somebody who has joined with an invite link |
| [JoinRequests](types/members.md#joinrequests) | Who wants to join a chat |
| [JoinRequest](types/members.md#joinrequest) | Somebody who wants to join a chat |
| [ForumTopic](types/members.md#forumtopic) | A topic of a forum |
| [ForumTopics](types/members.md#forumtopics) | A page of the topics of a forum |
| [ChatEvents](types/members.md#chatevents) | What administrators and members have done, the newest first |
| [ChatEvent](types/members.md#chatevent) | One thing somebody has done in a chat |
| [UserChatBoosts](types/members.md#userchatboosts) | The boosts somebody has given to a chat |
| [ChatBoost](types/members.md#chatboost) | One boost |
| [ChatBoostSource](types/members.md#chatboostsource) | Where a boost comes from |
| [StartedVideoChat](types/members.md#startedvideochat) | A video chat that was started or planned |

## Stories

| Type | |
|---|---|
| [Story](types/stories.md#story) | A story |
| [ChatStories](types/stories.md#chatstories) | The stories of a person or channel |
| [ActiveStories](types/stories.md#activestories) | The stories of everybody this account follows |
| [StoryViewers](types/stories.md#storyviewers) | Who has seen a story of this account |
| [StoryViewer](types/stories.md#storyviewer) | Somebody who has seen, forwarded or reposted a story |

## Your account

| Type | |
|---|---|
| [Session](types/account.md#session) | A device or program that is logged in to this account |
| [Privacy](types/account.md#privacy) | Who may see something or do something |
| [StarAmount](types/account.md#staramount) | An amount of Telegram Stars |
| [MyName](types/account.md#myname) | The name of this account |
| [MyDescription](types/account.md#mydescription) | What the profile says |
| [MyShortDescription](types/account.md#myshortdescription) | The same as MyDescription, under the other name the Bot API has for it |
| [Limits](types/account.md#limits) | What this account may use here, and what it uses |
| [LimitUse](types/account.md#limituse) | What an account uses now |

## Updates

| Type | |
|---|---|
| [Update](types/updates.md#update) | One update |
| [DeletedMessages](types/updates.md#deletedmessages) | Messages were deleted |
| [Album](types/updates.md#album) | Photos or files that were sent together, once for all of them |
| [MessageReaction](types/updates.md#messagereaction) | Somebody has reacted to a message of this account |
| [MessageReactionCount](types/updates.md#messagereactioncount) | The reactions to a message have changed |
| [MessageViews](types/updates.md#messageviews) | A post was seen or forwarded more often |
| [MessagesRead](types/updates.md#messagesread) | Messages were read |
| [PinnedMessages](types/updates.md#pinnedmessages) | Messages were pinned or unpinned |
| [ChatAction](types/updates.md#chataction) | Somebody is doing something in a chat right now |
| [ChatJoinRequest](types/updates.md#chatjoinrequest) | Somebody wants to join a chat |
| [ChatUpdated](types/updates.md#chatupdated) | This account has joined or left a chat, or the chat has changed |
| [DraftMessage](types/updates.md#draftmessage) | A draft was changed on another device |
| [UserStatus](types/updates.md#userstatus) | Somebody came online or went offline |
| [UserUpdated](types/updates.md#userupdated) | Somebody has changed the profile |
| [UserBlocked](types/updates.md#userblocked) | This account has blocked or unblocked somebody |
| [Call](types/updates.md#call) | A phone call |
| [VideoChat](types/updates.md#videochat) | A video chat of a group or channel |
| [NewLogin](types/updates.md#newlogin) | Somebody has logged in to this account |
| [Connection](types/updates.md#connection) | The connection to Telegram was lost or is there again |
| [WebhookInfo](types/updates.md#webhookinfo) | Where updates are sent to |

## What every method answers

| Method | Answer |
|---|---|
| [`addChatMembers`](user-methods.md#chats-history-and-members) | [MissingUsers](types/members.md#missingusers) |
| [`addChatsToFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`addChecklistTasks`](user-methods.md#people-and-messages) | `true` |
| [`addContact`](user-methods.md#chats-history-and-members) | [User](types/chats.md#user) |
| [`addStickerSet`](user-methods.md#your-account) | `true` |
| [`approveAllChatJoinRequests`](user-methods.md#manage-a-chat) | `true` |
| [`approveChatJoinRequest`](bot-methods.md#everything-else) | `true` |
| [`archiveChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`banChatMember`](bot-methods.md#everything-else) | `true` |
| [`banChatSenderChat`](bot-methods.md#everything-else) | `true` |
| [`blockUser`](user-methods.md#chats-history-and-members) | `true` |
| [`checkUsername`](user-methods.md#people-and-messages) | true or false |
| [`clickButton`](user-methods.md#using-bots) | [Clicked](types/buttons.md#clicked) |
| [`closeForumTopic`](bot-methods.md#everything-else) | `true` |
| [`closeGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`confirmSession`](user-methods.md#your-account) | `true` |
| [`copyMediaGroup`](user-methods.md#people-and-messages) | list of [MessageId](types/messages.md#messageid) |
| [`copyMessage`](bot-methods.md#everything-else) | [MessageId](types/messages.md#messageid) |
| [`copyMessages`](bot-methods.md#everything-else) | list of [MessageId](types/messages.md#messageid) |
| [`createChannel`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`createChatFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`createChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`createChatSubscriptionInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`createForumTopic`](bot-methods.md#everything-else) | [ForumTopic](types/members.md#forumtopic) |
| [`createGroup`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`createSupergroup`](user-methods.md#chats-history-and-members) | [Chat](types/chats.md#chat) |
| [`declineAllChatJoinRequests`](user-methods.md#manage-a-chat) | `true` |
| [`declineCall`](user-methods.md#your-account) | `true` |
| [`declineChatJoinRequest`](bot-methods.md#everything-else) | `true` |
| [`deleteAllMessageReactions`](bot-methods.md#everything-else) | `true` |
| [`deleteChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`deleteChatFolder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`deleteChatHistory`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`deleteChatInviteLink`](user-methods.md#manage-a-chat) | `true` |
| [`deleteChatPhoto`](bot-methods.md#everything-else) | `true` |
| [`deleteChatStickerSet`](bot-methods.md#everything-else) | `true` |
| [`deleteContacts`](user-methods.md#chats-history-and-members) | `true` |
| [`deleteForumTopic`](bot-methods.md#everything-else) | `true` |
| [`deleteMessage`](bot-methods.md#everything-else) | `true` |
| [`deleteMessageReaction`](bot-methods.md#everything-else) | `true` |
| [`deleteMessages`](bot-methods.md#everything-else) | `true` |
| [`deleteScheduledMessages`](user-methods.md#later) | `true` |
| [`deleteStories`](user-methods.md#stories) | `true` |
| [`deleteUserHistory`](user-methods.md#manage-a-chat) | `true` |
| [`deleteWebhook`](bot-methods.md#sending-files-and-updates) | `true` |
| [`editChatFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`editChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`editChatSubscriptionInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`editForumTopic`](bot-methods.md#everything-else) | `true` |
| [`editGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`editMessageCaption`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageChecklist`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageLiveLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageMedia`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editMessageText`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`editStory`](user-methods.md#stories) | [Story](types/stories.md#story) |
| [`endVideoChat`](user-methods.md#manage-a-chat) | `true` |
| [`exportChatInviteLink`](bot-methods.md#everything-else) | text |
| [`forwardMediaGroup`](user-methods.md#people-and-messages) | list of [MessageId](types/messages.md#messageid) |
| [`forwardMessage`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`forwardMessages`](bot-methods.md#everything-else) | list of [MessageId](types/messages.md#messageid) |
| [`getActiveStories`](user-methods.md#stories) | [ActiveStories](types/stories.md#activestories) |
| [`getAvailableReactions`](user-methods.md#people-and-messages) | list of [AvailableReaction](types/messages.md#availablereaction) |
| [`getBlockedUsers`](user-methods.md#chats-history-and-members) | [BlockedUsers](types/chats.md#blockedusers) |
| [`getChat`](bot-methods.md#everything-else) | [Chat](types/chats.md#chat) |
| [`getChatAdministrators`](bot-methods.md#everything-else) | list of [ChatMember](types/members.md#chatmember) |
| [`getChatEventLog`](user-methods.md#manage-a-chat) | [ChatEvents](types/members.md#chatevents) |
| [`getChatFolders`](user-methods.md#folders-of-the-chat-list) | list of [ChatFolder](types/chats.md#chatfolder) |
| [`getChatHistory`](user-methods.md#chats-history-and-members) | [Messages](types/messages.md#messages) |
| [`getChatInviteLinkMembers`](user-methods.md#manage-a-chat) | [InviteLinkMembers](types/members.md#invitelinkmembers) |
| [`getChatInviteLinks`](user-methods.md#chats-history-and-members) | [ChatInviteLinks](types/members.md#chatinvitelinks) |
| [`getChatJoinRequests`](user-methods.md#chats-history-and-members) | [JoinRequests](types/members.md#joinrequests) |
| [`getChatMember`](bot-methods.md#everything-else) | [ChatMember](types/members.md#chatmember) |
| [`getChatMemberCount`](bot-methods.md#everything-else) | number |
| [`getChatMembers`](user-methods.md#chats-history-and-members) | [ChatMembers](types/members.md#chatmembers) |
| [`getChatOnlineCount`](user-methods.md#manage-a-chat) | number |
| [`getChats`](user-methods.md#chats-history-and-members) | [Chats](types/chats.md#chats) |
| [`getChatStories`](user-methods.md#stories) | [ChatStories](types/stories.md#chatstories) |
| [`getCommonChats`](user-methods.md#chats-history-and-members) | list of [Chat](types/chats.md#chat) |
| [`getContacts`](user-methods.md#chats-history-and-members) | list of [User](types/chats.md#user) |
| [`getCustomEmojiStickers`](bot-methods.md#everything-else) | list of [Sticker](types/media.md#sticker) |
| [`getDiscussionMessage`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`getFile`](bot-methods.md#sending-files-and-updates) | [File](types/media.md#file) |
| [`getForumTopicIconStickers`](bot-methods.md#everything-else) | list of [Sticker](types/media.md#sticker) |
| [`getForumTopics`](user-methods.md#chats-history-and-members) | [ForumTopics](types/members.md#forumtopics) |
| [`getInlineBotResults`](user-methods.md#using-bots) | [InlineResults](types/buttons.md#inlineresults) |
| [`getInviteLinkInfo`](user-methods.md#chats-history-and-members) | [InviteLinkInfo](types/chats.md#invitelinkinfo) |
| [`getLimits`](bot-methods.md#sending-files-and-updates) | [Limits](types/account.md#limits) |
| [`getMe`](bot-methods.md#sending-files-and-updates) | [User](types/chats.md#user) |
| [`getMediaGroup`](user-methods.md#people-and-messages) | list of [Message](types/messages.md#message) |
| [`getMessageByLink`](user-methods.md#people-and-messages) | [Message](types/messages.md#message) |
| [`getMessageLink`](user-methods.md#people-and-messages) | text |
| [`getMessageReactions`](user-methods.md#people-and-messages) | [GivenReactions](types/messages.md#givenreactions) |
| [`getMessages`](user-methods.md#chats-history-and-members) | list of [Message](types/messages.md#message) |
| [`getMessageViewers`](user-methods.md#people-and-messages) | list of [MessageViewer](types/messages.md#messageviewer) |
| [`getMyDescription`](bot-methods.md#everything-else) | [MyDescription](types/account.md#mydescription) |
| [`getMyName`](bot-methods.md#everything-else) | [MyName](types/account.md#myname) |
| [`getMySessions`](user-methods.md#your-account) | list of [Session](types/account.md#session) |
| [`getMyShortDescription`](bot-methods.md#everything-else) | [MyShortDescription](types/account.md#myshortdescription) |
| [`getMyStarBalance`](user-methods.md#your-account) | [StarAmount](types/account.md#staramount) |
| [`getMyStickerSets`](user-methods.md#your-account) | list of [StickerSetInfo](types/media.md#stickersetinfo) |
| [`getPrivacy`](user-methods.md#your-account) | [Privacy](types/account.md#privacy) |
| [`getScheduledMessages`](user-methods.md#later) | list of [Message](types/messages.md#message) |
| [`getSendAsChats`](user-methods.md#chat-list-and-settings-of-a-chat) | list of [SendAsChat](types/chats.md#sendaschat) |
| [`getSimilarChats`](user-methods.md#chats-history-and-members) | [SimilarChats](types/chats.md#similarchats) |
| [`getStickerSet`](bot-methods.md#everything-else) | [StickerSet](types/media.md#stickerset) |
| [`getStories`](user-methods.md#stories) | list of [Story](types/stories.md#story) |
| [`getStoryViewers`](user-methods.md#stories) | [StoryViewers](types/stories.md#storyviewers) |
| [`getTopChats`](user-methods.md#chats-history-and-members) | list of [Chat](types/chats.md#chat) |
| [`getUpdates`](bot-methods.md#sending-files-and-updates) | list of [Update](types/updates.md#update) |
| [`getUserChatBoosts`](bot-methods.md#everything-else) | [UserChatBoosts](types/members.md#userchatboosts) |
| [`getUserProfilePhotos`](bot-methods.md#everything-else) | [UserProfilePhotos](types/chats.md#userprofilephotos) |
| [`getUsers`](user-methods.md#people-and-messages) | list of [User](types/chats.md#user) |
| [`getWebAppUrl`](user-methods.md#using-bots) | [WebAppUrl](types/buttons.md#webappurl) |
| [`getWebhookInfo`](bot-methods.md#sending-files-and-updates) | [WebhookInfo](types/updates.md#webhookinfo) |
| [`hideGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`importContacts`](user-methods.md#chats-history-and-members) | [ImportedContacts](types/chats.md#importedcontacts) |
| [`inviteToVideoChat`](user-methods.md#manage-a-chat) | `true` |
| [`joinChat`](user-methods.md#chats-history-and-members) | [JoinedChat](types/chats.md#joinedchat) |
| [`leaveChat`](bot-methods.md#everything-else) | `true` |
| [`logOut`](bot-methods.md#sending-files-and-updates) | `true` |
| [`markChatUnread`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`markChecklistTasks`](user-methods.md#people-and-messages) | `true` |
| [`muteChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`pinChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`pinChatMessage`](bot-methods.md#everything-else) | `true` |
| [`pinStories`](user-methods.md#stories) | `true` |
| [`promoteChatMember`](bot-methods.md#everything-else) | `true` |
| [`readChatHistory`](user-methods.md#chats-history-and-members) | `true` |
| [`readMentions`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`readReactions`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`readStories`](user-methods.md#stories) | `true` |
| [`removeChatsFromFolder`](user-methods.md#folders-of-the-chat-list) | [ChatFolder](types/chats.md#chatfolder) |
| [`removeMyProfilePhoto`](bot-methods.md#everything-else) | `true` |
| [`removeStickerSet`](user-methods.md#your-account) | `true` |
| [`reopenForumTopic`](bot-methods.md#everything-else) | `true` |
| [`reopenGeneralForumTopic`](bot-methods.md#everything-else) | `true` |
| [`resolvePeer`](user-methods.md#people-and-messages) | [Peer](types/chats.md#peer) |
| [`restrictChatMember`](bot-methods.md#everything-else) | `true` |
| [`revokeChatInviteLink`](bot-methods.md#everything-else) | [ChatInviteLink](types/members.md#chatinvitelink) |
| [`saveDraft`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`searchChats`](user-methods.md#chats-history-and-members) | [FoundChats](types/chats.md#foundchats) |
| [`searchMessages`](user-methods.md#chats-history-and-members) | [Messages](types/messages.md#messages) |
| [`sendAnimation`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendAudio`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendChatAction`](bot-methods.md#everything-else) | `true` |
| [`sendChecklist`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendContact`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendDice`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendDocument`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendInlineBotResult`](user-methods.md#using-bots) | [Message](types/messages.md#message) |
| [`sendLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendMediaGroup`](bot-methods.md#sending-files-and-updates) | list of [Message](types/messages.md#message) |
| [`sendMessage`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendPaidMedia`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendPhoto`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendPoll`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendScheduledMessages`](user-methods.md#later) | list of [Message](types/messages.md#message) |
| [`sendSticker`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendStory`](user-methods.md#stories) | [Story](types/stories.md#story) |
| [`sendVenue`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`sendVideo`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendVideoNote`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`sendVoice`](bot-methods.md#sending-files-and-updates) | [Message](types/messages.md#message) |
| [`setChatAdministratorCustomTitle`](bot-methods.md#everything-else) | `true` |
| [`setChatAvailableReactions`](user-methods.md#manage-a-chat) | `true` |
| [`setChatDescription`](bot-methods.md#everything-else) | `true` |
| [`setChatDiscussionGroup`](user-methods.md#manage-a-chat) | `true` |
| [`setChatFolderOrder`](user-methods.md#folders-of-the-chat-list) | `true` |
| [`setChatMemberTag`](bot-methods.md#everything-else) | `true` |
| [`setChatMessageAutoDeleteTime`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatOptions`](user-methods.md#manage-a-chat) | `true` |
| [`setChatPermissions`](bot-methods.md#everything-else) | `true` |
| [`setChatPhoto`](bot-methods.md#everything-else) | `true` |
| [`setChatProtectedContent`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setChatStickerSet`](bot-methods.md#everything-else) | `true` |
| [`setChatTitle`](bot-methods.md#everything-else) | `true` |
| [`setChatUsername`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setMessageReaction`](bot-methods.md#everything-else) | `true` |
| [`setMyBirthday`](user-methods.md#your-account) | `true` |
| [`setMyDescription`](bot-methods.md#everything-else) | `true` |
| [`setMyEmojiStatus`](user-methods.md#your-account) | `true` |
| [`setMyName`](bot-methods.md#everything-else) | `true` |
| [`setMyPersonalChannel`](user-methods.md#your-account) | `true` |
| [`setMyProfilePhoto`](bot-methods.md#everything-else) | `true` |
| [`setMyShortDescription`](bot-methods.md#everything-else) | `true` |
| [`setMyUsername`](user-methods.md#chats-history-and-members) | `true` |
| [`setOnlineStatus`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setPrivacy`](user-methods.md#your-account) | [Privacy](types/account.md#privacy) |
| [`setSendAsChat`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setSlowMode`](user-methods.md#chat-list-and-settings-of-a-chat) | `true` |
| [`setStoryReaction`](user-methods.md#stories) | `true` |
| [`setVideoChatTitle`](user-methods.md#manage-a-chat) | `true` |
| [`setWebhook`](bot-methods.md#sending-files-and-updates) | `true` |
| [`startBot`](user-methods.md#using-bots) | [Message](types/messages.md#message) |
| [`startVideoChat`](user-methods.md#manage-a-chat) | [StartedVideoChat](types/members.md#startedvideochat) |
| [`stopMessageLiveLocation`](bot-methods.md#everything-else) | [Message](types/messages.md#message) |
| [`stopPoll`](bot-methods.md#everything-else) | [Poll](types/media.md#poll) |
| [`terminateOtherSessions`](user-methods.md#your-account) | `true` |
| [`terminateSession`](user-methods.md#your-account) | `true` |
| [`transcribeAudio`](user-methods.md#people-and-messages) | [Transcription](types/messages.md#transcription) |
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
| [`unpinStories`](user-methods.md#stories) | `true` |
| [`votePoll`](user-methods.md#chats-history-and-members) | [Poll](types/media.md#poll) |

[Raw methods](raw.md) answer with Telegram's own types. They are explained there.
