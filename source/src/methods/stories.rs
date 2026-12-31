// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::account::privacy::rules;
use super::errors::plainly;
use super::messages::{forward, media, reactions};
use super::params::{target, Params};
use super::set;
use super::table::{self, done, messages, noted, picked, Row};
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::constants::methods::{AREAS_IN_A_STORY, DAY_SECONDS, PAGE, UPLOAD_LIMIT};
use crate::shapes::{self, story};
use crate::utils;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getdirectmessagestopichistory", "messages.getSavedHistory", "chat_id>parent_peer:chat topic_id>peer:chat ?offset_id:int=0 ?offset_date:int=0 ?add_offset:int=0 ?limit:int=100 ?max_id:int=0 ?min_id:int=0 hash==0", messages),
    Row("deletedirectmessagestopichistory", "messages.deleteSavedHistory", "chat_id>parent_peer:chat topic_id>peer:chat ?max_id:int=0 ?min_date:int ?max_date:int", done),
    Row("getstorylimit", "stories.canSendStory", "?chat_id>peer:chat=\"me\"", |_, a| json!({ "remaining_count": a["count_remains"] })),
    Row("hidechatstories", "stories.togglePeerStoriesHidden", "chat_id>peer:chat hidden==true", done),
    Row("showchatstories", "stories.togglePeerStoriesHidden", "chat_id>peer:chat hidden==false", done),
    Row("viewstories", "stories.incrementStoryViews", "chat_id>peer:chat story_ids>id:ints", noted),
    Row("setstorystealthmode", "stories.activateStealthMode", "?past:flag ?future:flag", stealth),
];

async fn whose(me: &Rc<Account>, params: &Params) -> Result<i64, ApiError> {
    if params.get("chat_id").is_none() { Ok(me.id) } else { target(me, params, "chat_id").await }
}

fn story_id(params: &Params) -> Result<i64, ApiError> {
    params.int("story_id").filter(|n| *n > 0).ok_or_else(|| ApiError::bad("story_id is empty"))
}

fn ids(params: &Params) -> Result<Vec<i64>, ApiError> {
    let all = if params.get("story_ids").is_some() { params.ids("story_ids")? } else { vec![story_id(params)?] };
    if all.is_empty() || all.len() > PAGE as usize { Err(ApiError::bad(format!("1 to {PAGE} stories are needed."))) } else { Ok(all) }
}

fn shown(me: &Account, chat: i64, all: &Value) -> Vec<Value> {
    let peers = me.peers.borrow();
    let mut inbox = me.inbox.borrow_mut();
    all.as_array().into_iter().flatten().map(|item| story::story(item, chat, &peers, &mut inbox.recent)).collect()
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
        _ => return Err(ApiError::bad("filter must be active, pinned or archived.")),
    };
    let ask = json!({ "peer": chat, "offset_id": params.int("offset_id").unwrap_or(0), "limit": params.limit(PAGE) });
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

fn places(params: &Params) -> Result<Option<Value>, ApiError> {
    let Some(given) = params.whole("areas")? else { return Ok(None) };
    let given = given.as_array().ok_or_else(|| ApiError::bad("areas must be a list."))?;
    if given.len() > AREAS_IN_A_STORY {
        return Err(ApiError::bad(format!("a story can have at most {AREAS_IN_A_STORY} areas.")));
    }
    let one = |area: &Value| {
        let (at, about) = (&area["position"], &area["type"]);
        let share = |name: &str| at[name].as_f64().unwrap_or(0.0);
        let mut out = json!({ "coordinates": {
            "_": "mediaAreaCoordinates", "x": share("x_percentage"), "y": share("y_percentage"), "w": share("width_percentage"), "h": share("height_percentage"),
            "rotation": share("rotation_angle"), "radius": share("corner_radius_percentage"),
        } });
        let kind = match about["type"].as_str() {
            Some("location") => {
                out["geo"] = json!({ "_": "geoPoint", "lat": about["latitude"], "long": about["longitude"], "access_hash": 0 });
                let address = &about["address"];
                if address.is_object() {
                    let mut there = json!({ "_": "geoPointAddress", "country_iso2": address["country_code"] });
                    ["state", "city", "street"].iter().filter(|n| address[**n].is_string()).for_each(|n| there[*n] = address[*n].clone());
                    out["address"] = there;
                }
                "mediaAreaGeoPoint"
            }
            Some("suggested_reaction") => {
                out["reaction"] = reactions::reactions_in(&json!([about["reaction_type"]]))?.into_iter().next().unwrap_or(Value::Null);
                out["dark"] = (about["is_dark"] == true).into();
                out["flipped"] = (about["is_flipped"] == true).into();
                "mediaAreaSuggestedReaction"
            }
            Some("link") => {
                out["url"] = about["url"].clone();
                "mediaAreaUrl"
            }
            Some("weather") => {
                out["emoji"] = about["emoji"].clone();
                out["temperature_c"] = about["temperature"].clone();
                out["color"] = about["background_color"].clone();
                "mediaAreaWeather"
            }
            Some("unique_gift") => {
                out["slug"] = about["name"].clone();
                "mediaAreaStarGift"
            }
            Some("message") => {
                out["channel"] = about["chat_id"].clone();
                out["msg_id"] = about["message_id"].clone();
                "inputMediaAreaChannelPost"
            }
            _ => return Err(ApiError::bad("type of a story area must be location, suggested_reaction, link, weather, unique_gift or message.")),
        };
        out["_"] = kind.into();
        Ok(out)
    };
    given.iter().map(one).collect::<Result<Vec<_>, _>>().map(|all| Some(all.into()))
}

fn with_content(params: &Params) -> Result<Params, ApiError> {
    let mut all = params.all.clone();
    if let Some(content) = params.whole("content")? {
        let name = if content["type"] == "video" { "video" } else { "photo" };
        for (from, to) in [(name, name), ("duration", "duration"), ("cover_frame_timestamp", "start_timestamp"), ("is_animation", "is_animation")] {
            if !content[from].is_null() {
                all.insert(to.into(), content[from].clone());
            }
        }
    }
    Ok(Params { all, files: params.files.clone() })
}

pub async fn post(me: &Rc<Account>, params: &Params, user: i64) -> Result<Value, ApiError> {
    let mut params = with_content(params)?;
    params.all.insert("chat_id".into(), user.into());
    send(me, &params).await
}

async fn told(me: &Rc<Account>, params: &Params, chat: i64) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": chat, "random_id": utils::random_id(), "period": params.int("active_period").unwrap_or(DAY_SECONDS), "privacy_rules": rules(me, params).await? });
    for (name, there) in [("post_to_chat_page", "pinned"), ("protect_content", "noforwards")] {
        ask[there] = params.flag(name).into();
    }
    if let Some(areas) = places(params)? {
        ask["media_areas"] = areas;
    }
    if params.get("album_ids").is_some() {
        ask["albums"] = params.ids("album_ids")?.into();
    }
    Ok(ask)
}

pub async fn repost(me: &Rc<Account>, params: &Params, user: i64) -> Result<Value, ApiError> {
    let from = target(me, params, "from_chat_id").await?;
    let id = params.int("from_story_id").ok_or_else(|| ApiError::bad("from_story_id is empty"))?;
    let found = me.call("stories.getStoriesByID", &json!({ "peer": from, "id": [id] })).await.map_err(|e| plainly(e, ""))?;
    let story = found["stories"].as_array().and_then(|s| s.first()).filter(|s| s["_"] == "storyItem").ok_or_else(|| ApiError::bad("story not found"))?;
    let media = forward::same_media(&story["media"]).ok_or_else(|| ApiError::bad("this story cannot be reposted."))?;
    let mut ask = told(me, params, user).await?;
    ask["media"] = media;
    ask["fwd_from_id"] = from.into();
    ask["fwd_from_story"] = id.into();
    let changed = params.all.contains_key("caption");
    let words = if changed { caption(me, params)? } else { json!({ "caption": story["caption"], "entities": story["entities"] }) };
    ask["fwd_modified"] = changed.into();
    ["caption", "entities"].iter().filter(|n| !words[**n].is_null()).for_each(|n| ask[*n] = words[*n].clone());
    let answer = me.call_within("stories.sendStory", &ask, UPLOAD_LIMIT).await.map_err(|e| plainly(e, ""))?;
    made(me, user, &answer, None).await
}

pub async fn forward(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let id = params.int("story_id").ok_or_else(|| ApiError::bad("story_id is empty"))?;
    let story = json!({ "_": "inputMediaStory", "peer": target(me, params, "from_chat_id").await?, "id": id });
    media::sent(me, params, json!({ "media": story }), "story").await
}

fn kind_in(params: &Params) -> Option<&'static str> {
    ["photo", "video"].into_iter().find(|name| params.get(name).is_some() || params.files.given.contains_key(*name))
}

async fn made(me: &Rc<Account>, chat: i64, answer: &Value, id: Option<i64>) -> Result<Value, ApiError> {
    let updates = || answer["updates"].as_array().into_iter().flatten();
    let story = updates().find(|u| u["_"] == "updateStory" && u["story"]["_"] == "storyItem" && id.is_none_or(|id| u["story"]["id"] == id));
    let id = id.or_else(|| updates().find(|u| u["_"] == "updateStoryID")?["id"].as_i64());
    match (story, id) {
        (Some(story), _) => Ok(shown(me, chat, &json!([story["story"]])).swap_remove(0)),
        (None, Some(id)) => by_id(me, chat, &[id]).await?.pop().ok_or_else(|| ApiError::bad("story not found")),
        _ => Err(ApiError::new(500, "Internal Server Error: the story was sent, but Telegram did not describe it.")),
    }
}

pub async fn send(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let kind = kind_in(params).ok_or_else(|| ApiError::bad("photo or video is needed."))?;
    let chat = whose(me, params).await?;
    let mut ask = told(me, params, chat).await?;
    let mut words = caption(me, params)?;
    ["caption", "entities"].iter().for_each(|n| ask[*n] = words[*n].take());
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        ask["media"] = media;
        me.call_within("stories.sendStory", &ask, UPLOAD_LIMIT).await
    };
    let answer = media::attempt(me, kind, kind, params, &chat.into(), false, send).await.map_err(|e| plainly(e, ""))?;
    made(me, chat, &answer, None).await
}

pub async fn change(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let params = &with_content(params)?;
    let (chat, id) = (whose(me, params).await?, story_id(params)?);
    let mut ask = json!({});
    if params.all.get("caption").is_some_and(|c| !c.is_null()) {
        ask = caption(me, params)?;
    }
    ask["peer"] = chat.into();
    ask["id"] = id.into();
    if let Some(areas) = places(params)? {
        ask["media_areas"] = areas;
    }
    if params.get("privacy").is_some() {
        ask["privacy_rules"] = rules(me, params).await?.into();
    }
    let ask = &ask;
    let send = |media: Value| async move {
        let mut ask = ask.clone();
        if !media.is_null() {
            ask["media"] = media;
        }
        me.call_within("stories.editStory", &ask, UPLOAD_LIMIT).await
    };
    let answer = match kind_in(params) {
        Some(kind) => media::attempt(me, kind, kind, params, &chat.into(), false, send).await,
        None => send(Value::Null).await,
    };
    let answer = answer.map_err(|e| if e.text.ends_with("STORY_NOT_MODIFIED") { ApiError::bad("the story is not changed.") } else { plainly(e, "") })?;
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
    let reaction = reactions::wanted_reactions(params)?.into_iter().next().unwrap_or_else(|| json!({ "_": "reactionEmpty" }));
    set(me, "stories.sendReaction", json!({ "peer": target(me, params, "chat_id").await?, "story_id": story_id(params)?, "reaction": reaction })).await
}

pub async fn viewers(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "peer": whose(me, params).await?, "id": story_id(params)?, "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(PAGE) });
    for (name, there) in [("contacts_only", "just_contacts"), ("reactions_first", "reactions_first"), ("forwards_first", "forwards_first")] {
        ask[there] = params.flag(name).into();
    }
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
                shapes::who(&mut out, chat_id_of(&view["peer_id"]).unwrap_or(0), &peers, ["user", "chat"]);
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
            out["reaction"] = shapes::reaction(&view["reaction"]);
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

fn stealth(_: &Rc<Account>, answer: &Value) -> Value {
    let found = answer["updates"].as_array().into_iter().flatten().find(|u| u["_"] == "updateStoriesStealthMode");
    picked(&found.map_or(Value::Null, |u| u["stealth_mode"].clone()), &[("active_until_date", "active_until_date"), ("cooldown_until_date", "cooldown_until_date")])
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "sendstory" => send(me, p).await?,
        "editstory" => change(me, p).await?,
        "deletestory" | "deletestories" => delete(me, p).await?,
        "getstories" => some(me, p).await?,
        "getchatstories" => list(me, p).await?,
        "getactivestories" => active(me, p).await?,
        "pinstories" => pin(me, p, true).await?,
        "unpinstories" => pin(me, p, false).await?,
        "readstories" => read(me, p).await?,
        "setstoryreaction" => react(me, p).await?,
        "getstoryviewers" => viewers(me, p).await?,
        "forwardstory" => forward(me, p).await?,
        _ => return table::run(me, ROWS, method, p).await,
    }))
}
