// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod calls;
pub mod events;
pub mod find;
pub mod folders;
pub mod info;
pub mod invites;
pub mod list;
pub mod members;
pub mod settings;
pub mod topics;

use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::telegram::CHANNEL_BASE;
use crate::methods::account::{password, profile};
use crate::methods::params::Params;
use crate::methods::table::{self, chat, done, listed, picked, put_yes, Row};
use crate::shapes::{self, gift};
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getchatinvitelink", "messages.getExportedChatInvite", "chat_id>peer:chat invite_link>link:text", |me, a| invites::shown(&a["invite"], &me.peers.borrow())),
    Row("getchatadministratorswithinvitelinks", "messages.getAdminsWithInvites", "chat_id>peer:chat", link_owners),
    Row("deleterevokedchatinvitelinks", "messages.deleteRevokedExportedChatInvites", "chat_id>peer:chat ?user_id>admin_id:user=\"me\"", done),
    Row("getchatfolderinvitelinks", "chatlists.getExportedInvites", "folder_id>chatlist:folder", |me, a| listed(&a["invites"], |l| folder_link(me, l))),
    Row("createchatfolderinvitelink", "chatlists.exportChatlistInvite", "folder_id>chatlist:folder ?name>title:text=\"\" chat_ids>peers:chats", |me, a| folder_link(me, &a["invite"])),
    Row("editchatfolderinvitelink", "chatlists.editExportedInvite", "folder_id>chatlist:folder invite_link>slug:slug ?name>title:text ?chat_ids>peers:chats", folder_link),
    Row("deletechatfolderinvitelink", "chatlists.deleteExportedInvite", "folder_id>chatlist:folder invite_link>slug:slug", done),
    Row("getchatfolderinvitelinkinfo", "chatlists.checkChatlistInvite", "invite_link>slug:slug", folder_info),
    Row("joinchatfolder", "chatlists.joinChatlistInvite", "invite_link>slug:slug chat_ids>peers:chats", done),
    Row("getchatfoldernewchats", "chatlists.getChatlistUpdates", "folder_id>chatlist:folder", |me, a| listed(&a["missing_peers"], |p| chat(me, p))),
    Row("joinchatfoldernewchats", "chatlists.joinChatlistUpdates", "folder_id>chatlist:folder chat_ids>peers:chats", done),
    Row("getchatstoleavewithfolder", "chatlists.getLeaveChatlistSuggestions", "folder_id>chatlist:folder", |me, a| listed(a, |p| chat(me, p))),
    Row("leavechatfolder", "chatlists.leaveChatlist", "folder_id>chatlist:folder ?chat_ids>peers:chats=[]", done),
    Row("setchatfoldertags", "messages.toggleDialogFilterTags", "are_tags_enabled>enabled:flag", done),
    Row("getchatsettings", "messages.getPeerSettings", "chat_id>peer:chat", |me, a| settings_shown(me, &a["settings"])),
    Row("getchatsharethemebackdrops", "messages.getShareThemeBackdrops", "hash==0", backdrops),
    Row("getmypublicchats", "channels.getAdminedPublicChannels", "?for_personal_channel>for_personal:flag", some_chats),
    Row("getsuitablediscussionchats", "channels.getGroupsForDiscussion", "", some_chats),
    Row("getdirectmessagestopics", "messages.getSavedDialogs", "?exclude_pinned:flag chat_id>parent_peer:chat ?offset_date:int=0 ?offset_message_id>offset_id:int=0 ?offset_topic_id>offset_peer:chat={\"_\":\"inputPeerEmpty\"} ?limit:int=100 hash==0", direct_topics),
    Row("getdirectmessagestopicsbyid", "messages.getSavedDialogsByID", "chat_id>parent_peer:chat topic_ids>ids:chats", direct_topics),
    Row("markdirectmessagestopicunread", "messages.markDialogUnread", "?is_unread>unread:flag=true chat_id>parent_peer:chat topic_id>peer:dialog", done),
    Row("getforumtopicsbyid", "messages.getForumTopicsByID", "chat_id>peer:chat message_thread_ids>topics:ints", |_, a| topics::shown(a)),
    Row("pinforumtopic", "messages.updatePinnedForumTopic", "chat_id>peer:chat message_thread_id>topic_id:int pinned==true", done),
    Row("unpinforumtopic", "messages.updatePinnedForumTopic", "chat_id>peer:chat message_thread_id>topic_id:int pinned==false", done),
    Row("setchatdirectmessages", "channels.updatePaidMessagesPrice", "chat_id>channel:chat ?is_enabled>broadcast_messages_allowed:flag ?paid_message_star_count>send_paid_messages_stars:int=0", done),
    Row("setchatforumtopics", "channels.toggleForum", "chat_id>channel:chat ?is_forum>enabled:flag=false ?has_topic_tabs>tabs:flag=false ?has_topic_sidebar>sidebar:flag=false", done),
    Row("answerchatprotectedcontentrequest", "messages.toggleNoForwards", "chat_id>peer:chat message_id>request_msg_id:int approve>enabled:not", done),
    Row("setchatemojistatus", "channels.updateEmojiStatus", "chat_id>channel:chat ?emoji_status_custom_emoji_id>emoji_status:status={\"_\":\"emojiStatusEmpty\"}", done),
    Row("setchatusernamesorder", "channels.reorderUsernames", "chat_id>channel:chat usernames>order:texts", done),
    Row("setchatusernameactive", "channels.toggleUsername", "chat_id>channel:chat username:text ?is_active>active:flag=true", done),
    Row("removechatusernames", "channels.deactivateAllUsernames", "chat_id>channel:chat", done),
    Row("setchatmainprofiletab", "channels.setMainProfileTab", "chat_id>channel:chat main_profile_tab>tab:tab", done),
    Row("getmyboosts", "premium.getMyBoosts", "", boosts),
    Row("boostchat", "premium.applyBoost", "?slots:ints chat_id>peer:chat", boosts),
    Row("getchatbooststatus", "premium.getBoostsStatus", "chat_id>peer:chat", boost_status),
];

fn some_chats(me: &Rc<Account>, answer: &Value) -> Value {
    let of = |c: &Value| Some(if c["_"] == "channel" || c["_"] == "channelForbidden" { -CHANNEL_BASE - c["id"].as_i64()? } else { -c["id"].as_i64()? });
    answer["chats"].as_array().into_iter().flatten().filter_map(of).map(|id| me.peers.borrow().chat(id)).collect()
}

fn link_owners(me: &Rc<Account>, answer: &Value) -> Value {
    let peers = me.peers.borrow();
    listed(&answer["admins"], |a| json!({ "user": peers.user(a["admin_id"].as_i64().unwrap_or(0)), "invite_link_count": a["invites_count"], "revoked_invite_link_count": a["revoked_invites_count"] }))
}

fn folder_link(me: &Rc<Account>, link: &Value) -> Value {
    json!({ "invite_link": link["url"], "name": link["title"], "chats": listed(&link["peers"], |p| chat(me, p)) })
}

fn folder_info(me: &Rc<Account>, answer: &Value) -> Value {
    let all = |name: &str| listed(&answer[name], |p| chat(me, p));
    if answer["_"] == "chatlists.chatlistInviteAlready" {
        return json!({ "folder_id": answer["filter_id"], "new_chats": all("missing_peers"), "added_chats": all("already_peers") });
    }
    let mut out = picked(answer, &[("name", "title.text"), ("icon_emoji", "emoticon")]);
    out["new_chats"] = all("peers");
    out["added_chats"] = json!([]);
    out
}

pub fn settings_shown(me: &Account, about: &Value) -> Value {
    let mut out = picked(about, &[
        ("distance", "geo_distance"), ("request_chat_title", "request_chat_title"), ("request_date", "request_chat_date"), ("business_bot_manage_url", "business_bot_manage_url"),
        ("paid_message_star_count", "charge_paid_message_stars"), ("registration_month", "registration_month"), ("phone_country_code", "phone_country"), ("last_name_change_date", "name_change_date"),
        ("last_photo_change_date", "photo_change_date"),
    ]);
    put_yes(&mut out, about, &[
        ("can_report_spam", "report_spam"), ("can_add_contact", "add_contact"), ("can_block_user", "block_contact"), ("can_share_phone_number", "share_contact"), ("can_report_location", "report_geo"),
        ("can_unarchive", "autoarchived"), ("can_invite_members", "invite_members"), ("is_request_from_channel", "request_chat_broadcast"), ("is_business_bot_paused", "business_bot_paused"),
        ("can_business_bot_reply", "business_bot_can_reply"), ("needs_contacts_exception", "need_contacts_exception"), ("is_spam", "spam"),
    ]);
    for (name, there) in [("business_bot", "business_bot_id"), ("bot_inviter", "bot_inviter_id"), ("bot_owner", "bot_owner_id")] {
        if let Some(id) = about[there].as_i64() {
            out[name] = me.peers.borrow().user(id);
        }
    }
    out
}

fn backdrops(_: &Rc<Account>, answer: &Value) -> Value {
    json!({ "backdrops": listed(&answer["backdrops"], |b| json!({ "id": b["backdrop_id"], "name": b["name"], "colors": gift::colors(b) })) })
}

fn direct_topics(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |t: &Value| {
        let id = chat_id_of(&t["peer"]).unwrap_or(0);
        let mut out = picked(t, &[("unread_count", "unread_count"), ("unread_reaction_count", "unread_reactions_count"), ("last_read_message_id", "read_inbox_max_id"), ("last_read_outgoing_message_id", "read_outbox_max_id"), ("last_message_id", "top_message")]);
        out["topic_id"] = id.into();
        shapes::who(&mut out, id, &me.peers.borrow(), ["user", "chat"]);
        put_yes(&mut out, t, &[("is_marked_as_unread", "unread_mark"), ("is_pinned", "pinned"), ("can_send_unpaid_messages", "nopaid_messages_exception")]);
        let last = answer["messages"].as_array().into_iter().flatten().find(|m| m["id"] == t["top_message"]);
        if let Some(message) = last.and_then(|m| me.message(m)) {
            out["last_message"] = message;
        }
        out
    };
    let all = listed(&answer["dialogs"], one);
    json!({ "total_count": answer["count"].as_i64().unwrap_or(all.as_array().map_or(0, Vec::len) as i64), "topics": all })
}

fn boosts(me: &Rc<Account>, answer: &Value) -> Value {
    let one = |b: &Value| {
        let mut out = picked(b, &[("slot", "slot"), ("add_date", "date"), ("expiration_date", "expires"), ("cooldown_until_date", "cooldown_until_date")]);
        if b["peer"].is_object() {
            out["chat"] = chat(me, &b["peer"]);
        }
        out
    };
    listed(&answer["my_boosts"], one)
}

fn boost_status(_: &Rc<Account>, answer: &Value) -> Value {
    let mut out = picked(answer, &[
        ("level", "level"), ("current_level_boost_count", "current_level_boosts"), ("boost_count", "boosts"), ("gift_code_boost_count", "gift_boosts"), ("next_level_boost_count", "next_level_boosts"),
        ("premium_member_count", "premium_audience.part"), ("member_count", "premium_audience.total"), ("boost_url", "boost_url"), ("my_boost_slots", "my_boost_slots"),
    ]);
    out["is_boosted_by_me"] = (answer["my_boost"] == true).into();
    out
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getchat" => info::get(me, p).await?,
        "leavechat" => members::leave(me, p).await?,
        "setchattitle" => settings::set_title(me, p).await?,
        "setchatdescription" => settings::set_description(me, p).await?,
        "setchatphoto" => settings::set_photo(me, p, false).await?,
        "deletechatphoto" => settings::set_photo(me, p, true).await?,
        "setchatstickerset" => settings::set_stickers(me, p, false).await?,
        "deletechatstickerset" => settings::set_stickers(me, p, true).await?,
        "getuserprofilephotos" => info::photos(me, p).await?,
        "getuserchatboosts" => info::boosts(me, p).await?,
        "getchatmember" => members::one(me, p).await?,
        "getchatmembers" => members::list(me, p, None).await?,
        "getchatadministrators" => members::administrators(me, p).await?,
        "getchatmembercount" | "getchatmemberscount" => members::count(me, p).await?,
        "banchatmember" | "kickchatmember" => members::ban(me, p, "user_id").await?,
        "unbanchatmember" => members::unban(me, p, "user_id").await?,
        "banchatsenderchat" => members::ban(me, p, "sender_chat_id").await?,
        "unbanchatsenderchat" => members::unban(me, p, "sender_chat_id").await?,
        "restrictchatmember" => members::restrict(me, p).await?,
        "promotechatmember" => members::promote(me, p).await?,
        "setchatadministratorcustomtitle" => members::title(me, p).await?,
        "setchatmembertag" => members::tag(me, p).await?,
        "setchatpermissions" => members::defaults(me, p).await?,
        "addchatmembers" => members::invite(me, p).await?,
        "exportchatinvitelink" => invites::export(me, p).await?,
        "createchatinvitelink" => invites::create(me, p, false).await?,
        "createchatsubscriptioninvitelink" => invites::create(me, p, true).await?,
        "editchatinvitelink" => invites::edit(me, p, false).await?,
        "editchatsubscriptioninvitelink" => invites::edit(me, p, true).await?,
        "revokechatinvitelink" => invites::revoke(me, p).await?,
        "getchatinvitelinks" => invites::list(me, p).await?,
        "getchatjoinrequests" => invites::people(me, p, true).await?,
        "getchatinvitelinkmembers" => invites::people(me, p, false).await?,
        "deletechatinvitelink" => invites::delete(me, p).await?,
        "approveallchatjoinrequests" => invites::decide_all(me, p, true).await?,
        "declineallchatjoinrequests" => invites::decide_all(me, p, false).await?,
        "approvechatjoinrequest" => invites::decide(me, p, true).await?,
        "declinechatjoinrequest" => invites::decide(me, p, false).await?,
        "getinvitelinkinfo" => invites::look(me, p).await?,
        "joinchat" => invites::join(me, p).await?,
        "createforumtopic" => topics::create(me, p).await?,
        "editforumtopic" => topics::edit(me, p).await?,
        "closeforumtopic" => topics::close(me, p, true).await?,
        "reopenforumtopic" => topics::close(me, p, false).await?,
        "deleteforumtopic" => topics::delete(me, p).await?,
        "unpinallforumtopicmessages" => topics::unpin(me, p, false).await?,
        "unpinallgeneralforumtopicmessages" => topics::unpin(me, p, true).await?,
        "editgeneralforumtopic" => topics::general(me, p, "edit").await?,
        "closegeneralforumtopic" => topics::general(me, p, "close").await?,
        "reopengeneralforumtopic" => topics::general(me, p, "reopen").await?,
        "hidegeneralforumtopic" => topics::general(me, p, "hide").await?,
        "unhidegeneralforumtopic" => topics::general(me, p, "unhide").await?,
        "getforumtopics" => topics::list(me, p).await?,
        "getchats" => list::chats(me, p).await?,
        "creategroup" => settings::create(me, p, "group").await?,
        "createsupergroup" => settings::create(me, p, "supergroup").await?,
        "createchannel" => settings::create(me, p, "channel").await?,
        "getcommonchats" => find::common(me, p).await?,
        "resolvepeer" => find::peer(me, p).await?,
        "getusers" => find::users(me, p).await?,
        "getsendaschats" => settings::send_as_list(me, p).await?,
        "setsendaschat" => settings::send_as(me, p).await?,
        "checkusername" => find::is_free(me, p).await?,
        "archivechat" => list::archive(me, p, 1).await?,
        "unarchivechat" => list::archive(me, p, 0).await?,
        "pinchat" => list::pin(me, p, true).await?,
        "unpinchat" => list::pin(me, p, false).await?,
        "setchatnotificationsettings" => list::notices(me, p).await?,
        "transferchatownership" => password::transfer(me, p).await?,
        "getvideochatmembers" => calls::members(me, p).await?,
        "setchataccentcolor" | "setchatprofileaccentcolor" if p.get("chat_id").is_none() => return Err(ApiError::bad("chat_id is empty")),
        "setchataccentcolor" => profile::color(me, p, false).await?,
        "setchatprofileaccentcolor" => profile::color(me, p, true).await?,
        "mutechat" => list::mute(me, p, true).await?,
        "unmutechat" => list::mute(me, p, false).await?,
        "markchatunread" => list::mark_unread(me, p).await?,
        "deletechat" => list::delete_chat(me, p).await?,
        "setslowmode" => settings::slow_mode(me, p).await?,
        "setchatusername" => settings::username(me, p).await?,
        "setchatprotectedcontent" => settings::protect(me, p).await?,
        "setchatmessageautodeletetime" => settings::delete_after(me, p).await?,
        "setchatoptions" => settings::options(me, p).await?,
        "setchatavailablereactions" => settings::available_reactions(me, p).await?,
        "setchatdiscussiongroup" => settings::discussion_group(me, p).await?,
        "getchatonlinecount" => members::online_count(me, p).await?,
        "getchateventlog" => events::events(me, p).await?,
        "deleteuserhistory" => members::forget_member(me, p).await?,
        "searchchats" => find::search(me, p).await?,
        "getsimilarchats" => find::similar(me, p).await?,
        "gettopchats" => find::top_chats(me, p).await?,
        "getchatfolders" => folders::list(me).await?,
        "createchatfolder" => folders::make(me, p, true).await?,
        "editchatfolder" => folders::make(me, p, false).await?,
        "deletechatfolder" => folders::delete(me, p).await?,
        "addchatstofolder" => folders::chats(me, p, true).await?,
        "removechatsfromfolder" => folders::chats(me, p, false).await?,
        "setchatfolderorder" => folders::order(me, p).await?,
        "startvideochat" => calls::start(me, p).await?,
        "endvideochat" => calls::end(me, p).await?,
        "setvideochattitle" => calls::title(me, p).await?,
        "invitetovideochat" => calls::invite(me, p).await?,
        "sendvideochatmessage" => calls::send(me, p).await?,
        "deletevideochatmessages" => calls::delete(me, p).await?,
        "deleteallvideochatmessages" => calls::delete_all(me, p).await?,
        "setvideochatsettings" => calls::settings(me, p).await?,
        "declinecall" => calls::decline(me, p).await?,
        _ => return table::run(me, ROWS, method, p).await,
    }))
}
