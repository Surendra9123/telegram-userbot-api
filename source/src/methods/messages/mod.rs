// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod content;
pub mod edit;
pub mod forward;
pub mod history;
pub mod language;
pub mod links;
pub mod manage;
pub mod markup;
pub mod media;
pub mod polls;
pub mod reactions;
pub mod rich;
pub mod scheduled;
pub mod send;

use crate::accounts::{Account, ApiError};
use crate::methods::params::Params;
use crate::methods::table::{self, done, files, listed, messages, picked, sent, words, Row};
use crate::shapes::{crypto, file};
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("addpolloption", "messages.addPollAnswer", "chat_id>peer:chat message_id>msg_id:int option>answer:option", done),
    Row("deletepolloption", "messages.deletePollAnswer", "chat_id>peer:chat message_id>msg_id:int option_id>option:text", done),
    Row("addgif", "messages.saveGif", "animation>id:file unsave==false", done),
    Row("removegif", "messages.saveGif", "animation>id:file unsave==true", done),
    Row("getgifs", "messages.getSavedGifs", "hash==0", |me, a| files(me, &a["gifs"], "animation")),
    Row("approvesuggestedpost", "messages.toggleSuggestedPostApproval", "chat_id>peer:chat message_id>msg_id:int ?send_date>schedule_date:int", done),
    Row("declinesuggestedpost", "messages.toggleSuggestedPostApproval", "reject==true chat_id>peer:chat message_id>msg_id:int ?comment>reject_comment:text", done),
    Row("composetext", "messages.composeMessageWithAI", "text:words ?translate_to_language_code>translate_to_lang:text ?style>tone:tone ?add_emojis>emojify:flag", |me, a| words(&a["result_text"], &me.peers.borrow())),
    Row("fixtext", "messages.composeMessageWithAI", "text:words proofread==true", |me, a| words(&a["result_text"], &me.peers.borrow())),
    Row("summarizemessage", "messages.summarizeText", "chat_id>peer:chat message_id>id:int ?to_language_code>to_lang:text ?tone:text", |me, a| words(a, &me.peers.borrow())),
    Row("getavailableeffects", "messages.getAvailableEffects", "hash==0", effects),
    Row("getuserpersonalchatmessages", "messages.getPersonalChannelHistory", "user_id:user ?limit:int=100 ?max_id:int=0 ?min_id:int=0 hash==0", |me, a| messages(me, a)["messages"].take()),
    Row("getpostsearchlimits", "channels.checkSearchPostsFlood", "?query:text", |_, a| crypto::tidy(a)),
    Row("sendpaidreaction", "messages.sendPaidReaction", "chat_id>peer:chat message_id>msg_id:int star_count>count:int random_id==\"random\" ?privacy>private:privacy", done),
    Row("sendscreenshotnotification", "messages.sendScreenshotNotification", "chat_id>peer:chat ?message_id>reply_to:reply={\"_\":\"inputReplyToMessage\",\"reply_to_msg_id\":0} random_id==\"random\"", sent),
    Row("viewmessages", "messages.getMessagesViews", "chat_id>peer:chat message_ids>id:ints ?increment:flag=true", |_, a| listed(&a["views"], |v| picked(v, &[("views", "views"), ("forwards", "forwards"), ("reply_count", "replies.replies")]))),
];

pub const MEDIA: [&str; 9] = ["photo", "live_photo", "video", "document", "animation", "audio", "voice", "video_note", "sticker"];
pub const OTHERS: [&str; 7] = ["location", "venue", "contact", "dice", "poll", "checklist", "paid_media"];

fn effects(me: &Rc<Account>, answer: &Value) -> Value {
    let sticker = |id: &Value| answer["documents"].as_array().into_iter().flatten().find(|d| d["id"] == *id && id.is_i64()).and_then(|d| file::sticker(d, me.id));
    let one = |e: &Value| {
        let mut out = json!({ "id": e["id"].to_string(), "emoji": e["emoticon"], "is_premium": e["premium_required"] == true });
        for (name, there) in [("static_icon", "static_icon_id"), ("sticker", "effect_sticker_id"), ("animation", "effect_animation_id")] {
            if let Some(found) = sticker(&e[there]) {
                out[name] = found;
            }
        }
        out
    };
    listed(&answer["effects"], one)
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    let sent = method.strip_prefix("send");
    if let Some(kind) = sent.and_then(|what| MEDIA.iter().find(|m| m.replace('_', "") == what)) {
        let chat = send::chat(me, p)?;
        me.find_chat(chat).await?;
        return media::one(me, kind, kind, p, chat).await.map(Some);
    }
    if let Some(kind) = sent.and_then(|what| OTHERS.iter().find(|m| m.replace('_', "") == what)) {
        return content::send(me, p, kind).await.map(Some);
    }
    Ok(Some(match method {
        "sendmessage" => send::message(me, p).await?,
        "sendrichmessage" => rich::message(me, p).await?,
        "getrichmessage" => rich::whole(me, p).await?,
        "forwardmessage" => forward::forward_one(me, p).await?,
        "forwardmessages" => forward::forward_many(me, p, false).await?,
        "copymessage" => forward::copy(me, p).await?,
        "copymessages" => forward::forward_many(me, p, true).await?,
        "editmessagetext" => edit::text(me, p).await?,
        "editmessagecaption" => edit::caption(me, p).await?,
        "editmessagemedia" => edit::content(me, p).await?,
        "editmessagelivelocation" => edit::live_location(me, p, false).await?,
        "stopmessagelivelocation" => edit::live_location(me, p, true).await?,
        "editmessagechecklist" => polls::checklist(me, p).await?,
        "stoppoll" => polls::stop_poll(me, p).await?,
        "votepoll" => polls::vote(me, p).await?,
        "deletemessage" => manage::delete(me, p, vec![p.message_id()?], true).await?,
        "deletemessages" => manage::delete(me, p, p.ids("message_ids")?, false).await?,
        "pinchatmessage" => manage::pin(me, p).await?,
        "unpinchatmessage" => manage::unpin(me, p).await?,
        "unpinallchatmessages" => manage::unpin_all(me, p, None).await?,
        "setmessagereaction" => reactions::react(me, p).await?,
        "deletemessagereaction" => reactions::remove_reactions(me, p, false).await?,
        "deleteallmessagereactions" => reactions::remove_reactions(me, p, true).await?,
        "sendchataction" => manage::action(me, p).await?,
        "getchathistory" => history::history(me, p).await?,
        "getmessages" => history::messages(me, p).await?,
        "searchmessages" => history::search(me, p).await?,
        "searchposts" => history::posts(me, p).await?,
        "readchathistory" => manage::read(me, p).await?,
        "getmessagebylink" => links::by_link(me, p).await?,
        "getmessagelink" => links::link(me, p).await?,
        "getdiscussionmessage" => links::discussion(me, p).await?,
        "getmessagereactions" => reactions::reacted(me, p).await?,
        "getmessageviewers" => reactions::viewers(me, p).await?,
        "translatetext" => language::translate(me, p).await?,
        "getscheduledmessages" => scheduled::list(me, p).await?,
        "sendscheduledmessages" => scheduled::send(me, p).await?,
        "deletescheduledmessages" => scheduled::delete(me, p).await?,
        "readmentions" => manage::read_marks(me, p, "messages.readMentions").await?,
        "readreactions" => manage::read_marks(me, p, "messages.readReactions").await?,
        "savedraft" => manage::draft(me, p).await?,
        "deletechathistory" => manage::delete_history(me, p).await?,
        "getmediagroup" => forward::album(me, p).await?,
        "copymediagroup" => forward::forward_album(me, p, true).await?,
        "forwardmediagroup" => forward::forward_album(me, p, false).await?,
        "transcribeaudio" => language::transcribe(me, p).await?,
        "addchecklisttasks" => polls::add_tasks(me, p).await?,
        "markchecklisttasks" => polls::mark_tasks(me, p).await?,
        "getavailablereactions" => reactions::available(me).await?,
        "sendmediagroup" => {
            let chat = send::chat(me, p)?;
            me.find_chat(chat).await?;
            media::album(me, p, chat).await?
        }
        "sendcachedmedia" => {
            let chat = send::chat(me, p)?;
            me.find_chat(chat).await?;
            let kind = media::file_id(me, &p.needed("file_id")?)?.kind();
            media::one(me, kind, "file_id", p, chat).await?
        }
        "getfile" => media::about(me, p)?,
        _ => return table::run(me, ROWS, method, p).await,
    }))
}
