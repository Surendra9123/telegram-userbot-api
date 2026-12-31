// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::pattern::Pattern;
use crate::accounts::ApiError;
use crate::constants::updates::{DEEPEST_RULE, TEXT_FIELDS};
use crate::schema::encode::number;
use serde_json::{json, Map, Value};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Answer {
    No,
    Ask,
    Yes,
}

type Path = Vec<Box<str>>;

struct Shared {
    rule: Rule,
    seen: Cell<(u64, Answer)>,
}

enum Rule {
    There(Path),
    In(Path, Vec<Value>),
    Who(Path, HashSet<i64>, HashSet<String>, bool),
    Mine,
    Command(Vec<String>, Vec<String>),
    Contains(Vec<String>),
    Pattern(Option<Pattern>),
    And(Vec<Rc<Shared>>),
    Or(Vec<Rc<Shared>>),
    Not(Rc<Shared>),
    Ask,
}

pub struct Action {
    pub method: String,
    pub params: Map<String, Value>,
}

thread_local! {
    static RULES: RefCell<HashMap<String, Weak<Shared>>> = RefCell::default();
    static HANDLERS: RefCell<HashMap<String, Weak<Handler>>> = RefCell::default();
    static ROUND: Cell<u64> = const { Cell::new(0) };
}

struct Update<'a> {
    body: &'a Value,
    me: i64,
    round: u64,
    stub: Option<&'a str>,
    words: OnceCell<&'a str>,
    small: OnceCell<String>,
    named: RefCell<Vec<(Vec<String>, Option<(&'a str, String)>)>>,
}

pub struct Handler {
    pub id: i64,
    group: i64,
    kinds: Vec<String>,
    rule: Rc<Shared>,
    alone: bool,
    pub actions: Vec<Action>,
}

pub struct Handlers {
    all: Vec<Rc<Handler>>,
    pub patience: f64,
    pub failed: Box<dyn Fn(&ApiError)>,
}

#[derive(Default)]
pub struct Found {
    pub told: Vec<i64>,
    pub act: Vec<Rc<Handler>>,
}

fn path(value: &Value) -> Result<Path, ApiError> {
    let text = value.as_str().ok_or_else(|| ApiError::bad("a filter needs the name of a field."))?;
    Ok(text.split('.').map(Into::into).collect())
}

fn at<'a>(body: &'a Value, path: &[Box<str>]) -> Option<&'a Value> {
    let is_inside = body["chat"].is_null() && path.first().is_some_and(|name| &**name == "chat");
    path.iter().try_fold(if is_inside { &body["message"] } else { body }, |at, name| match &**name {
        "from" | "from_user" => at.get("from").or_else(|| at.get("user")),
        name => at.get(name),
    })
}

fn list(value: Option<&Value>) -> &[Value] {
    value.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn texts(value: Option<&Value>) -> impl Iterator<Item = &str> {
    list(value).iter().filter_map(Value::as_str)
}

fn words(body: &Value) -> &str {
    TEXT_FIELDS.iter().find_map(|name| body[*name].as_str()).unwrap_or("")
}

fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn command<'a>(text: &'a str, starts: &[String]) -> Option<(&'a str, String)> {
    let rest = starts.iter().find_map(|start| text.strip_prefix(start.as_str()))?;
    let name = rest.split(is_space).next()?.split('@').next()?;
    Some((name, name.to_lowercase()))
}

fn known_or<T>(all: &'static std::thread::LocalKey<RefCell<HashMap<String, Weak<T>>>>, given: &Value, make: impl FnOnce() -> Result<T, ApiError>) -> Result<Rc<T>, ApiError> {
    let key = given.to_string();
    if let Some(known) = all.with_borrow(|all| all.get(&key).and_then(Weak::upgrade)) {
        return Ok(known);
    }
    let made = Rc::new(make()?);
    all.with_borrow_mut(|all| all.insert(key, Rc::downgrade(&made)));
    Ok(made)
}

impl<'a> Update<'a> {
    fn new(body: &'a Value, me: i64, stub: Option<&'a str>) -> Self {
        Update { body, me, stub, round: ROUND.replace(ROUND.get() + 2) + 2, words: OnceCell::new(), small: OnceCell::new(), named: RefCell::default() }
    }

    fn is_open(&self, path: &[Box<str>]) -> bool {
        self.stub.is_some_and(|stub| match path {
            [first, field, ..] if &**first == stub => !["message_id", "chat"].contains(&&**field),
            _ => false,
        })
    }

    fn words(&self) -> &'a str {
        self.words.get_or_init(|| words(self.body))
    }

    fn is_command(&self, names: &[String], starts: &[String]) -> bool {
        let mut named = self.named.borrow_mut();
        let at = named.iter().position(|known| known.0 == starts).unwrap_or_else(|| {
            named.push((starts.to_vec(), command(self.words(), starts)));
            named.len() - 1
        });
        named[at].1.as_ref().is_some_and(|(name, small)| names.iter().any(|one| one == name || one == small))
    }
}

impl Shared {
    fn read(given: &Value, depth: usize) -> Result<Rc<Self>, ApiError> {
        known_or(&RULES, given, || Ok(Shared { rule: Rule::read(given, depth)?, seen: Cell::new((0, Answer::No)) }))
    }

    fn look(&self, update: &Update, alone: bool) -> Answer {
        let round = update.round + alone as u64;
        let (seen, answer) = self.seen.get();
        if seen == round {
            return answer;
        }
        let answer = self.rule.look(update, alone);
        self.seen.set((round, answer));
        answer
    }
}

impl Rule {
    fn read(given: &Value, depth: usize) -> Result<Self, ApiError> {
        let all = list(Some(given));
        let (Some(name), true) = (all.first().and_then(Value::as_str), depth < DEEPEST_RULE) else { return Err(ApiError::bad("a filter must be a list with its name in front.")) };
        let more = |all: &[Value]| all.iter().map(|one| Shared::read(one, depth + 1)).collect::<Result<Vec<_>, _>>();
        Ok(match name {
            "there" => Rule::There(path(&given[1])?),
            "in" => Rule::In(path(&given[1])?, all[2..].to_vec()),
            "who" => {
                let named: HashSet<String> = texts(given.get(2)).map(|name| name.to_lowercase().trim_start_matches('@').to_string()).collect();
                let me = named.contains("me");
                Rule::Who(path(&given[1])?, list(given.get(2)).iter().filter(|v| v.is_number()).filter_map(number).collect(), named, me)
            }
            "mine" => Rule::Mine,
            "command" => Rule::Command(texts(given.get(1)).map(str::to_lowercase).collect(), texts(given.get(2)).map(Into::into).collect()),
            "contains" => Rule::Contains(texts(given.get(1)).map(str::to_lowercase).collect()),
            "regex" => Rule::Pattern(Pattern::new(given[1].as_str().unwrap_or(""), given[2].as_str().unwrap_or(""))),
            "and" => Rule::And(more(&all[1..])?),
            "or" => Rule::Or(more(&all[1..])?),
            "not" => Rule::Not(Shared::read(&given[1], depth + 1)?),
            "ask" => Rule::Ask,
            _ => return Err(ApiError::bad(format!("there is no filter {name}."))),
        })
    }

    fn alone(&self) -> bool {
        match self {
            Rule::And(all) | Rule::Or(all) => all.iter().all(|one| one.rule.alone()),
            Rule::Not(one) => one.rule.alone(),
            Rule::Pattern(pattern) => pattern.as_ref().is_some_and(|p| p.exact),
            Rule::Ask => false,
            _ => true,
        }
    }

    fn look(&self, update: &Update, alone: bool) -> Answer {
        let (body, me) = (update.body, update.me);
        let sure = |yes: bool| if yes { Answer::Yes } else { Answer::No };
        let nearly = |yes: bool| if yes && !alone { Answer::Ask } else { sure(yes) };
        match self {
            Rule::There(path) | Rule::In(path, _) | Rule::Who(path, ..) if update.is_open(path) => Answer::Ask,
            Rule::There(path) => sure(at(body, path).is_some_and(|v| !v.is_null())),
            Rule::In(path, wanted) => sure(at(body, path).is_some_and(|v| wanted.contains(v))),
            Rule::Who(path, ids, names, myself) => sure(at(body, path).is_some_and(|who| {
                let id = who["id"].as_i64().unwrap_or(0);
                ids.contains(&id) || *myself && id == me || !names.is_empty() && who["username"].as_str().is_some_and(|name| names.contains(&name.to_lowercase()))
            })),
            Rule::Mine => sure(body["outgoing"] == true || at(body, &["from".into()]).is_some_and(|who| who["id"] == me)),
            Rule::Command(names, starts) => nearly(update.is_command(names, starts)),
            Rule::Contains(parts) => {
                let text = update.small.get_or_init(|| update.words().to_lowercase());
                sure(parts.iter().any(|part| text.contains(part.as_str())))
            }
            Rule::Pattern(Some(pattern)) if pattern.is_odd(update.words()) => Answer::Ask,
            Rule::Pattern(pattern) => nearly(pattern.as_ref().is_none_or(|p| p.fits(update.words()))),
            Rule::And(all) => {
                let mut out = Answer::Yes;
                for one in all {
                    match one.look(update, alone) {
                        Answer::No => return Answer::No,
                        Answer::Ask => out = Answer::Ask,
                        Answer::Yes => {}
                    }
                }
                out
            }
            Rule::Or(all) => {
                let mut out = Answer::No;
                for one in all {
                    match one.look(update, alone) {
                        Answer::No => {}
                        Answer::Ask => out = Answer::Ask,
                        Answer::Yes => return if out == Answer::Ask { out } else { Answer::Yes },
                    }
                }
                out
            }
            Rule::Not(one) => match one.look(update, alone) {
                Answer::No => Answer::Yes,
                Answer::Ask => Answer::Ask,
                Answer::Yes => Answer::No,
            },
            Rule::Ask => Answer::Ask,
        }
    }
}

impl Handler {
    fn read(given: &Value) -> Result<Self, ApiError> {
        let everything = json!(["and"]);
        let id = given["id"].as_i64().filter(|id| *id > 0).ok_or_else(|| ApiError::bad("a handler needs an id above 0."))?;
        let kinds: Vec<String> = texts(given.get("kinds")).map(str::to_lowercase).collect();
        if kinds.is_empty() {
            return Err(ApiError::bad(format!("handler {id} has no kinds of updates.")));
        }
        let rule = Shared::read(if given["filter"].is_null() { &everything } else { &given["filter"] }, 0)?;
        let action = |one: &Value| match (one["method"].as_str(), one["params"].as_object()) {
            (Some(method), Some(params)) => Ok(Action { method: method.into(), params: params.clone() }),
            _ => Err(ApiError::bad(format!("an action of handler {id} needs method and params."))),
        };
        let actions = list(given.get("actions")).iter().map(action).collect::<Result<Vec<_>, _>>()?;
        let alone = !actions.is_empty() && rule.rule.alone();
        Ok(Handler { id, group: given["group"].as_i64().unwrap_or(0), kinds, rule, alone, actions })
    }
}

impl Handlers {
    pub fn read(given: &Value, patience: f64, failed: Box<dyn Fn(&ApiError)>) -> Result<Self, ApiError> {
        let all = given.as_array().ok_or_else(|| ApiError::bad("handlers must be a list."))?;
        let mut all = all.iter().map(|one| known_or(&HANDLERS, one, || Handler::read(one))).collect::<Result<Vec<_>, _>>()?;
        all.sort_by_key(|h| h.group);
        RULES.with_borrow_mut(|all| all.retain(|_, one| one.strong_count() > 0));
        HANDLERS.with_borrow_mut(|all| all.retain(|_, one| one.strong_count() > 0));
        Ok(Handlers { all, patience, failed })
    }

    pub fn kinds(&self) -> Vec<String> {
        let mut all: Vec<String> = self.all.iter().flat_map(|h| h.kinds.iter().cloned()).collect();
        all.sort();
        all.dedup();
        all
    }

    pub fn one(&self, id: i64) -> Option<Rc<Handler>> {
        self.all.iter().find(|h| h.id == id).cloned()
    }

    pub fn may_want(&self, me: i64, kind: &str, body: &Value, stub: &str) -> bool {
        let update = Update::new(body, me, Some(stub));
        self.all.iter().filter(|h| h.kinds.iter().any(|k| k == kind)).any(|h| h.rule.look(&update, h.alone) != Answer::No)
    }

    pub fn sort(&self, me: i64, kind: &str, body: &Value) -> Found {
        let mut out = Found::default();
        let mut done = None;
        let update = Update::new(body, me, None);
        for handler in self.all.iter().filter(|h| h.kinds.iter().any(|k| k == kind)) {
            let group = Some(handler.group);
            if done == group {
                continue;
            }
            match handler.rule.look(&update, handler.alone) {
                Answer::No => {}
                Answer::Yes if handler.alone && out.told.is_empty() => {
                    done = group;
                    out.act.push(handler.clone());
                }
                Answer::Yes => out.told.push(handler.id),
                Answer::Ask => out.told.push(-handler.id),
            }
        }
        out
    }
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.split('.').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
}

fn safe(text: &str, style: &str) -> String {
    let special = match style {
        "html" => return text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;"),
        "markdown" => "_*`[",
        "markdownv2" => "\\_*[]()~`>#+-=|{}.!",
        _ => return text.into(),
    };
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if special.contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn filled(text: &str, body: &Value, style: &str) -> Value {
    let find = |name: &str| at(body, &name.split('.').map(Into::into).collect::<Path>()).cloned().unwrap_or(Value::Null);
    if let Some(name) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')).filter(|name| is_name(name)) {
        let value = find(name);
        return if style.is_empty() { value } else { value.as_str().map_or_else(|| value.clone(), |t| safe(t, style).into()) };
    }
    let (mut out, mut rest) = (String::new(), text);
    while let Some(start) = rest.find('{') {
        let end = rest[start..].find('}').map(|end| start + end).filter(|end| is_name(&rest[start + 1..*end]));
        out.push_str(&rest[..start]);
        rest = match end {
            Some(end) => {
                match find(&rest[start + 1..end]) {
                    Value::Null => {}
                    Value::String(value) => out.push_str(&safe(&value, style)),
                    value => out.push_str(&value.to_string()),
                }
                &rest[end + 1..]
            }
            None => {
                out.push('{');
                &rest[start + 1..]
            }
        };
    }
    (out + rest).into()
}

fn fill(value: &Value, body: &Value, style: &str) -> Value {
    match value {
        Value::String(text) => filled(text, body, style),
        Value::Array(all) => all.iter().flat_map(|one| match fill(one, body, style) {
            Value::Array(inside) if one.is_string() => inside,
            other => vec![other],
        }).collect(),
        Value::Object(all) => Value::Object(all.iter().map(|(name, one)| (name.clone(), fill(one, body, style))).collect()),
        other => other.clone(),
    }
}

impl Action {
    pub fn ready(&self, body: &Value) -> Map<String, Value> {
        let style = self.params.get("parse_mode").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
        let styled = |name: &str| ["text", "caption"].contains(&name);
        let all = self.params.iter().map(|(name, value)| (name.clone(), fill(value, body, if styled(name) { &style } else { "" })));
        all.filter(|(_, value)| !value.is_null()).collect()
    }
}
