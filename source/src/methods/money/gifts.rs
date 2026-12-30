// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::payments::{form, invoice_of, pay, pay_invoice, shown_form};
use crate::accounts::peers::chat_id_of;
use crate::accounts::{Account, ApiError};
use crate::methods::errors::plainly;
use crate::methods::messages::media;
use crate::methods::params::{person, target, target_of, Params};
use crate::methods::table::{last_part, listed, picked, put_yes, sent, text_of};
use crate::schema::encode::number;
use crate::shapes::gift::{attributes, gift, price, with_words};
use crate::shapes::{self, file};
use serde_json::{json, Value};
use std::rc::Rc;

pub async fn owned(me: &Rc<Account>, id: &str) -> Result<Value, ApiError> {
    if let Ok(message) = id.parse::<i64>() {
        return Ok(json!({ "_": "inputSavedStarGiftUser", "msg_id": message }));
    }
    if let Some((chat, saved)) = id.rsplit_once('_').filter(|(chat, saved)| chat.parse::<i64>().is_ok() && saved.parse::<i64>().is_ok()) {
        return Ok(json!({ "_": "inputSavedStarGiftChat", "peer": target_of(me, &chat.into()).await?, "saved_id": number(&saved.into()) }));
    }
    Ok(json!({ "_": "inputSavedStarGiftSlug", "slug": last_part(id) }))
}

fn kept(me: &Rc<Account>, chat: Option<i64>, about: &Value) -> Value {
    let is_unique = about["gift"]["_"] == "starGiftUnique";
    let mut out = picked(about, &[
        ("send_date", "date"), ("convert_star_count", "convert_stars"), ("prepaid_upgrade_star_count", "upgrade_stars"), ("unique_gift_number", "gift_num"), ("transfer_star_count", "transfer_stars"),
        ("next_transfer_date", "can_transfer_at"), ("next_resale_date", "can_resell_at"), ("next_crafting_date", "can_craft_at"), ("export_date", "can_export_at"), ("collection_ids", "collection_id"),
        ("prepaid_upgrade_hash", "prepaid_upgrade_hash"), ("drop_original_details_star_count", "drop_original_details_stars"),
    ]);
    out["type"] = if is_unique { "unique" } else { "regular" }.into();
    out["gift"] = gift(&me.peers.borrow(), &about["gift"]);
    match (chat, about["saved_id"].as_i64(), about["msg_id"].as_i64()) {
        (Some(chat), Some(id), _) => out["owned_gift_id"] = format!("{chat}_{id}").into(),
        (_, _, Some(id)) => out["owned_gift_id"] = id.to_string().into(),
        _ => {}
    }
    if let Some(id) = chat_id_of(&about["from_id"]) {
        shapes::who(&mut out, id, &me.peers.borrow(), ["sender_user", "sender_chat"]);
    }
    with_words(&mut out, &about["message"], &me.peers.borrow());
    put_yes(&mut out, about, &[("is_private", "name_hidden"), ("can_be_upgraded", "can_upgrade"), ("was_refunded", "refunded"), ("is_pinned", "pinned_to_top"), ("is_upgrade_separate", "upgrade_separate")]);
    if about["unsaved"] != true {
        out["is_saved"] = true.into();
    }
    if is_unique && about["transfer_stars"].is_i64() {
        out["can_be_transferred"] = true.into();
    }
    out
}

fn collected(me: &Rc<Account>, chat: Option<i64>, answer: &Value) -> Value {
    let mut out = json!({ "total_count": answer["count"], "gifts": listed(&answer["gifts"], |g| kept(me, chat, g)) });
    if let Some(next) = answer["next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    out
}

pub fn mine(me: &Rc<Account>, answer: &Value) -> Value {
    collected(me, None, answer)
}

pub async fn list(me: &Rc<Account>, params: &Params, field: &str) -> Result<Value, ApiError> {
    let chat = if params.get(field).is_some() { Some(target(me, params, field).await?) } else { None };
    let mut ask = json!({ "peer": chat.map_or("me".into(), Value::from), "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(100) });
    for (name, there) in [
        ("exclude_unsaved", "exclude_unsaved"), ("exclude_saved", "exclude_saved"), ("exclude_unlimited", "exclude_unlimited"), ("exclude_limited_upgradable", "exclude_upgradable"),
        ("exclude_limited_non_upgradable", "exclude_unupgradable"), ("exclude_unique", "exclude_unique"), ("exclude_from_blockchain", "exclude_hosted"), ("exclude_without_colors", "peer_color_available"),
        ("sort_by_price", "sort_by_value"),
    ] {
        ask[there] = params.flag(name).into();
    }
    if let Some(id) = params.int("collection_id") {
        ask["collection_id"] = id.into();
    }
    let answer = me.call("payments.getSavedStarGifts", &ask).await.map_err(|e| plainly(e, ""))?;
    Ok(collected(me, chat.filter(|id| *id < 0), &answer))
}

pub fn collection(me: &Rc<Account>, about: &Value) -> Value {
    let mut out = picked(about, &[("collection_id", "collection_id"), ("name", "title"), ("gift_count", "gifts_count")]);
    if about["icon"].is_object() {
        out["icon"] = file::sticker(&about["icon"], me.id).unwrap_or_default();
    }
    out
}

pub fn preview(me: &Rc<Account>, answer: &Value) -> Value {
    let prices = |name: &str| listed(&answer[name], |p| json!({ "date": p["date"], "star_count": p["upgrade_stars"] }));
    let mut out = attributes(&answer["sample_attributes"], me.id);
    out["prices"] = prices("prices");
    out["next_prices"] = prices("next_prices");
    out
}

pub fn variants(me: &Rc<Account>, answer: &Value) -> Value {
    attributes(&answer["attributes"], me.id)
}

pub fn value(_: &Rc<Account>, about: &Value) -> Value {
    let mut out = picked(about, &[
        ("currency", "currency"), ("value", "value"), ("initial_sale_date", "initial_sale_date"), ("initial_sale_star_count", "initial_sale_stars"), ("initial_sale_price", "initial_sale_price"),
        ("last_sale_date", "last_sale_date"), ("last_sale_price", "last_sale_price"), ("minimum_price", "floor_price"), ("average_sale_price", "average_price"), ("telegram_listed_gift_count", "listed_count"),
        ("fragment_listed_gift_count", "fragment_listed_count"), ("fragment_url", "fragment_listed_url"),
    ]);
    out["is_value_average"] = (about["value_is_average"] == true).into();
    out["is_last_sale_on_fragment"] = (about["last_sale_on_fragment"] == true).into();
    out
}

pub fn on_sale(me: &Rc<Account>, answer: &Value) -> Value {
    let mut out = json!({ "total_count": answer["count"], "gifts": listed(&answer["gifts"], |g| gift(&me.peers.borrow(), g)) });
    if answer["attributes"].is_array() {
        out["attributes"] = attributes(&answer["attributes"], me.id);
    }
    if let Some(next) = answer["next_offset"].as_str().filter(|n| !n.is_empty()) {
        out["next_offset"] = next.into();
    }
    out
}

pub fn acquired(me: &Rc<Account>, about: &Value) -> Value {
    let mut out = picked(about, &[("date", "date"), ("star_count", "bid_amount"), ("round", "round"), ("position", "pos"), ("unique_gift_number", "gift_num")]);
    out["receiver"] = me.peers.borrow().chat(chat_id_of(&about["peer"]).unwrap_or(0));
    with_words(&mut out, &about["message"], &me.peers.borrow());
    put_yes(&mut out, about, &[("is_private", "name_hidden")]);
    out
}

fn wanted(me: &Account, about: &Value) -> Result<Value, ApiError> {
    let known = || about["sticker"].as_str().ok_or_else(|| ApiError::bad("sticker of the attribute is empty.")).and_then(|id| media::file_id(me, id)).map(|f| f.id);
    let sticker = || number(&about["sticker_id"]).map_or_else(known, Ok);
    Ok(match about["type"].as_str() {
        Some("model") => json!({ "_": "starGiftAttributeIdModel", "document_id": sticker()? }),
        Some("symbol") => json!({ "_": "starGiftAttributeIdPattern", "document_id": sticker()? }),
        Some("backdrop") => json!({ "_": "starGiftAttributeIdBackdrop", "backdrop_id": about["backdrop_id"] }),
        _ => return Err(ApiError::bad("type of an attribute must be one of: model, symbol, backdrop.")),
    })
}

async fn resale(me: &Rc<Account>, params: &Params) -> Result<Value, ApiError> {
    let mut ask = json!({ "gift_id": gift_id(params)?, "offset": params.text("offset").unwrap_or_default(), "limit": params.limit(100) });
    match params.text("order").as_deref() {
        Some("price") => ask["sort_by_price"] = true.into(),
        Some("number") => ask["sort_by_num"] = true.into(),
        Some("date") | None => {}
        _ => return Err(ApiError::bad("order must be one of: price, number, date.")),
    }
    for (name, there) in [("for_crafting", "for_craft"), ("for_stars", "stars_only"), ("for_toncoins", "ton_only")] {
        ask[there] = params.flag(name).into();
    }
    if let Some(Value::Array(all)) = params.whole("attributes")? {
        ask["attributes"] = all.iter().map(|a| wanted(me, a)).collect::<Result<Vec<_>, _>>()?.into();
    }
    Ok(on_sale(me, &me.call("payments.getResaleStarGifts", &ask).await.map_err(|e| plainly(e, ""))?))
}

pub fn auction_state(me: &Rc<Account>, state: &Value) -> Value {
    let mut out = picked(state, &[
        ("start_date", "start_date"), ("end_date", "end_date"), ("min_bid", "min_bid_amount"), ("next_round_date", "next_round_at"), ("current_round", "current_round"), ("round_count", "total_rounds"),
        ("last_gift_number", "last_gift_num"), ("remaining_count", "gifts_left"), ("average_price", "average_price"), ("telegram_listed_gift_count", "listed_count"),
        ("fragment_listed_gift_count", "fragment_listed_count"), ("fragment_url", "fragment_listed_url"),
    ]);
    out["is_finished"] = (state["_"] == "starGiftAuctionStateFinished").into();
    if state["bid_levels"].is_array() {
        out["bid_levels"] = listed(&state["bid_levels"], |l| json!({ "position": l["pos"], "star_count": l["amount"], "date": l["date"] }));
        out["top_bidders"] = listed(&state["top_bidders"], |id| me.peers.borrow().user(id.as_i64().unwrap_or(0)));
        out["rounds"] = listed(&state["rounds"], |r| json!({ "number": r["num"], "duration": r["duration"] }));
    }
    out
}

pub fn auction_bid(me: &Rc<Account>, state: &Value) -> Value {
    let mut out = picked(state, &[("star_count", "bid_amount"), ("date", "bid_date"), ("next_star_count", "min_bid_amount"), ("acquired_count", "acquired_count")]);
    out["was_returned"] = (state["returned"] == true).into();
    if let Some(id) = chat_id_of(&state["bid_peer"]) {
        out["receiver"] = me.peers.borrow().chat(id);
    }
    out
}

pub fn auction(me: &Rc<Account>, answer: &Value) -> Value {
    json!({ "gift": gift(&me.peers.borrow(), &answer["gift"]), "state": auction_state(me, &answer["state"]), "my_bid": auction_bid(me, &answer["user_state"]) })
}

fn said(me: &Account, params: &Params, invoice: &mut Value) -> Result<(), ApiError> {
    if params.get("text").is_some() {
        let mode = if params.get("text_parse_mode").is_some() { "text_parse_mode" } else { "parse_mode" };
        invoice["message"] = text_of(me, params, "text", mode, if params.get("text_entities").is_some() { "text_entities" } else { "entities" })?;
    }
    Ok(())
}

async fn receiver(me: &Rc<Account>, params: &Params) -> Result<i64, ApiError> {
    if params.get("user_id").is_some() { person(me, params, "user_id").await } else { target(me, params, "chat_id").await }
}

fn gift_id(params: &Params) -> Result<i64, ApiError> {
    params.int("gift_id").ok_or_else(|| ApiError::bad("gift_id is empty"))
}

pub async fn run(me: &Rc<Account>, method: &str, params: &Params) -> Result<Option<Value>, ApiError> {
    paid(me, method, params).await
}

async fn paid(me: &Rc<Account>, method: &str, params: &Params) -> Result<Option<Value>, ApiError> {
    let stars = params.int("star_count").filter(|n| *n > 0);
    let done = async {
        let kept = || async { owned(me, &params.needed("owned_gift_id")?).await };
        Ok(Some(match method {
            "sendgift" => {
                let mut invoice = json!({ "_": "inputInvoiceStarGift", "peer": receiver(me, params).await?, "gift_id": gift_id(params)?, "hide_name": params.flag("is_private"), "include_upgrade": params.flag("pay_for_upgrade") });
                said(me, params, &mut invoice)?;
                pay(me, invoice, stars).await?
            }
            "giftpremiumsubscription" => {
                let months = params.int("month_count").ok_or_else(|| ApiError::bad("month_count is empty"))?;
                let mut invoice = json!({ "_": "inputInvoicePremiumGiftStars", "user_id": person(me, params, "user_id").await?, "months": months });
                said(me, params, &mut invoice)?;
                pay(me, invoice, stars).await?
            }
            "upgradegift" if stars.is_some() => pay(me, json!({ "_": "inputInvoiceStarGiftUpgrade", "stargift": kept().await?, "keep_original_details": params.flag("keep_original_details") }), stars).await?,
            "upgradegift" => {
                let ask = json!({ "stargift": kept().await?, "keep_original_details": params.flag("keep_original_details") });
                sent(me, &me.call("payments.upgradeStarGift", &ask).await.map_err(|e| needs_stars(e))?)
            }
            "transfergift" => {
                let to = target(me, params, "new_owner_chat_id").await?;
                match stars {
                    Some(_) => pay(me, json!({ "_": "inputInvoiceStarGiftTransfer", "stargift": kept().await?, "to_id": to }), stars).await?,
                    None => sent(me, &me.call("payments.transferStarGift", &json!({ "stargift": kept().await?, "to_id": to })).await.map_err(|e| needs_stars(e))?),
                }
            }
            "buyresalegift" => {
                let wanted = price(&params.whole("price")?.unwrap_or(Value::Null))?;
                let to = if params.get("user_id").is_some() || params.get("chat_id").is_some() { receiver(me, params).await? } else { me.id };
                let mut invoice = json!({ "_": "inputInvoiceStarGiftResale", "ton": wanted["_"] == "starsTonAmount", "show_name": params.flag("show_name"), "slug": last_part(&params.needed("gift_name")?), "to_id": to });
                said(me, params, &mut invoice)?;
                pay(me, invoice, wanted["amount"].as_i64()).await?
            }
            "dropgiftoriginaldetails" => pay(me, json!({ "_": "inputInvoiceStarGiftDropOriginalDetails", "stargift": kept().await? }), stars).await?,
            "buygiftupgrade" => pay(me, json!({ "_": "inputInvoiceStarGiftPrepaidUpgrade", "peer": receiver(me, params).await?, "hash": params.needed("prepaid_upgrade_hash")? }), stars).await?,
            "placegiftauctionbid" => {
                let bid = stars.ok_or_else(|| ApiError::bad("star_count is empty"))?;
                let update = params.flag("is_increase");
                let mut invoice = json!({ "_": "inputInvoiceStarGiftAuctionBid", "hide_name": params.flag("is_private"), "update_bid": update, "gift_id": gift_id(params)?, "bid_amount": bid });
                if !update {
                    let to_other = params.get("user_id").is_some() || params.get("chat_id").is_some();
                    invoice["peer"] = if to_other { receiver(me, params).await? } else { me.id }.into();
                }
                said(me, params, &mut invoice)?;
                pay(me, invoice, None).await?
            }
            "transferbusinessaccountstars" => {
                let bill = json!({ "_": "inputInvoiceBusinessBotTransferStars", "bot": "me", "stars": stars.ok_or_else(|| ApiError::bad("star_count is empty"))? });
                pay(me, bill, None).await.map(|_| Value::Bool(true))?
            }
            "getpaymentform" => shown_form(me, &form(me, &invoice_of(me, params).await?).await?),
            "payinvoice" => match pay_invoice(me, params).await? {
                answer if answer["message_id"].is_i64() => json!({ "message": answer }),
                answer if answer.is_object() => answer,
                _ => json!({}),
            },
            "getgiftauction" => {
                let which = match (params.int("gift_id"), params.text("auction_name")) {
                    (Some(id), _) => json!({ "_": "inputStarGiftAuction", "gift_id": id }),
                    (None, Some(name)) => json!({ "_": "inputStarGiftAuctionSlug", "slug": last_part(&name) }),
                    _ => return Err(ApiError::bad("gift_id or auction_name is needed.")),
                };
                auction(me, &me.call("payments.getStarGiftAuctionState", &json!({ "auction": which, "version": 0 })).await.map_err(|e| plainly(e, ""))?)
            }
            "searchresalegifts" => resale(me, params).await?,
            "getusergifts" => list(me, params, "user_id").await?,
            "getchatgifts" => list(me, params, "chat_id").await?,
            "getmygifts" | "getbusinessaccountgifts" => list(me, params, "").await?,
            _ => return Ok(None),
        }))
    };
    done.await
}

fn needs_stars(e: ApiError) -> ApiError {
    if e.text.ends_with("PAYMENT_REQUIRED") {
        return ApiError::bad("this must be paid; give the price in star_count.").like(&e);
    }
    plainly(e, "")
}
