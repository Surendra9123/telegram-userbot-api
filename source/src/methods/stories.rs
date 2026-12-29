// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::account::rules;
use super::send::plainly;
use super::{describe, edit, media, set, target, Params};
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::util;
use serde_json::{json, Value};
use std::rc::Rc;

const MOST: i64 = 100;
const LIMIT: f64 = 120.0;
const DAY: i64 = 86400;

async fn whose(me: &Rc<Account>, params: &Params) -> Result<i64, ApiError> {
    if params.get("chat_id").is_none() { Ok(me.id) } else { target(me, params, "chat_id").await }
}

fn story_id(params: &Params) -> Result<i64, ApiError> {
    params.int("story_id").filter(|n| *n > 0).ok_or_else(|| ApiError::bad("story_id is empty"))
}

fn ids(params: &Params) -> Result<Vec<i64>, ApiError> {
    let all = if params.get("story_ids").is_some() { params.ids("story_ids")? } else { vec![story_id(params)?] };
    if all.is_empty() || all.len() > MOST as usize { Err(ApiError::bad(format!("1 to {MOST} stories are needed"))) } else { Ok(all) }
}

fn shown(me: &Account, chat: i64, all: &Value) -> Vec<Value> {
    let peers = me.peers.borrow();
    let mut inbox = me.inbox.borrow_mut();
    all.as_array().into_iter().flatten().map(|item| describe::story(item, chat, &peers, &mut inbox.recent)).collect()
}

fn of_chat(me: &Account, found: &Value) -> Value {
    let chat = chat_id_of(&found["peer"]).unwrap_or(0);
    json!({ "chat": me.peers.borrow().chat(chat), "last_read_story_id": found["max_read_id"].as_i64().unwrap_or(0), "stories": shown(me, chat, &found["stories"]) })
}

async fn by_id(me: &Rc<Account>, chat: i64, ids: &[i64]) -> Result<Vec<Value>, ApiError> {
    let found = me.call("stories.getStoriesByID", &json!({ "peer": chat, "id": ids })).await.map_err(|e| plainly(e, ""))?;
    Ok(shown(me, chat, &found["stories"]))
}

pub async fn some(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    by_id(me, whose(me, params).await?, &ids(params)?).await.map(Value::from)
}

pub async fn list(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = whose(me, params).await?;
    let method = match params.text("filter").as_deref() {
        None | Some("active") => {
            let found = me.call("stories.getPeerStories", &json!({ "peer": chat })).await.map_err(|e| plainly(e, ""))?;
            let mut out = of_chat(me, &found["stories"]);
            out["chat"] = me.peers.borrow().chat(chat);
            out["total_count"] = out["stories"].as_array().map_or(0, Vec::len).into();
            return Ok(out);
        }
        Some("pinned") => "stories.getPinnedStories",
        Some("archived") => "stories.getStoriesArchive",
        _ => return Err(ApiError::bad("filter must be active, pinned or archived")),
    };
    let ask = json!({ "peer": chat, "offset_id": params.int("offset_id").unwrap_or(0), "limit": params.limit(MOST) });
    let found = me.call(method, &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(json!({ "chat": me.peers.borrow().chat(chat), "total_count": found["count"], "stories": shown(me, chat, &found["stories"]) }))
}

pub async fn active(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "hidden": params.flag("archived") });
    if let Some(state) = params.text("offset") {
        ask["next"] = true.into();
        ask["state"] = state.into();
    }
    let found = me.call("stories.getAllStories", &ask).await?;
    let all: Vec<Value> = found["peer_stories"].as_array().into_iter().flatten().map(|one| of_chat(me, one)).collect();
    let mut out = json!({ "total_count": found["count"].as_i64().unwrap_or(0), "chats": all });
    if found["has_more"] == true {
        out["next_offset"] = found["state"].clone();
    }
    Ok(out)
}

fn caption(me: &Account, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "_": "" });
    media::caption(me, params, &mut ask)?;
    let mut out = json!({ "caption": ask["message"], "entities": [] });
    if ask["entities"].is_array() {
        out["entities"] = ask["entities"].take();
    }
    Ok(out)
}

fn kind_in(params: &Params) -> Option<&'static str> {
    ["photo", "video"].into_iter().find(|name| params.get(name).is_some() || params.files.contains_key(*name))
}

async fn made(me: &Rc<Account>, chat: i64, answer: &Value, id: Option<i64>) -> Result<Value, ApiError> {
    let updates = || answer["updates"].as_array().into_iter().flatten();
    let story = updates().find(|u| u["_"] == "updateStory" && u["story"]["_"] == "storyItem" && id.is_none_or(|id| u["story"]["id"] == id));
    let id = id.or_else(|| updates().find(|u| u["_"] == "updateStoryID")?["id"].as_i64());
    match (story, id) {
        (Some(story), _) => Ok(shown(me, chat, &json!([story["story"]])).swap_remove(0)),
        (None, Some(id)) => by_id(me, chat, &[id]).await?.pop().ok_or_else(|| ApiError::bad("story not found")),
        _ => Err(ApiError::new(500, "Internal Server Error: the story was sent, but Telegram did not describe it")),
    }
}

pub async fn send(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let kind = kind_in(params).ok_or_else(|| ApiError::bad("photo or video is needed"))?;
    let chat = whose(me, params).await?;
    let mut ask = caption(me, params)?;
    ask["peer"] = chat.into();
    ask["random_id"] = util::random_id().into();
    ask["period"] = params.int("active_period").unwrap_or(DAY).into();
    ask["privacy_rules"] = rules(me, params).await?.into();
    for (name, there) in [("post_to_chat_page", "pinned"), ("protect_content", "noforwards")] {
        ask[there] = params.flag(name).into();
    }
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        me.call_within("stories.sendStory", &ask, LIMIT).await
    };
    let answer = media::attempt(me, kind, kind, params, &chat.into(), send).await.map_err(|e| plainly(e, ""))?;
    made(me, chat, &answer, None).await
}

pub async fn change(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let (chat, id) = (whose(me, params).await?, story_id(params)?);
    let mut ask = json!({});
    if params.all.get("caption").is_some_and(|c| !c.is_null()) {
        ask = caption(me, params)?;
    }
    ask["peer"] = chat.into();
    ask["id"] = id.into();
    if params.get("privacy").is_some() {
        ask["privacy_rules"] = rules(me, params).await?.into();
    }
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        if !media.is_null() {
            ask["media"] = media;
        }
        me.call_within("stories.editStory", &ask, LIMIT).await
    };
    let answer = match kind_in(params) {
        Some(kind) => media::attempt(me, kind, kind, params, &chat.into(), send).await,
        None => send(Value::Null).await,
    };
    let answer = answer.map_err(|e| if e.text.ends_with("STORY_NOT_MODIFIED") { ApiError::bad("the story is not changed") } else { plainly(e, "") })?;
    made(me, chat, &answer, Some(id)).await
}

pub async fn delete(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let gone = me.call("stories.deleteStories", &json!({ "peer": whose(me, params).await?, "id": ids(params)? })).await.map_err(|e| plainly(e, ""))?;
    if gone.as_array().is_some_and(Vec::is_empty) { Err(ApiError::bad("story not found")) } else { Ok(true.into()) }
}

pub async fn pin(me: &Rc<Account>, params: &Params, on: bool) -> Result<Value, ApiError> {
    set(me, "stories.togglePinned", json!({ "peer": whose(me, params).await?, "id": ids(params)?, "pinned": on })).await
}

pub async fn read(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let chat = target(me, params, "chat_id").await?;
    let last = match params.int("story_id") {
        Some(id) => id,
        None => {
            let found = me.call("stories.getPeerStories", &json!({ "peer": chat })).await.map_err(|e| plainly(e, ""))?;
            found["stories"]["stories"].as_array().into_iter().flatten().filter_map(|s| s["id"].as_i64()).max().unwrap_or(0)
        }
    };
    if last == 0 { Ok(true.into()) } else { set(me, "stories.readStories", json!({ "peer": chat, "max_id": last })).await }
}

pub async fn react(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let reaction = edit::wanted_reactions(params)?.into_iter().next().unwrap_or_else(|| json!({ "_": "reactionEmpty" }));
    set(me, "stories.sendReaction", json!({ "peer": target(me, params, "chat_id").await?, "story_id": story_id(params)?, "reaction": reaction })).await
}

pub async fn viewers(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": whose(me, params).await?, "id": story_id(params)?, "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(MOST) });
    if let Some(query) = params.text("query") {
        ask["q"] = query.into();
    }
    let found = me.call("stories.getStoryViewsList", &ask).await.map_err(|e| plainly(e, ""))?;
    let peers = me.peers.borrow();
    let one = |view: &Value| {
        let mut out = json!({ "date": view["date"] });
        match view["_"].as_str() {
            Some("storyView") => out["user"] = peers.user(view["user_id"].as_i64().unwrap_or(0)),
            Some("storyViewPublicRepost") => {
                describe::who(&mut out, chat_id_of(&view["peer_id"]).unwrap_or(0), &peers, ["user", "chat"]);
                out["repost_story_id"] = view["story"]["id"].clone();
                out["date"] = view["story"]["date"].clone();
            }
            _ => {
                out["chat"] = peers.chat(chat_id_of(&view["message"]["peer_id"]).unwrap_or(0));
                out["forward_message_id"] = view["message"]["id"].clone();
                out["date"] = view["message"]["date"].clone();
            }
        }
        if view["reaction"].is_object() {
            out["reaction"] = describe::reaction(&view["reaction"]);
        }
        out
    };
    let all: Vec<Value> = found["views"].as_array().into_iter().flatten().map(one).collect();
    let mut out = json!({ "total_count": found["count"], "views": found["views_count"], "forwards": found["forwards_count"], "reaction_count": found["reactions_count"], "viewers": all });
    if let Some(next) = found["next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    Ok(out)
}
