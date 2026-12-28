// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

pub mod decode;
pub mod encode;

use grammers_tl_parser::errors::ParseError;
use grammers_tl_parser::parse_tl_file;
use grammers_tl_parser::tl::{Category, Definition, ParameterType, Type};
use std::collections::HashMap;
use std::rc::Rc;

const API: &str = include_str!("../../schema/api.tl");

pub const VECTOR: u32 = 0x1cb5c415;
pub const YES: u32 = 0x997275b5;
pub const NO: u32 = 0xbc799737;
pub const FLAG_FIELDS: usize = 4;

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Flags,
    True,
    Bool,
    Int,
    Long,
    Double,
    Text,
    Bytes,
    Wide(usize),
    List(Box<Kind>),
    Object(Rc<str>),
    Query,
}

pub struct Field {
    pub name: String,
    pub kind: Kind,
    pub flag: Option<(usize, u32)>,
}

pub struct Def {
    pub id: u32,
    pub name: Rc<str>,
    pub fields: Vec<Field>,
    pub gives: Kind,
}

pub struct Schema {
    pub layer: i32,
    by_id: HashMap<u32, Rc<Def>>,
    by_name: HashMap<Rc<str>, Rc<Def>>,
    of_type: HashMap<Rc<str>, Vec<Rc<Def>>>,
    methods: HashMap<Rc<str>, Rc<Def>>,
    any_case: HashMap<String, Rc<Def>>,
}

fn kind_of(ty: &Type) -> Kind {
    if ty.generic_ref {
        return Kind::Query;
    }
    if let Some(inner) = &ty.generic_arg {
        return Kind::List(Box::new(kind_of(inner)));
    }
    match ty.full_name() {
        "true" => Kind::True,
        "Bool" => Kind::Bool,
        "int" => Kind::Int,
        "long" => Kind::Long,
        "double" => Kind::Double,
        "string" => Kind::Text,
        "bytes" => Kind::Bytes,
        "int128" => Kind::Wide(16),
        "int256" => Kind::Wide(32),
        name => Kind::Object(name.into()),
    }
}

fn def_of(d: &Definition) -> Def {
    let place = |name: &str| d.params.iter().filter(|p| p.ty == ParameterType::Flags).position(|p| p.name == name).unwrap_or(0);
    let fields = d.params.iter().map(|p| match &p.ty {
        ParameterType::Flags => Field { name: p.name.clone(), kind: Kind::Flags, flag: None },
        ParameterType::Normal(n) => {
            Field { name: p.name.clone(), kind: kind_of(&n.ty), flag: n.flag.as_ref().map(|f| (place(&f.name), f.index as u32)) }
        }
    });
    Def { id: d.id, name: d.full_name().into(), fields: fields.collect(), gives: kind_of(&d.ty) }
}

impl Schema {
    pub fn load() -> Result<Self, String> {
        let layer = API.lines().find_map(|l| l.strip_prefix("// LAYER ")?.trim().parse().ok()).ok_or("api.tl names no layer")?;
        let mut out = Schema { layer, by_id: HashMap::new(), by_name: HashMap::new(), of_type: HashMap::new(), methods: HashMap::new(), any_case: HashMap::new() };
        for d in parse_tl_file(API) {
            let d = match d {
                Err(ParseError::NotImplemented) => continue,
                other => other.map_err(|e| format!("api.tl is damaged: {e:?}"))?,
            };
            if ["vector", "true", "boolTrue", "boolFalse"].contains(&d.full_name()) {
                continue;
            }
            let def = Rc::new(def_of(&d));
            if def.fields.iter().filter(|f| f.kind == Kind::Flags).count() > FLAG_FIELDS {
                return Err(format!("{} has too many flag fields", def.name));
            }
            if d.category == Category::Functions {
                out.any_case.insert(def.name.to_ascii_lowercase(), def.clone());
                out.methods.insert(def.name.clone(), def);
                continue;
            }
            if let Kind::Object(name) = &def.gives {
                out.of_type.entry(name.clone()).or_default().push(def.clone());
            }
            out.by_id.insert(def.id, def.clone());
            out.by_name.insert(def.name.clone(), def);
        }
        Ok(out)
    }

    pub fn method(&self, name: &str) -> Option<&Rc<Def>> {
        self.methods.get(name).or_else(|| self.any_case.get(&name.to_ascii_lowercase()))
    }

    pub fn size(&self) -> (usize, usize) {
        (self.methods.len(), self.by_id.len())
    }

    #[cfg(feature = "fake")]
    pub fn all(&self) -> (Vec<Rc<Def>>, Vec<Rc<Def>>) {
        (self.by_id.values().cloned().collect(), self.methods.values().cloned().collect())
    }
}
