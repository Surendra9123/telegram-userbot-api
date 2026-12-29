// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::recent::Recent;
use super::reply::replied;
use super::poll::{task, words};
use super::{crypto, file, gift, query, Out};
use crate::accounts::peers::{chat_id_of, Peers, CHANNEL_BASE};
use crate::files::id::Place;
use crate::methods::chats::topics;
use crate::methods::table::{listed, picked, put_yes};
use serde_json::{json, Value};

const PLAIN: [(&str, &str); 4] = [
    ("messageActionScreenshotTaken", "screenshot_taken"),
    ("messageActionContactSignUp", "contact_registered"),
    ("messageActionHistoryClear", "history_cleared"),
    ("messageActionNoPaidMessagesTokenUsed", "paid_messages_waived"),
];
const PASSPORT: [(&str, &str); 13] = [
    ("PersonalDetails", "personal_details"),
    ("Passport", "passport"),
    ("DriverLicense", "driver_license"),
    ("IdentityCard", "identity_card"),
    ("InternalPassport", "internal_passport"),
    ("Address", "address"),
    ("UtilityBill", "utility_bill"),
    ("BankStatement", "bank_statement"),
    ("RentalAgreement", "rental_agreement"),
    ("PassportRegistration", "passport_registration"),
    ("TemporaryRegistration", "temporary_registration"),
    ("Phone", "phone_number"),
    ("Email", "email"),
];

pub fn giveaway(media: &Value, peers: &Peers) -> Value {
    let mut out = picked(media, &[
        ("winners_selection_date", "until_date"), ("winner_count", "quantity"), ("prize_description", "prize_description"), ("country_codes", "countries_iso2"), ("prize_star_count", "stars"),
        ("premium_subscription_month_count", "months"),
    ]);
    out["chats"] = listed(&media["channels"], |id| peers.chat(-CHANNEL_BASE - id.as_i64().unwrap_or(0)));
    put_yes(&mut out, media, &[("only_new_members", "only_new_subscribers"), ("has_public_winners", "winners_are_visible")]);
    out
}

pub fn winners(media: &Value, peers: &Peers) -> Value {
    let mut out = picked(media, &[
        ("giveaway_message_id", "launch_msg_id"), ("winners_selection_date", "until_date"), ("winner_count", "winners_count"), ("additional_chat_count", "additional_peers_count"), ("prize_star_count", "stars"),
        ("premium_subscription_month_count", "months"), ("unclaimed_prize_count", "unclaimed_count"), ("prize_description", "prize_description"),
    ]);
    out["chat"] = peers.chat(-CHANNEL_BASE - media["channel_id"].as_i64().unwrap_or(0));
    out["winners"] = listed(&media["winners"], |id| peers.user(id.as_i64().unwrap_or(0)));
    put_yes(&mut out, media, &[("only_new_members", "only_new_subscribers"), ("was_refunded", "refunded")]);
    out
}

fn background(paper: &Value, place: Place) -> Value {
    let look = &paper["settings"];
    let color = |name: &str| look[name].as_i64();
    let fill = || match (color("background_color").unwrap_or(0), color("second_background_color"), color("third_background_color")) {
        (one, Some(two), Some(three)) => {
            let all: Vec<i64> = [one, two, three].into_iter().chain(color("fourth_background_color")).collect();
            json!({ "type": "freeform_gradient", "colors": all })
        }
        (one, Some(two), None) if one != two => json!({ "type": "gradient", "top_color": one, "bottom_color": two, "rotation_angle": look["rotation"].as_i64().unwrap_or(0) }),
        (one, ..) => json!({ "type": "solid", "color": one }),
    };
    if look["emoticon"].is_string() {
        return json!({ "type": "chat_theme", "theme_name": look["emoticon"] });
    }
    let strength = look["intensity"].as_i64().unwrap_or(0);
    let picture = file::document(&paper["document"], "document", place);
    let mut out = match picture {
        Some(picture) if paper["pattern"] == true => {
            let mut out = json!({ "type": "pattern", "document": picture, "fill": fill(), "intensity": strength.abs() });
            if strength < 0 {
                out["is_inverted"] = true.into();
            }
            out
        }
        Some(picture) => json!({ "type": "wallpaper", "document": picture, "dark_theme_dimming": strength.max(0) }),
        None => json!({ "type": "fill", "fill": fill(), "dark_theme_dimming": strength.max(0) }),
    };
    put_yes(&mut out, look, &[("is_blurred", "blur"), ("is_moving", "motion")]);
    out
}

fn passport(action: &Value) -> Value {
    let secret = &action["credentials"];
    let file = |f: &Value| json!({ "file_unique_id": f["id"].to_string(), "file_size": f["size"], "file_date": f["date"] });
    let one = |v: &Value| {
        let name = v["type"]["_"].as_str().and_then(|n| n.strip_prefix("secureValueType")).unwrap_or("");
        let mut out = picked(v, &[("data", "data.data"), ("phone_number", "plain_data.phone"), ("email", "plain_data.email"), ("hash", "hash")]);
        out["type"] = PASSPORT.iter().find(|p| p.0 == name).map_or(name, |p| p.1).into();
        for name in ["front_side", "reverse_side", "selfie"] {
            if v[name].is_object() {
                out[name] = file(&v[name]);
            }
        }
        for name in ["files", "translation"] {
            if v[name].is_array() {
                out[name] = listed(&v[name], file);
            }
        }
        out
    };
    json!({ "data": listed(&action["values"], one), "credentials": { "data": secret["data"], "hash": secret["hash"], "secret": secret["secret"] } })
}

fn premium(action: &Value, peers: &Peers) -> Value {
    let mut out = picked(action, &[
        ("currency", "currency"), ("amount", "amount"), ("cryptocurrency", "crypto_currency"), ("cryptocurrency_amount", "crypto_amount"), ("day_count", "days"), ("code", "slug"),
    ]);
    gift::with_words(&mut out, &action["message"], peers);
    if let Some(chat) = chat_id_of(&action["boost_peer"]) {
        out["boosted_chat"] = peers.chat(chat);
    }
    put_yes(&mut out, action, &[("is_from_giveaway", "via_giveaway"), ("is_unclaimed", "unclaimed")]);
    out
}

fn call_of(action: &Value, peers: &Peers) -> Value {
    let reason = action["reason"]["_"].as_str().and_then(|n| n.strip_prefix("phoneCallDiscardReason")).map(str::to_lowercase);
    let mut out = json!({ "call_id": action["call_id"].to_string(), "is_video": action["video"] == true });
    if let Some(reason) = reason.or_else(|| (action["missed"] == true).then(|| "missed".into())) {
        out["reason"] = reason.into();
    }
    if action["duration"].is_i64() {
        out["duration"] = action["duration"].clone();
    }
    if action["_"] == "messageActionConferenceCall" {
        out["is_group"] = true.into();
        out["is_active"] = (action["active"] == true).into();
        out["other_members"] = listed(&action["other_participants"], |p| peers.chat(chat_id_of(p).unwrap_or(0)));
    }
    out
}

fn deal(action: &Value, peers: &Peers) -> (&'static str, Value) {
    match action["_"].as_str().unwrap_or("") {
        "messageActionSuggestedPostApproval" => {
            let mut out = json!({});
            if action["price"].is_object() {
                out["price"] = gift::price_in(&action["price"]);
            }
            if action["rejected"] == true {
                let mut out = json!({});
                if action["reject_comment"].as_str().is_some_and(|c| !c.is_empty()) {
                    out["comment"] = action["reject_comment"].clone();
                }
                return ("suggested_post_declined", out);
            }
            if action["balance_too_low"] == true {
                return ("suggested_post_approval_failed", out);
            }
            out["send_date"] = action["schedule_date"].as_i64().unwrap_or(0).into();
            ("suggested_post_approved", out)
        }
        "messageActionSuggestedPostSuccess" => {
            let price = gift::price_in(&action["price"]);
            let mut out = json!({ "currency": price["currency"] });
            if price["currency"] == "TON" {
                out["amount"] = price["amount"].clone();
            } else {
                out["star_amount"] = json!({ "amount": price["amount"], "nanostar_amount": action["price"]["nanos"].as_i64().unwrap_or(0) });
            }
            ("suggested_post_paid", out)
        }
        "messageActionSuggestedPostRefund" => ("suggested_post_refunded", json!({ "reason": if action["payer_initiated"] == true { "payment_refunded" } else { "post_deleted" } })),
        "messageActionStarGiftPurchaseOffer" => {
            let state = if action["accepted"] == true { "accepted" } else if action["declined"] == true { "rejected" } else { "pending" };
            ("gift_purchase_offer", json!({ "gift": gift::gift(peers, &action["gift"]), "price": gift::price_in(&action["price"]), "state": state, "expiration_date": action["expires_at"] }))
        }
        _ => ("gift_purchase_offer_rejected", json!({ "gift": gift::gift(peers, &action["gift"]), "price": gift::price_in(&action["price"]), "was_expired": action["expired"] == true })),
    }
}

fn community(id: &Value, peers: &Peers) -> Value {
    let id = -CHANNEL_BASE - id.as_i64().unwrap_or(0);
    json!({ "id": id, "name": peers.chat(id)["title"].as_str().unwrap_or("") })
}

pub fn add_action(out: &mut Out, message: &Value, chat: i64, sender: Option<i64>, peers: &Peers, recent: &Recent) {
    let action = &message["action"];
    let name = action["_"].as_str().unwrap_or("");
    let people = |ids: &mut dyn Iterator<Item = i64>| Value::from(ids.map(|id| peers.user(id)).collect::<Vec<_>>());
    let with = |mut about: Value, name: &str| {
        if let Some(id) = message["reply_to"]["reply_to_msg_id"].as_i64() {
            about[name] = replied(id, chat, peers, recent);
        }
        about
    };
    match name {
        "messageActionChatAddUser" => out.put("new_chat_members", people(&mut action["users"].as_array().into_iter().flatten().filter_map(Value::as_i64))),
        "messageActionChatJoinedByLink" | "messageActionChatJoinedByRequest" => out.put("new_chat_members", people(&mut sender.into_iter())),
        "messageActionChatDeleteUser" => out.put("left_chat_member", peers.user(action["user_id"].as_i64().unwrap_or(0))),
        "messageActionChatEditTitle" => out.copy("new_chat_title", action, "title"),
        "messageActionChatDeletePhoto" => out.put("delete_chat_photo", true),
        "messageActionChatCreate" => out.put("group_chat_created", true),
        "messageActionChannelCreate" if message["post"] == true => out.put("channel_chat_created", true),
        "messageActionChannelCreate" => out.put("supergroup_chat_created", true),
        "messageActionChatMigrateTo" => out.put("migrate_to_chat_id", -CHANNEL_BASE - action["channel_id"].as_i64().unwrap_or(0)),
        "messageActionChannelMigrateFrom" => out.put("migrate_from_chat_id", -action["chat_id"].as_i64().unwrap_or(0)),
        "messageActionChatEditPhoto" => out.put("new_chat_photo", file::photo(&action["photo"], Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() })),
        "messageActionSetMessagesTTL" => out.put("message_auto_delete_timer_changed", json!({ "message_auto_delete_time": action["period"] })),
        "messageActionTopicCreate" => out.put("forum_topic_created", topics::icon(action)),
        "messageActionTopicEdit" => {
            for (name, on, off) in [("closed", "forum_topic_closed", "forum_topic_reopened"), ("hidden", "general_forum_topic_hidden", "general_forum_topic_unhidden")] {
                if let Some(yes) = action[name].as_bool() {
                    out.put(if yes { on } else { off }, json!({}));
                }
            }
            if action["title"].is_string() || action["icon_emoji_id"].is_i64() {
                out.put("forum_topic_edited", topics::icon(action));
            }
        }
        "messageActionGroupCall" if action["duration"].is_i64() => out.put("video_chat_ended", json!({ "duration": action["duration"] })),
        "messageActionGroupCall" => out.put("video_chat_started", json!({})),
        "messageActionGroupCallScheduled" => out.put("video_chat_scheduled", json!({ "start_date": action["schedule_date"] })),
        "messageActionBoostApply" => out.put("boost_added", json!({ "boost_count": action["boosts"] })),
        "messageActionPaymentSentMe" | "messageActionPaymentSent" => out.put("successful_payment", query::payment(action)),
        "messageActionPaymentRefunded" => out.put("refunded_payment", query::payment(action)),
        "messageActionWebViewDataSentMe" => out.put("web_app_data", json!({ "data": action["data"], "button_text": action["text"] })),
        "messageActionRequestedPeerSentMe" => {
            if let Some((name, about)) = query::shared(action) {
                out.put(name, about);
            }
        }
        "messageActionBotAllowed" => {
            let mut about = json!({});
            for (name, there) in [("from_request", "from_request"), ("from_attachment_menu", "attach_menu")] {
                if action[there] == true {
                    about[name] = true.into();
                }
            }
            if action["app"]["title"].is_string() {
                about["web_app_name"] = action["app"]["title"].clone();
            }
            out.copy("connected_website", action, "domain");
            if action["domain"].is_null() {
                out.put("write_access_allowed", about);
            }
        }
        "messageActionGramTransfer" => out.put("ton_wallet_transfer", crypto::transfer(action)),
        "messageActionWalletTonConnectRequest" => out.put("ton_connect_request", crypto::request(action)),
        "messageActionGiftTon" => out.put("gifted_ton", crypto::given_in_crypto(action)),
        "messageActionGiftStars" => out.put("gifted_stars", crypto::given_in_crypto(action)),
        "messageActionStarGift" | "messageActionStarGiftUnique" => {
            let (name, about) = gift::received(&message["id"], action, peers);
            out.put(name, about);
        }
        "messageActionGeoProximityReached" => {
            let person = |name: &str| peers.user(chat_id_of(&action[name]).unwrap_or(0));
            out.put("proximity_alert_triggered", json!({ "traveler": person("from_id"), "watcher": person("to_id"), "distance": action["distance"] }));
        }
        "messageActionInviteToGroupCall" => out.put("video_chat_participants_invited", json!({ "users": people(&mut action["users"].as_array().into_iter().flatten().filter_map(Value::as_i64)) })),
        "messageActionSetChatWallPaper" => {
            let place = Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() };
            out.put("chat_background_set", json!({ "type": background(&action["wallpaper"], place) }));
        }
        "messageActionSetChatTheme" => out.put("chat_theme_set", if action["theme"]["gift"].is_object() { json!({ "gift": gift::gift(peers, &action["theme"]["gift"]) }) } else { json!({ "emoji": action["theme"]["emoticon"] }) }),
        "messageActionGiveawayLaunch" => out.put("giveaway_created", picked(action, &[("prize_star_count", "stars")])),
        "messageActionGiveawayResults" => {
            let mut about = json!({ "winner_count": action["winners_count"], "unclaimed_prize_count": action["unclaimed_count"] });
            put_yes(&mut about, action, &[("is_star_giveaway", "stars")]);
            out.put("giveaway_completed", with(about, "giveaway_message"));
        }
        "messageActionPaidMessagesPrice" if peers.chat(chat)["type"] == "channel" => {
            out.put("direct_message_price_changed", json!({ "are_direct_messages_enabled": action["broadcast_messages_allowed"] == true, "direct_message_star_count": action["stars"] }));
        }
        "messageActionPaidMessagesPrice" => out.put("paid_message_price_changed", json!({ "paid_message_star_count": action["stars"] })),
        "messageActionPaidMessagesRefunded" => out.put("paid_messages_refunded", json!({ "message_count": action["count"], "star_count": action["stars"] })),
        "messageActionTodoCompletions" => {
            let about = json!({ "marked_as_done_task_ids": action["completed"], "marked_as_not_done_task_ids": action["incompleted"] });
            out.put("checklist_tasks_done", with(about, "checklist_message"));
        }
        "messageActionTodoAppendTasks" => out.put("checklist_tasks_added", with(json!({ "tasks": listed(&action["list"], |item| task(item, peers).into()) }), "checklist_message")),
        "messageActionSuggestedPostApproval" | "messageActionSuggestedPostSuccess" | "messageActionSuggestedPostRefund" => {
            let (name, about) = deal(action, peers);
            out.put(name, with(about, "suggested_post_message"));
        }
        "messageActionStarGiftPurchaseOffer" | "messageActionStarGiftPurchaseOfferDeclined" => {
            let (name, about) = deal(action, peers);
            out.put(name, about);
        }
        "messageActionNewCreatorPending" => out.put("chat_owner_left", json!({ "new_owner": peers.user(action["new_creator_id"].as_i64().unwrap_or(0)) })),
        "messageActionChangeCreator" => out.put("chat_owner_changed", json!({ "new_owner": peers.user(action["new_creator_id"].as_i64().unwrap_or(0)) })),
        "messageActionPollAppendAnswer" | "messageActionPollDeleteAnswer" => {
            let mut about = serde_json::Map::from_iter([("option_persistent_id".to_string(), action["answer"]["option"].clone())]);
            words(&mut about, "option_text", "option_text_entities", &action["answer"]["text"], peers);
            out.put(if name == "messageActionPollAppendAnswer" { "poll_option_added" } else { "poll_option_deleted" }, with(about.into(), "poll_message"));
        }
        "messageActionManagedBotCreated" => out.put("managed_bot_created", json!({ "bot": peers.user(action["bot_id"].as_i64().unwrap_or(0)) })),
        "messageActionChangeCommunity" if action["community_id"].is_i64() => out.put("community_chat_added", json!({ "community": community(&action["community_id"], peers) })),
        "messageActionChangeCommunity" => out.put("community_chat_removed", json!({})),
        "messageActionChatJoinedViaCommunity" => out.put("community_chat_joined", json!({ "community": community(&action["community_id"], peers) })),
        "messageActionGameScore" => out.put("game_score", with(json!({ "score": action["score"] }), "game_message")),
        "messageActionSecureValuesSentMe" => out.put("passport_data", passport(action)),
        "messageActionGiftPremium" => out.put("gifted_premium", premium(action, peers)),
        "messageActionGiftCode" => out.put("gift_code", premium(action, peers)),
        "messageActionPrizeStars" => {
            let mut about = picked(action, &[("star_count", "stars"), ("transaction_id", "transaction_id"), ("giveaway_message_id", "giveaway_msg_id")]);
            about["boosted_chat"] = peers.chat(chat_id_of(&action["boost_peer"]).unwrap_or(0));
            put_yes(&mut about, action, &[("is_unclaimed", "unclaimed")]);
            out.put("giveaway_prize_stars", about);
        }
        "messageActionPhoneCall" | "messageActionConferenceCall" => out.put("phone_call", call_of(action, peers)),
        "messageActionSuggestProfilePhoto" => {
            let place = Place { account: peers.me, chat, message: message["id"].as_i64().unwrap_or(0), ..Place::default() };
            out.put("suggested_profile_photo", file::photo(&action["photo"], place));
        }
        "messageActionSuggestBirthday" => out.put("suggested_birthday", picked(&action["birthday"], &[("day", "day"), ("month", "month"), ("year", "year")])),
        "messageActionCustomAction" => out.copy("custom_action", action, "message"),
        "messageActionNoForwardsToggle" => out.put("protected_content_changed", json!({ "old_has_protected_content": action["prev_value"], "new_has_protected_content": action["new_value"] })),
        "messageActionNoForwardsRequest" => {
            let about = json!({ "old_has_protected_content": action["prev_value"], "new_has_protected_content": action["new_value"], "is_expired": action["expired"] == true });
            out.put("protected_content_requested", about);
        }
        "messageActionPinMessage" => out.put("pinned_message", replied(message["reply_to"]["reply_to_msg_id"].as_i64().unwrap_or(0), chat, peers, recent)),
        other => {
            if let Some((_, plain)) = PLAIN.iter().find(|p| p.0 == other) {
                out.put(plain, json!({}));
            }
        }
    }
    out.put("service_type", name.strip_prefix("messageAction").unwrap_or(name));
}
