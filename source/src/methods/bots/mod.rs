// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod business;
pub mod commands;
pub mod ephemeral;
pub mod games;
pub mod inline;
pub mod invoices;
pub mod pages;
pub mod passport;
pub mod talk;
pub mod widgets;

use crate::accounts::{Account, ApiError};
use crate::methods::messages::{edit, rich};
use crate::methods::params::Params;
use crate::methods::table::{self, done, listed, picked, Row};
use crate::shapes::crypto;
use serde_json::{json, Value};
use std::rc::Rc;

pub const ROWS: &[Row] = &[
    Row("getmanagedbottoken", "bots.exportBotToken", "user_id>bot:user revoke==false", |_, a| a["token"].clone()),
    Row("replacemanagedbottoken", "bots.exportBotToken", "user_id>bot:user revoke==true", |_, a| a["token"].clone()),
    Row("getmanagedbotaccesssettings", "bots.getAccessSettings", "user_id>bot:user", access),
    Row("setmanagedbotaccesssettings", "bots.editAccessSettings", "is_access_restricted>restricted:flag user_id>bot:user ?added_user_ids>add_users:users", done),
    Row("getmybots", "bots.getAdminedBots", "", |me, a| listed(a, |u| me.peers.borrow().user(u["id"].as_i64().unwrap_or(0)))),
    Row("createbot", "bots.createBot", "?via_link>via_deeplink:flag name:text username:text manager_bot_id>manager_id:user", |me, a| me.peers.borrow().user(a["id"].as_i64().unwrap_or(0))),
    Row("checkbotusername", "bots.checkUsername", "username:text", |_, a| json!({ "is_free": a == &Value::Bool(true) })),
    Row("setbotsettings", "bots.setBotSettings", "?user_id>bot:user ?supports_inline_queries>inline_mode:flag ?inline_placeholder:text ?supports_inline_location>inline_geo:flag ?inline_feedback_share_denominator>inline_feedback:int ?can_join_groups>nochats:not ?can_read_all_group_messages>chat_history:flag ?can_connect_to_business>business:flag ?can_manage_bots:flag ?supports_guest_queries>guestchat:flag ?supports_join_request_queries>guard:flag ?has_topics_enabled>forum_view:flag ?allows_users_to_create_topics>forum_can_manage_topics:flag ?has_topic_sidebar>forum_sidebar:flag ?can_message_bots>bot_to_bot_communication_mode:flag ?callback_mode:text", |me, a| me.peers.borrow().user(a["id"].as_i64().unwrap_or(0))),
    Row("getwidgetqueryanswer", "messages.getBotWidgetQueryAnswer", "chat_id>peer:chat message_id>msg_id:int query_type=={\"_\":\"widgetQueryTypeData\"} ?data:bytes=\"\"", |_, a| picked(a, &[("data", "result")])),
    Row("getbotprofilewidgetqueryanswer", "bots.getProfileWidgetQueryAnswer", "user_id>bot:user query_type=={\"_\":\"widgetQueryTypeData\"} ?data:bytes=\"\"", |_, a| picked(a, &[("data", "result")])),
    Row("getbotprofilewidgetdata", "bots.getProfileWidgetPublicData", "user_id>bot:user hash==0", |_, a| crypto::tidy(a)),
];

const ONLY_FOR_BOTS: &[Row] = &[
    Row("setuseremojistatus", "bots.updateUserEmojiStatus", "user_id:user ?emoji_status_custom_emoji_id>emoji_status:status={\"_\":\"emojiStatusEmpty\"}", done),
    Row("setbotprofilewidgetdata", "bots.editProfileWidgetData", "public_data:text ?cache_time:int", done),
    Row("setbotprofilewidgetchatdata", "bots.editProfileWidgetChatData", "user_id:user chat_data:text", done),
    Row("verifyuser", "bots.setCustomVerification", "enabled==true user_id>peer:user ?custom_description:words", done),
    Row("verifychat", "bots.setCustomVerification", "enabled==true chat_id>peer:chat ?custom_description:words", done),
    Row("removeuserverification", "bots.setCustomVerification", "user_id>peer:user", done),
    Row("removechatverification", "bots.setCustomVerification", "chat_id>peer:chat", done),
];

fn access(me: &Rc<Account>, answer: &Value) -> Value {
    json!({ "is_access_restricted": answer["restricted"] == true, "added_users": listed(&answer["add_users"], |u| me.peers.borrow().user(u["id"].as_i64().unwrap_or(0))) })
}

pub async fn run(me: &Rc<Account>, method: &str, p: &Params) -> Result<Option<Value>, ApiError> {
    Ok(Some(match method {
        "answercallbackquery" => inline::answer_callback(me, p).await?,
        "answerinlinequery" => inline::answer_inline(me, p).await?,
        "answerprecheckoutquery" => invoices::answer_checkout(me, p).await?,
        "answershippingquery" => invoices::answer_shipping(me, p).await?,
        "answerwidgetquery" => widgets::answer(me, p).await?,
        "editmessagereplymarkup" => edit::buttons(me, p).await?,
        "editmessagewidgetdata" => widgets::edit(me, p).await?,
        "editsharedwidgetdata" => widgets::edit_shared(me, p).await?,
        "sendwidget" => widgets::send(me, p, false).await?,
        "sendsharedwidget" => widgets::send(me, p, true).await?,
        "sendinvoice" => invoices::invoice(me, p).await?,
        "createinvoicelink" => invoices::invoice_link(me, p).await?,
        "refundstarpayment" => invoices::refund(me, p).await?,
        "sendmessagedraft" => rich::draft(me, p, false).await?,
        "sendrichmessagedraft" => rich::draft(me, p, true).await?,
        "setmycommands" => commands::commands(me, p, "set").await?,
        "getmycommands" => commands::commands(me, p, "get").await?,
        "deletemycommands" => commands::commands(me, p, "delete").await?,
        "getmyname" => commands::about(me, p, "name", false).await?,
        "setmyname" => commands::about(me, p, "name", true).await?,
        "getmydescription" => commands::about(me, p, "description", false).await?,
        "setmydescription" => commands::about(me, p, "description", true).await?,
        "getmyshortdescription" => commands::about(me, p, "short_description", false).await?,
        "setmyshortdescription" => commands::about(me, p, "short_description", true).await?,
        "setchatmenubutton" => pages::menu(me, p, true).await?,
        "getchatmenubutton" => pages::menu(me, p, false).await?,
        "setmydefaultadministratorrights" => pages::rights(me, p, true).await?,
        "getmydefaultadministratorrights" => pages::rights(me, p, false).await?,
        "sendgame" => games::game(me, p).await?,
        "setgamescore" => games::score(me, p, true).await?,
        "getgamehighscores" => games::score(me, p, false).await?,
        "answerwebappquery" => pages::web_app(me, p).await?,
        "answerguestquery" => pages::guest(me, p).await?,
        "savepreparedinlinemessage" => pages::prepared(me, p).await?,
        "savepreparedkeyboardbutton" => pages::prepared_button(me, p).await?,
        "setpassportdataerrors" => passport::passport(me, p).await?,
        "answerchatjoinrequestquery" => pages::wish(me, p, false).await?,
        "sendchatjoinrequestwebapp" => pages::wish(me, p, true).await?,
        "editephemeralmessagetext" => ephemeral::ephemeral(me, p, "text").await?,
        "editephemeralmessagecaption" => ephemeral::ephemeral(me, p, "caption").await?,
        "editephemeralmessagemedia" => ephemeral::ephemeral(me, p, "media").await?,
        "editephemeralmessagereplymarkup" => ephemeral::ephemeral(me, p, "buttons").await?,
        "deleteephemeralmessage" => ephemeral::ephemeral(me, p, "delete").await?,
        _ => match table::run(me, ONLY_FOR_BOTS, method, p).await? {
            Some(answer) => answer,
            None => return business::run(me, method, p).await,
        },
    }))
}
