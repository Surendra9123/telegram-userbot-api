// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use regex::{Regex, RegexBuilder};
use std::iter::Peekable;
use std::str::Chars;

const BIGGEST: usize = 1 << 20;
const NOT_HERE: [char; 5] = ['x', 'a', 'L', 'v', 'y'];
const ALIKE: [char; 4] = ['I', 'i', '\u{130}', '\u{131}'];
const ODD: [(char, char); 6] = [('\u{17f}', '\u{17f}'), ('\u{3f4}', '\u{3f4}'), ('\u{1e9e}', '\u{1e9e}'), ('\u{1f80}', '\u{1fff}'), ('\u{2126}', '\u{2126}'), ('\u{212a}', '\u{212b}')];
const NOT_ALIKE: &str = "[[\\w--[\\p{L}\\p{N}_]][[\\p{L}\\p{N}_]--\\w]]";
const LINE_ENDS: [char; 3] = ['\r', '\u{2028}', '\u{2029}'];
const LAST_IN_SETS: char = '\u{ffff}';

type Sets = [(char, &'static str); 6];

const PYTHON: Sets = [
    ('d', "[\\d]"),
    ('D', "[^\\d]"),
    ('s', "[\\s\\x1c-\\x1f]"),
    ('S', "[^\\s\\x1c-\\x1f]"),
    ('w', "[\\p{L}\\p{N}_]"),
    ('W', "[^\\p{L}\\p{N}_]"),
];

const SCRIPT: Sets = [
    ('d', "[0-9]"),
    ('D', "[^0-9]"),
    ('s', "[[\\s\\x{feff}]--\\x{85}]"),
    ('S', "[^[\\s\\x{feff}]--\\x{85}]"),
    ('w', "[0-9A-Za-z_]"),
    ('W', "[^0-9A-Za-z_]"),
];

pub struct Pattern {
    regex: Regex,
    pub exact: bool,
    halves: bool,
    strict: bool,
    lines: bool,
    unsure: Option<Regex>,
}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
    out: String,
    exact: bool,
    lines: bool,
    dots: bool,
    script: bool,
    folded: bool,
    strict: bool,
    border: bool,
}

enum Part {
    One(char),
    Set(&'static str),
    Border(bool),
}

fn number(c: char) -> String {
    format!("\\x{{{:x}}}", c as u32)
}

fn odd(first: char, last: char) -> bool {
    ODD.iter().any(|(from, to)| first <= *to && *from <= last)
}

fn without_flags(text: &str) -> &str {
    let rest = text.strip_prefix("(?").and_then(|t| t.split_once(')')).filter(|(flags, _)| flags.bytes().all(|b| b.is_ascii_alphabetic()));
    rest.map_or(text, |(_, rest)| rest)
}

impl Pattern {
    pub fn new(text: &str, flags: &str) -> Option<Self> {
        if flags.contains(NOT_HERE) {
            return None;
        }
        let on = |flag: char| flags.contains(flag);
        let mut reader = Reader { rest: without_flags(text).chars().peekable(), out: String::new(), exact: true, lines: on('m'), dots: on('s'), script: on('j'), folded: on('i') && !on('j'), strict: on('i') && on('j'), border: false };
        reader.all(0)?;
        let regex = RegexBuilder::new(&reader.out).case_insensitive(on('i')).size_limit(BIGGEST).build().ok()?;
        let unsure = if reader.border { Some(Regex::new(NOT_ALIKE).ok()?) } else { None };
        Some(Pattern { regex, exact: reader.exact, halves: on('j') && !on('u'), strict: reader.strict, lines: on('j') && on('m'), unsure })
    }

    pub fn fits(&self, text: &str) -> bool {
        self.regex.is_match(text)
    }

    pub fn is_odd(&self, text: &str) -> bool {
        self.lines && text.contains(LINE_ENDS) || !text.is_ascii() && self.is_unlike(text)
    }

    fn is_unlike(&self, text: &str) -> bool {
        self.unsure.as_ref().is_some_and(|one| one.is_match(text)) || text.chars().any(|c| self.halves && c.len_utf16() > 1 || self.strict && odd(c, c))
    }
}

impl Reader<'_> {
    fn all(&mut self, depth: usize) -> Option<()> {
        while let Some(c) = self.rest.next() {
            match c {
                '(' => {
                    let (looks, before) = (self.group()?, self.out.len());
                    self.out.push_str("(?:");
                    self.all(depth + 1)?;
                    self.out.push(')');
                    if looks {
                        self.out.truncate(before);
                        self.nothing();
                    }
                }
                ')' => return (depth > 0).then_some(()),
                '|' => self.out.push('|'),
                '*' | '+' | '?' => {
                    self.out.push(c);
                    self.not_greedy_only()?;
                }
                '{' => self.count()?,
                '[' => self.class()?,
                '.' if self.dots => self.out.push_str("(?s:.)"),
                '.' => self.out.push_str(if self.script { "[^\\n\\r\\x{2028}\\x{2029}]" } else { "[^\\n]" }),
                '^' | '$' if self.lines => self.out.push_str(&format!("(?m:{c})")),
                '^' => self.out.push_str("\\A"),
                '$' => self.out.push_str(if self.script { "\\z" } else { "\\n?\\z" }),
                '\\' => match self.escaped(false)? {
                    Part::One(c) => self.one(c)?,
                    Part::Set(set) => self.out.push_str(set),
                    Part::Border(true) if self.script => self.out.push_str("(?-u:\\b)"),
                    Part::Border(true) => {
                        self.border = true;
                        self.out.push_str("\\b");
                    }
                    Part::Border(_) => self.nothing(),
                },
                c => self.one(c)?,
            }
        }
        (depth == 0).then_some(())
    }

    fn one(&mut self, c: char) -> Option<()> {
        if self.strict && odd(c, c) {
            return None;
        }
        let found = if self.folded && ALIKE.contains(&c) { format!("[{}]", ALIKE.map(number).concat()) } else { number(c) };
        self.out.push_str(&found);
        Some(())
    }

    fn nothing(&mut self) {
        self.exact = false;
        self.out.push_str("(?:)");
    }

    fn not_greedy_only(&mut self) -> Option<()> {
        (self.rest.peek() != Some(&'+')).then_some(())
    }

    fn count(&mut self) -> Option<()> {
        let inside: String = self.rest.clone().take_while(|c| *c != '}').collect();
        let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
        let (from, to) = inside.split_once(',').unwrap_or((&inside, ""));
        if from.is_empty() || !digits(from) || !digits(to) {
            return None;
        }
        self.rest.nth(inside.len())?;
        self.out.push_str(&format!("{{{inside}}}"));
        self.not_greedy_only()
    }

    fn group(&mut self) -> Option<bool> {
        if self.rest.next_if_eq(&'?').is_none() {
            return Some(false);
        }
        let named = match self.rest.next()? {
            ':' => return Some(false),
            '=' | '!' => return Some(true),
            'P' => self.rest.next()? == '<',
            '<' if self.rest.next_if(|c| ['=', '!'].contains(c)).is_some() => return Some(true),
            '<' => true,
            _ => false,
        };
        named.then(|| self.rest.find(|c| *c == '>')).flatten().map(|_| false)
    }

    fn hex(&mut self, digits: usize) -> Option<Part> {
        let text: String = (0..digits).map(|_| self.rest.next_if(char::is_ascii_hexdigit)).collect::<Option<_>>()?;
        char::from_u32(u32::from_str_radix(&text, 16).ok()?).map(Part::One)
    }

    fn escaped(&mut self, inside: bool) -> Option<Part> {
        let c = self.rest.next()?;
        if let Some((_, set)) = if self.script { SCRIPT } else { PYTHON }.iter().find(|s| s.0 == c) {
            return Some(Part::Set(set));
        }
        Some(match c {
            'b' if inside => Part::One('\u{8}'),
            'b' | 'B' if !inside => Part::Border(c == 'b'),
            't' => Part::One('\t'),
            'n' => Part::One('\n'),
            'r' => Part::One('\r'),
            'f' => Part::One('\u{c}'),
            'v' => Part::One('\u{b}'),
            'x' => return self.hex(2),
            'u' => return self.hex(4),
            c if c.is_alphanumeric() => return None,
            c => Part::One(c),
        })
    }

    fn one_of(&mut self) -> Option<Part> {
        match self.rest.next()? {
            '\\' => self.escaped(true),
            c => Some(Part::One(c)),
        }
    }

    fn class(&mut self) -> Option<()> {
        let mut set = String::from(if self.rest.next_if_eq(&'^').is_some() { "[^" } else { "[" });
        if self.rest.peek() == Some(&']') {
            return None;
        }
        while self.rest.next_if_eq(&']').is_none() {
            let start = match self.one_of()? {
                Part::One(c) => c,
                Part::Set(more) => {
                    set.push_str(more);
                    if self.rest.peek() == Some(&'-') && self.rest.clone().nth(1) != Some(']') {
                        return None;
                    }
                    continue;
                }
                Part::Border(_) => return None,
            };
            set.push_str(&number(start));
            let mut last = start;
            let mut ahead = self.rest.clone();
            if ahead.next() == Some('-') && ahead.next().is_some_and(|c| c != ']') {
                self.rest.next();
                let Part::One(end) = self.one_of()? else { return None };
                set.push('-');
                set.push_str(&number(end));
                last = end;
            }
            if self.folded && last > LAST_IN_SETS && last != start || self.strict && odd(start, last) {
                return None;
            }
            if self.folded && ALIKE.iter().any(|c| (start..=last).contains(c)) {
                set.extend(ALIKE.map(number));
            }
        }
        set.push(']');
        self.out.push_str(&set);
        Some(())
    }
}
