// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod account;
pub mod bots;
pub mod calls;
pub mod chats;
pub mod describe;
pub mod edit;
pub mod find;
pub mod folders;
pub mod links;
pub mod list;
pub mod manage;
pub mod media;
pub mod members;
pub mod message;
pub mod other;
pub mod own;
pub mod send;
pub mod stories;
pub mod text;
pub mod topics;

use crate::accounts::peers::{channel_id, chat_id_of};
use crate::accounts::{Account, ApiError};
use crate::files::source::Given;
use crate::schema::encode::{number, truth};
use crate::store::Change;
use crate::updates::{self, webhook};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::rc::Rc;

const MOST_UPDATES: i64 = 100;
const MEDIA: [&str; 8] = ["photo", "video", "document", "animation", "audio", "voice", "video_note", "sticker"];

const OTHERS: [&str; 7] = ["location", "venue", "contact", "dice", "poll", "checklist", "paid_media"];
const ONLY_IN_GET_ME: [(&str, bool); 12] = [
    ("can_join_groups", true),
    ("can_read_all_group_messages", true),
    ("supports_guest_queries", false),
    ("supports_inline_queries", false),
    ("needs_inline_query_location", false),
    ("supports_join_request_queries", false),
    ("can_connect_to_business", false),
    ("can_manage_bots", false),
    ("has_main_web_app", false),
    ("has_topics_enabled", false),
    ("has_topic_sidebar", false),
    ("allows_users_to_create_topics", false),
];
const FOR_BOTS: [&str; 45] = [
    "answer", "approvesuggested", "close", "convertgift", "createinvoice", "declinesuggested", "deletebusiness", "deletemycommands", "editephemeral",
    "editmessagereplymarkup", "edituserstar", "getbusiness", "getgame", "getmanaged", "getmycommands", "getmydefault", "getchatmenu",
    "getstar", "refund", "replacemanaged", "save", "sendgame", "sendinvoice", "setbusiness", "setchatmenu", "setmycommands", "setpassport",
    "deleteephemeral", "editmessagewidget", "editsharedwidget", "readbusiness", "removebusiness", "removechatverification", "removeuserverification",
    "sendchatjoinrequestwebapp", "sendmessagedraft", "sendrichmessagedraft", "sendsharedwidget", "sendwidget", "setgame", "setmanaged", "setmydefault",
    "transferbusiness", "verifychat", "verifyuser",
];

pub type Files = Rc<HashMap<String, Given>>;

#[derive(Default)]
pub struct Params {
    pub all: Map<String, Value>,
    pub files: Files,
}

impl Params {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.all.get(name).filter(|v| !v.is_null() && v.as_str() != Some(""))
    }

    pub fn whole_text(&self, name: &str) -> Option<String> {
        match self.get(name)? {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }

    pub fn text(&self, name: &str) -> Option<String> {
        self.whole_text(name).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }

    pub fn int(&self, name: &str) -> Option<i64> {
        self.get(name).and_then(number)
    }

    pub fn flag(&self, name: &str) -> bool {
        self.get(name).and_then(truth).unwrap_or(false)
    }

    pub fn real(&self, name: &str) -> Option<f64> {
        self.get(name).and_then(|v| v.as_f64().or_else(|| v.as_str()?.trim().parse().ok())).filter(|n: &f64| n.is_finite())
    }

    pub fn needed(&self, name: &str) -> Result<String, ApiError> {
        self.text(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")))
    }

    pub fn limit(&self, most: i64) -> i64 {
        self.int("limit").unwrap_or(most).clamp(1, most)
    }

    pub fn message_id(&self) -> Result<i64, ApiError> {
        self.int("message_id").filter(|n| *n > 0).ok_or_else(|| ApiError::bad("message identifier is not specified"))
    }

    pub fn ids(&self, name: &str) -> Result<Vec<i64>, ApiError> {
        let wrong = || ApiError::bad(format!("{name} must be a list of numbers"));
        match self.whole(name)? {
            Some(Value::Array(all)) => all.iter().map(|v| number(v).ok_or_else(wrong)).collect(),
            Some(one) => number(&one).map(|n| vec![n]).ok_or_else(wrong),
            None => Err(ApiError::bad(format!("{name} is empty"))),
        }
    }

    pub fn whole(&self, name: &str) -> Result<Option<Value>, ApiError> {
        match self.get(name) {
            Some(Value::String(s)) => serde_json::from_str(s).map(Some).map_err(|_| ApiError::bad(format!("can't parse {name} JSON object"))),
            other => Ok(other.cloned()),
        }
    }
}

pub async fn target(me: &Rc<Account>, params: &Params, name: &str) -> Result<i64, ApiError> {
    target_of(me, params.get(name).ok_or_else(|| ApiError::bad(format!("{name} is empty")))?).await
}

pub async fn target_of(me: &Rc<Account>, who: &Value) -> Result<i64, ApiError> {
    me.find_chat(who).await?;
    me.peers.borrow().id_of(who).map_err(|_| ApiError::bad("chat not found"))
}

pub async fn person(me: &Rc<Account>, params: &Params, name: &str) -> Result<i64, ApiError> {
    target(me, params, name).await.map_err(|e| if e.text.ends_with("chat not found") { ApiError::bad("user not found") } else { e })
}

pub async fn people(me: &Rc<Account>, params: &Params) -> Result<Vec<i64>, ApiError> {
    let given = match params.whole("user_ids")? {
        Some(Value::Array(all)) => all,
        Some(one) => vec![one],
        None if params.get("user_id").is_some() => params.get("user_id").cloned().into_iter().collect(),
        None => return Err(ApiError::bad("user_ids is empty")),
    };
    let mut out = Vec::new();
    for who in given {
        let one = Params { all: [("user_id".to_string(), who)].into_iter().collect(), files: Files::default() };
        out.push(person(me, &one, "user_id").await?);
    }
    Ok(out)
}

pub async fn chats_in(me: &Rc<Account>, params: &Params, name: &str) -> Result<Vec<i64>, ApiError> {
    let given = match params.get(name) {
        None => return Ok(Vec::new()),
        Some(Value::String(text)) if !text.starts_with('[') => vec![text.clone().into()],
        Some(_) => match params.whole(name)? {
            Some(Value::Array(all)) => all,
            other => other.into_iter().collect(),
        },
    };
    let mut out = Vec::new();
    for who in given {
        out.push(target_of(me, &who).await?);
    }
    Ok(out)
}

pub async fn set(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    send::unchanged(me.call(method, &ask).await).map_err(|e| send::plainly(e, "")).map(|_| true.into())
}

pub async fn repeat(me: &Rc<Account>, method: &str, ask: Value) -> Result<Value, ApiError> {
    while me.call(method, &ask).await.map_err(|e| send::plainly(e, ""))?["offset"].as_i64().unwrap_or(0) > 0 {}
    Ok(true.into())
}

pub async fn fetch(me: &Rc<Account>, chat: i64, ids: &[i64]) -> Result<Vec<Value>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Value> = ids.iter().map(|id| json!({ "_": "inputMessageID", "id": id })).collect();
    let answer = match channel_id(chat) {
        Some(_) => me.call("channels.getMessages", &json!({ "channel": chat, "id": ids })).await,
        None => me.call("messages.getMessages", &json!({ "id": ids })).await,
    };
    let mut answer = answer.map_err(|e| send::plainly(e, ""))?;
    let Value::Array(all) = answer["messages"].take() else { return Ok(Vec::new()) };
    Ok(all.into_iter().filter(|m| m["_"] != "messageEmpty" && chat_id_of(&m["peer_id"]) == Some(chat)).collect())
}

pub async fn one_message(me: &Rc<Account>, chat: i64, id: i64) -> Result<Option<Value>, ApiError> {
    Ok(fetch(me, chat, &[id]).await?.first().and_then(|m| me.message(m)))
}

pub async fn run(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    let method = method.to_ascii_lowercase();
    if let Some(kind) = method.strip_prefix("send").and_then(|what| MEDIA.iter().find(|m| m.replace('_', "") == what)) {
        let chat = send::chat(&params)?;
        me.find_chat(chat).await?;
        return media::one(me, kind, kind, &params, chat).await.map(|m| m.to_string());
    }
    if let Some(kind) = method.strip_prefix("send").and_then(|what| OTHERS.iter().find(|m| m.replace('_', "") == what)) {
        return other::send(me, &params, kind).await.map(|m| m.to_string());
    }
    let p = &params;
    let answer = match method.as_str() {
        "getupdates" => return get_updates(me, &params).await,
        "sendmessage" => send::message(me, &params).await?,
        "getme" => {
            me.call("users.getUsers", &json!({ "id": ["me"] })).await?;
            let mut user = me.peers.borrow().user(me.id);
            for (name, is) in ONLY_IN_GET_ME {
                user[name] = is.into();
            }
            user
        }
        "logout" => log_out(me).await?,
        "sendmediagroup" => {
            let chat = send::chat(&params)?;
            me.find_chat(chat).await?;
            media::album(me, &params, chat).await?
        }
        "getfile" => {
            let file = media::file_id(me, &params.text("file_id").ok_or_else(|| ApiError::bad("file_id not specified"))?)?;
            media::small_enough(me, &file)?;
            let mut out = json!({ "file_id": file.text(), "file_unique_id": file.unique(), "file_path": file.path() });
            if file.size > 0 {
                out["file_size"] = file.size.into();
            }
            out
        }
        "setwebhook" => webhook::set(me, &params).await?,
        "deletewebhook" => webhook::remove(me, &params),
        "getwebhookinfo" => webhook::about(me),
        "getlimits" => me.show_limits(),
        "forwardmessage" => edit::forward_one(me, p).await?,
        "forwardmessages" => edit::forward_many(me, p, false).await?,
        "copymessage" => edit::copy(me, p).await?,
        "copymessages" => edit::forward_many(me, p, true).await?,
        "editmessagetext" => edit::text(me, p).await?,
        "editmessagecaption" => edit::caption(me, p).await?,
        "editmessagemedia" => edit::content(me, p).await?,
        "editmessagelivelocation" => edit::live_location(me, p, false).await?,
        "stopmessagelivelocation" => edit::live_location(me, p, true).await?,
        "editmessagechecklist" => edit::checklist(me, p).await?,
        "stoppoll" => edit::stop_poll(me, p).await?,
        "votepoll" => edit::vote(me, p).await?,
        "deletemessage" => edit::delete(me, p, vec![p.message_id()?], true).await?,
        "deletemessages" => edit::delete(me, p, p.ids("message_ids")?, false).await?,
        "pinchatmessage" => edit::pin(me, p).await?,
        "unpinchatmessage" => edit::unpin(me, p).await?,
        "unpinallchatmessages" => edit::unpin_all(me, p, None).await?,
        "setmessagereaction" => edit::react(me, p).await?,
        "deletemessagereaction" => edit::remove_reactions(me, p, false).await?,
        "deleteallmessagereactions" => edit::remove_reactions(me, p, true).await?,
        "sendchataction" => edit::action(me, p).await?,
        "getchat" => chats::get(me, p).await?,
        "leavechat" => chats::leave(me, p).await?,
        "setchattitle" => chats::set_title(me, p).await?,
        "setchatdescription" => chats::set_description(me, p).await?,
        "setchatphoto" => chats::set_photo(me, p, false).await?,
        "deletechatphoto" => chats::set_photo(me, p, true).await?,
        "setchatstickerset" => chats::set_stickers(me, p, false).await?,
        "deletechatstickerset" => chats::set_stickers(me, p, true).await?,
        "getuserprofilephotos" => chats::photos(me, p).await?,
        "getuserchatboosts" => chats::boosts(me, p).await?,
        "getstickerset" => chats::sticker_set(me, p).await?,
        "getcustomemojistickers" => chats::custom_emoji(me, p).await?,
        "getforumtopiciconstickers" => chats::topic_icons(me).await?,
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
        "exportchatinvitelink" => links::export(me, p).await?,
        "createchatinvitelink" => links::create(me, p, false).await?,
        "createchatsubscriptioninvitelink" => links::create(me, p, true).await?,
        "editchatinvitelink" => links::edit(me, p, false).await?,
        "editchatsubscriptioninvitelink" => links::edit(me, p, true).await?,
        "revokechatinvitelink" => links::revoke(me, p).await?,
        "getchatinvitelinks" => links::list(me, p).await?,
        "getchatjoinrequests" => links::people(me, p, true).await?,
        "getchatinvitelinkmembers" => links::people(me, p, false).await?,
        "deletechatinvitelink" => links::delete(me, p).await?,
        "approveallchatjoinrequests" => links::decide_all(me, p, true).await?,
        "declineallchatjoinrequests" => links::decide_all(me, p, false).await?,
        "approvechatjoinrequest" => links::decide(me, p, true).await?,
        "declinechatjoinrequest" => links::decide(me, p, false).await?,
        "getinvitelinkinfo" => links::look(me, p).await?,
        "joinchat" => links::join(me, p).await?,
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
        "getchats" => own::chats(me, p).await?,
        "getchathistory" => own::history(me, p).await?,
        "getmessages" => own::messages(me, p).await?,
        "searchmessages" => own::search(me, p).await?,
        "readchathistory" => own::read(me, p).await?,
        "creategroup" => own::create(me, p, "group").await?,
        "createsupergroup" => own::create(me, p, "supergroup").await?,
        "createchannel" => own::create(me, p, "channel").await?,
        "getcontacts" => own::contacts(me).await?,
        "addcontact" => own::add_contact(me, p).await?,
        "deletecontacts" => own::delete_contacts(me, p).await?,
        "blockuser" => own::block(me, p, true).await?,
        "unblockuser" => own::block(me, p, false).await?,
        "getcommonchats" => own::common(me, p).await?,
        "resolvepeer" => find::peer(me, p).await?,
        "getusers" => find::users(me, p).await?,
        "getmessagebylink" => find::by_link(me, p).await?,
        "getmessagelink" => find::link(me, p).await?,
        "getdiscussionmessage" => find::discussion(me, p).await?,
        "getmessagereactions" => find::reactions(me, p).await?,
        "getmessageviewers" => find::viewers(me, p).await?,
        "translatetext" => find::translate(me, p).await?,
        "getsendaschats" => find::send_as(me, p).await?,
        "setsendaschat" => list::send_as(me, p).await?,
        "checkusername" => find::is_free(me, p).await?,
        "getscheduledmessages" => find::scheduled(me, p).await?,
        "sendscheduledmessages" => find::send_scheduled(me, p).await?,
        "deletescheduledmessages" => find::delete_scheduled(me, p).await?,
        "archivechat" => list::archive(me, p, 1).await?,
        "unarchivechat" => list::archive(me, p, 0).await?,
        "pinchat" => list::pin(me, p, true).await?,
        "unpinchat" => list::pin(me, p, false).await?,
        "mutechat" => list::mute(me, p, true).await?,
        "unmutechat" => list::mute(me, p, false).await?,
        "markchatunread" => list::mark_unread(me, p).await?,
        "readmentions" => list::read_marks(me, p, "messages.readMentions").await?,
        "readreactions" => list::read_marks(me, p, "messages.readReactions").await?,
        "savedraft" => list::draft(me, p).await?,
        "deletechathistory" => list::delete_history(me, p).await?,
        "deletechat" => list::delete_chat(me, p).await?,
        "setonlinestatus" => list::online(me, p).await?,
        "setslowmode" => list::slow_mode(me, p).await?,
        "setchatusername" => list::username(me, p).await?,
        "setchatprotectedcontent" => list::protect(me, p).await?,
        "setchatmessageautodeletetime" => list::delete_after(me, p).await?,
        "startbot" => bots::start_bot(me, p).await?,
        "clickbutton" => bots::click(me, p).await?,
        "getinlinebotresults" => bots::inline_results(me, p).await?,
        "sendinlinebotresult" => bots::send_result(me, p).await?,
        "getmediagroup" => edit::album(me, p).await?,
        "copymediagroup" => edit::forward_album(me, p, true).await?,
        "forwardmediagroup" => edit::forward_album(me, p, false).await?,
        "transcribeaudio" => manage::transcribe(me, p).await?,
        "addchecklisttasks" => manage::add_tasks(me, p).await?,
        "markchecklisttasks" => manage::mark_tasks(me, p).await?,
        "setchatoptions" => manage::options(me, p).await?,
        "setchatavailablereactions" => manage::available_reactions(me, p).await?,
        "setchatdiscussiongroup" => manage::discussion_group(me, p).await?,
        "getchatonlinecount" => manage::online_count(me, p).await?,
        "getchateventlog" => manage::events(me, p).await?,
        "deleteuserhistory" => manage::forget_member(me, p).await?,
        "searchchats" => account::search(me, p).await?,
        "getsimilarchats" => account::similar(me, p).await?,
        "gettopchats" => account::top_chats(me, p).await?,
        "importcontacts" => account::import(me, p).await?,
        "getblockedusers" => account::blocked(me, p).await?,
        "getmysessions" => account::sessions(me).await?,
        "terminatesession" => account::end_session(me, p).await?,
        "terminateothersessions" => account::end_others(me).await?,
        "confirmsession" => account::confirm_session(me, p).await?,
        "getprivacy" => account::privacy(me, p, false).await?,
        "setprivacy" => account::privacy(me, p, true).await?,
        "setmyemojistatus" => account::emoji_status(me, p).await?,
        "setmybirthday" => account::birthday(me, p).await?,
        "setmypersonalchannel" => account::personal_channel(me, p).await?,
        "getmystarbalance" => account::stars(me).await?,
        "getavailablereactions" => account::reactions(me).await?,
        "getmystickersets" => account::sticker_sets(me).await?,
        "addstickerset" => account::sticker_set(me, p, true).await?,
        "removestickerset" => account::sticker_set(me, p, false).await?,
        "getwebappurl" => account::web_app(me, p).await?,
        "getchatfolders" => folders::list(me).await?,
        "createchatfolder" => folders::make(me, p, true).await?,
        "editchatfolder" => folders::make(me, p, false).await?,
        "deletechatfolder" => folders::delete(me, p).await?,
        "addchatstofolder" => folders::chats(me, p, true).await?,
        "removechatsfromfolder" => folders::chats(me, p, false).await?,
        "setchatfolderorder" => folders::order(me, p).await?,
        "sendstory" => stories::send(me, p).await?,
        "editstory" => stories::change(me, p).await?,
        "deletestory" | "deletestories" => stories::delete(me, p).await?,
        "getstories" => stories::some(me, p).await?,
        "getchatstories" => stories::list(me, p).await?,
        "getactivestories" => stories::active(me, p).await?,
        "pinstories" => stories::pin(me, p, true).await?,
        "unpinstories" => stories::pin(me, p, false).await?,
        "readstories" => stories::read(me, p).await?,
        "setstoryreaction" => stories::react(me, p).await?,
        "getstoryviewers" => stories::viewers(me, p).await?,
        "startvideochat" => calls::start(me, p).await?,
        "endvideochat" => calls::end(me, p).await?,
        "setvideochattitle" => calls::title(me, p).await?,
        "invitetovideochat" => calls::invite(me, p).await?,
        "declinecall" => calls::decline(me, p).await?,
        "getmyname" => own::name(me).await?,
        "getmydescription" => json!({ "description": own::about(me).await? }),
        "getmyshortdescription" => json!({ "short_description": own::about(me).await? }),
        "setmyname" => own::set_name(me, p).await?,
        "setmydescription" | "setmyshortdescription" => own::set_about(me, p).await?,
        "setmyusername" => own::set_username(me, p).await?,
        "setmyprofilephoto" => own::set_photo(me, p).await?,
        "removemyprofilephoto" => own::remove_photo(me).await?,
        name if FOR_BOTS.iter().any(|start| name.starts_with(start)) => return Err(ApiError::bad("only bots can use this method, not user accounts")),
        _ => return Err(ApiError::new(404, "Not Found: method not found")),
    };
    Ok(answer.to_string())
}

pub async fn raw(me: &Rc<Account>, method: &str, params: Params) -> Result<String, ApiError> {
    me.call(method, &Value::Object(params.all)).await.map(|v| v.to_string())
}

pub fn allowed(params: &Params) -> Result<Option<Vec<String>>, ApiError> {
    let kinds = params.whole("allowed_updates")?.map(|v| match v {
        Value::Array(list) => Ok(list.iter().filter_map(|k| k.as_str().map(str::to_lowercase)).collect()),
        _ => Err(ApiError::bad("allowed_updates must be a list")),
    });
    kinds.transpose()
}

async fn get_updates(me: &Rc<Account>, params: &Params) -> Result<String, ApiError> {
    let kinds = allowed(params)?;
    let limit = params.int("limit").unwrap_or(MOST_UPDATES).clamp(1, MOST_UPDATES) as usize;
    let timeout = params.int("timeout").unwrap_or(0) as f64;
    let (_, found) = updates::next(me, params.int("offset").unwrap_or(0), limit, timeout, kinds, false).await?;
    Ok(format!("[{}]", found.into_iter().map(|u| u.1).collect::<Vec<_>>().join(",")))
}

pub async fn log_out(me: &Rc<Account>) -> Result<Value, ApiError> {
    if me.gone.borrow().is_none() {
        me.call("auth.logOut", &json!({})).await?;
    }
    me.close();
    me.app.accounts.borrow_mut().remove(&me.token);
    me.store.save(Change::Remove);
    me.store.flush().await;
    crate::notice!("[{}] logged out", me.id);
    Ok(true.into())
}
