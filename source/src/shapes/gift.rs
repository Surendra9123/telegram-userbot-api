// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::file;
use crate::accounts::peers::{chat_id_of, Peers};
use crate::accounts::ApiError;
use crate::methods::table::{listed, picked, put_yes, words};
use crate::schema::encode::number;
use crate::shapes;
use serde_json::{json, Value};

const ACCEPTED: [(&str, &str); 5] = [
    ("unlimited_gifts", "disallow_unlimited_stargifts"),
    ("limited_gifts", "disallow_limited_stargifts"),
    ("unique_gifts", "disallow_unique_stargifts"),
    ("premium_subscription", "disallow_premium_gifts"),
    ("gifts_from_channels", "disallow_stargifts_from_channels"),
];

const RARITY: [&str; 4] = ["uncommon", "rare", "epic", "legendary"];

pub fn accepted(disallowed: &Value) -> Value {
    let mut out = json!({});
    ACCEPTED.iter().for_each(|(name, there)| out[*name] = (disallowed[*there] != true).into());
    out
}

pub fn disallowed(given: &Value) -> Value {
    let mut out = json!({ "_": "disallowedGiftsSettings" });
    ACCEPTED.iter().filter(|(name, _)| given[*name] == false).for_each(|(_, there)| out[*there] = true.into());
    out
}

pub fn colors(from: &Value) -> Value {
    json!({ "center_color": from["center_color"], "edge_color": from["edge_color"], "symbol_color": from["pattern_color"], "text_color": from["text_color"] })
}

pub fn price(given: &Value) -> Result<Value, ApiError> {
    let amount = number(&given["amount"]).filter(|n| *n >= 0).ok_or_else(|| ApiError::bad("a price needs currency and amount"))?;
    match given["currency"].as_str() {
        Some("XTR") | None => Ok(json!({ "_": "starsAmount", "amount": amount, "nanos": 0 })),
        Some("TON") => Ok(json!({ "_": "starsTonAmount", "amount": amount })),
        _ => Err(ApiError::bad("currency of a price must be XTR or TON")),
    }
}

pub fn price_in(amount: &Value) -> Value {
    json!({ "currency": if amount["_"] == "starsTonAmount" { "TON" } else { "XTR" }, "amount": amount["amount"] })
}

fn attribute(about: &Value, account: i64) -> Value {
    let kind = about["_"].as_str().and_then(|n| n.strip_prefix("starGiftAttribute")).unwrap_or("");
    let mut out = picked(about, &[("name", "name"), ("rarity_per_mille", "rarity.permille"), ("backdrop_id", "backdrop_id")]);
    if let Some(rarity) = about["rarity"]["_"].as_str().map(str::to_lowercase) {
        if let Some(name) = RARITY.iter().find(|r| rarity.ends_with(*r)) {
            out["rarity"] = (*name).into();
        }
        if out["rarity_per_mille"].is_null() {
            out["rarity_per_mille"] = 0.into();
        }
    }
    if about["document"].is_object() {
        out["sticker"] = file::sticker(&about["document"], account).unwrap_or_default();
    }
    if kind == "Backdrop" {
        out["colors"] = colors(about);
    }
    if about["crafted"] == true {
        out["is_crafted"] = true.into();
    }
    out
}

pub fn attributes(all: &Value, account: i64) -> Value {
    let of = |kind: &str| all.as_array().into_iter().flatten().filter(|a| a["_"] == kind).map(|a| attribute(a, account)).collect::<Value>();
    json!({ "models": of("starGiftAttributeModel"), "symbols": of("starGiftAttributePattern"), "backdrops": of("starGiftAttributeBackdrop") })
}

fn unique(peers: &Peers, gift: &Value) -> Value {
    let mut out = picked(gift, &[
        ("gift_id", "gift_id#"), ("base_name", "title"), ("name", "slug"), ("number", "num"), ("owner_name", "owner_name"), ("owner_address", "owner_address"), ("gift_address", "gift_address"),
        ("issued_count", "availability_issued"), ("total_count", "availability_total"), ("value_currency", "value_currency"), ("value_amount", "value_amount"), ("crafting_chance_per_mille", "craft_chance_permille"),
    ]);
    for about in gift["attributes"].as_array().into_iter().flatten() {
        match about["_"].as_str() {
            Some("starGiftAttributeModel") => out["model"] = attribute(about, peers.me),
            Some("starGiftAttributePattern") => out["symbol"] = attribute(about, peers.me),
            Some("starGiftAttributeBackdrop") => out["backdrop"] = attribute(about, peers.me),
            Some("starGiftAttributeOriginalDetails") => {
                let mut details = words(&about["message"], peers);
                details["date"] = about["date"].clone();
                shapes::who(&mut details, chat_id_of(&about["recipient_id"]).unwrap_or(0), peers, ["receiver_user", "receiver_chat"]);
                if let Some(id) = chat_id_of(&about["sender_id"]) {
                    shapes::who(&mut details, id, peers, ["sender_user", "sender_chat"]);
                }
                out["original_details"] = details;
            }
            _ => {}
        }
    }
    put_yes(&mut out, gift, &[("is_premium", "require_premium"), ("is_burned", "burned"), ("is_crafted", "crafted"), ("is_theme_available", "theme_available"), ("is_resale_for_ton_only", "resale_ton_only")]);
    if gift["gift_address"].is_string() {
        out["is_from_blockchain"] = true.into();
    }
    let color = &gift["peer_color"];
    if color["_"] == "peerColorCollectible" {
        out["colors"] = json!({
            "model_custom_emoji_id": color["gift_emoji_id"].to_string(), "symbol_custom_emoji_id": color["background_emoji_id"].to_string(),
            "light_theme_main_color": color["accent_color"], "light_theme_other_colors": color["colors"],
            "dark_theme_main_color": if color["dark_accent_color"].is_null() { &color["accent_color"] } else { &color["dark_accent_color"] },
            "dark_theme_other_colors": if color["dark_colors"].is_null() { &color["colors"] } else { &color["dark_colors"] },
        });
        out["collectible_id"] = color["collectible_id"].to_string().into();
    }
    if let Some(id) = chat_id_of(&gift["released_by"]) {
        out["publisher_chat"] = peers.chat(id);
    }
    if let Some(id) = chat_id_of(&gift["owner_id"]) {
        shapes::who(&mut out, id, peers, ["owner_user", "owner_chat"]);
    }
    if gift["resell_amount"].is_array() {
        out["resale_prices"] = listed(&gift["resell_amount"], price_in);
    }
    out
}

pub fn gift(peers: &Peers, gift: &Value) -> Value {
    if gift["_"] == "starGiftUnique" {
        return unique(peers, gift);
    }
    let mut out = picked(gift, &[
        ("id", "id#"), ("star_count", "stars"), ("upgrade_star_count", "upgrade_stars"), ("total_count", "availability_total"), ("remaining_count", "availability_remains"),
        ("personal_total_count", "per_user_total"), ("personal_remaining_count", "per_user_remains"), ("unique_gift_variant_count", "upgrade_variants"), ("title", "title"),
        ("convert_star_count", "convert_stars"), ("resale_count", "availability_resale"), ("min_resale_star_count", "resell_min_stars"), ("first_sale_date", "first_sale_date"),
        ("last_sale_date", "last_sale_date"), ("locked_until_date", "locked_until_date"), ("auction_name", "auction_slug"), ("gifts_per_round", "gifts_per_round"), ("auction_start_date", "auction_start_date"),
    ]);
    out["sticker"] = file::sticker(&gift["sticker"], peers.me).unwrap_or_default();
    put_yes(&mut out, gift, &[("is_premium", "require_premium"), ("has_colors", "peer_color_available"), ("is_sold_out", "sold_out"), ("is_for_birthday", "birthday"), ("is_auction", "auction"), ("is_new", "new")]);
    if gift["background"].is_object() {
        out["background"] = picked(&gift["background"], &[("center_color", "center_color"), ("edge_color", "edge_color"), ("text_color", "text_color")]);
    }
    if let Some(id) = chat_id_of(&gift["released_by"]) {
        out["publisher_chat"] = peers.chat(id);
    }
    out
}

pub fn with_words(out: &mut Value, message: &Value, peers: &Peers) {
    if message["text"].as_str().is_some_and(|t| !t.is_empty()) {
        let said = words(message, peers);
        said.as_object().into_iter().flatten().for_each(|(name, value)| out[name] = value.clone());
    }
}

pub fn received(me: &Value, action: &Value, peers: &Peers) -> (&'static str, Value) {
    let owned_id = |message: &Value| match (chat_id_of(&action["peer"]).filter(|id| *id < 0), action["saved_id"].as_i64()) {
        (Some(chat), Some(id)) => format!("{chat}_{id}"),
        _ => message.to_string(),
    };
    let message = if action["gift_msg_id"].is_i64() { &action["gift_msg_id"] } else { me };
    if action["gift"]["_"] == "starGiftUnique" {
        let origin = match () {
            _ if action["upgrade"] == true => "upgrade",
            _ if action["resale_amount"].is_object() && action["from_offer"] != true => "resale",
            _ if action["from_offer"] == true => "offer",
            _ if action["craft"] == true => "craft",
            _ if action["assigned"] == true => "blockchain",
            _ if action["prepaid_upgrade"] == true => "gifted_upgrade",
            _ => "transfer",
        };
        let mut out = picked(action, &[("transfer_star_count", "transfer_stars"), ("next_transfer_date", "can_transfer_at"), ("next_resale_date", "can_resell_at"), ("export_date", "can_export_at")]);
        out["gift"] = gift(peers, &action["gift"]);
        out["origin"] = origin.into();
        out["owned_gift_id"] = owned_id(message).into();
        with_words(&mut out, &action["message"], peers);
        put_yes(&mut out, action, &[("is_private", "name_hidden"), ("is_saved", "saved"), ("was_refunded", "refunded")]);
        if action["resale_amount"].is_object() {
            out["last_resale_currency"] = price_in(&action["resale_amount"])["currency"].take();
            out["last_resale_amount"] = action["resale_amount"]["amount"].clone();
        }
        return ("unique_gift", out);
    }
    let mut out = picked(action, &[("convert_star_count", "convert_stars"), ("prepaid_upgrade_star_count", "upgrade_stars"), ("unique_gift_number", "gift_num"), ("prepaid_upgrade_hash", "prepaid_upgrade_hash")]);
    out["gift"] = gift(peers, &action["gift"]);
    out["owned_gift_id"] = owned_id(message).into();
    with_words(&mut out, &action["message"], peers);
    put_yes(&mut out, action, &[
        ("is_private", "name_hidden"), ("can_be_upgraded", "can_upgrade"), ("is_upgrade_separate", "upgrade_separate"), ("is_saved", "saved"), ("was_converted", "converted"), ("was_upgraded", "upgraded"),
        ("was_refunded", "refunded"), ("is_from_auction", "auction_acquired"),
    ]);
    (if action["prepaid_upgrade"] == true { "gift_upgrade_sent" } else { "gift" }, out)
}
