// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod make;
pub mod sets;

use crate::accounts::{Account, ApiError};
use crate::methods::params::Params;
use crate::methods::table::{self, done, listed, picked, Row};
use crate::shapes::file;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getfavoritestickers", "messages.getFavedStickers", "hash==0", stickers),
    Row("addfavoritesticker", "messages.faveSticker", "sticker>id:file unfave==false", done),
    Row("removefavoritesticker", "messages.faveSticker", "sticker>id:file unfave==true", done),
    Row("getrecentstickers", "messages.getRecentStickers", "?is_attached>attached:flag hash==0", stickers),
    Row("addrecentsticker", "messages.saveRecentSticker", "?is_attached>attached:flag sticker>id:file unsave==false", done),
    Row("removerecentsticker", "messages.saveRecentSticker", "?is_attached>attached:flag sticker>id:file unsave==true", done),
    Row("clearrecentstickers", "messages.clearRecentStickers", "?is_attached>attached:flag", done),
    Row("archivestickerset", "messages.installStickerSet", "name>stickerset:set archived==true", done),
    Row("getownedstickersets", "messages.getMyStickers", "?offset_sticker_set_id>offset_id:int=0 ?limit:int=100", |me, a| json!({ "total_count": a["count"], "sticker_sets": sets(me, a) })),
    Row("getfeaturedstickersets", "messages.getFeaturedStickers", "hash==0", sets),
    Row("getsuggestedstickersetname", "stickers.suggestShortName", "title:text", |_, a| json!({ "name": a["short_name"] })),
    Row("searchstickersets", "messages.searchStickerSets", "query>q:text ?exclude_featured:flag hash==0", sets),
    Row("searchemojistickersets", "messages.searchEmojiStickerSets", "query>q:text ?exclude_featured:flag hash==0", sets),
    Row("searchstickers", "messages.searchStickers", "?is_custom_emoji>emojis:flag ?query>q:text=\"\" ?emojis>emoticon:joined=\"\" ?language_codes>lang_code:texts=[] ?offset:int=0 ?limit:int=100 hash==0", found_stickers),
    Row("setstickerpositioninset", "stickers.changeStickerPosition", "sticker:file position:int", done),
    Row("deletestickerfromset", "stickers.removeStickerFromSet", "sticker:file", done),
    Row("setstickeremojilist", "stickers.changeSticker", "sticker:file emoji_list>emoji:joined", done),
    Row("setstickerkeywords", "stickers.changeSticker", "sticker:file ?keywords:words_list=\"\"", done),
    Row("setstickermaskposition", "stickers.changeSticker", "sticker:file ?mask_position>mask_coords:mask={\"_\":\"maskCoords\",\"n\":0,\"x\":0,\"y\":0,\"zoom\":0}", done),
    Row("setstickersettitle", "stickers.renameStickerSet", "name>stickerset:set title:text", done),
    Row("setcustomemojistickersetthumbnail", "stickers.setStickerSetThumb", "name>stickerset:set ?custom_emoji_id>thumb_document_id:int=0", done),
    Row("deletestickerset", "stickers.deleteStickerSet", "name>stickerset:set", done),
];

fn stickers(me: &Rc<Account>, answer: &Value) -> Value {
    answer["stickers"].as_array().into_iter().flatten().filter_map(|d| file::sticker(d, me.id)).collect()
}

fn found_stickers(me: &Rc<Account>, answer: &Value) -> Value {
    let mut out = picked(answer, &[("next_offset", "next_offset")]);
    out["stickers"] = stickers(me, answer);
    out
}

fn sets(_: &Rc<Account>, answer: &Value) -> Value {
    let one = |found: &Value| {
        let mut out = Value::Object(sets::about(&found["set"]));
        out["sticker_set_id"] = found["set"]["id"].to_string().into();
        out
    };
    listed(&answer["sets"], one)
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "getstickerset" => sets::get(me, p).await?,
        "getcustomemojistickers" => sets::custom_emoji(me, p).await?,
        "getforumtopiciconstickers" => sets::topic_icons(me).await?,
        "getmystickersets" => sets::mine(me).await?,
        "addstickerset" => sets::keep(me, p, true).await?,
        "removestickerset" => sets::keep(me, p, false).await?,
        "uploadstickerfile" => make::upload_file(me, p).await?,
        "createnewstickerset" => make::create(me, p).await?,
        "addstickertoset" => make::add(me, p).await?,
        "replacestickerinset" => make::replace(me, p).await?,
        "setstickersetthumbnail" => make::thumbnail(me, p).await?,
        "setstickersetorder" => make::order(me, p).await?,
        _ => return table::run(me, ROWS, method, p).await,
    }))
}
