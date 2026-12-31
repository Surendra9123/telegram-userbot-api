// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

use super::Network;
use crate::constants::network::{CHANGE_AFTER, CHANGE_EARLY, LONGEST_DOUBLING, WAYS_KEPT, WAY_LOOK_AGAIN, WAY_REST};
use crate::engine::{pause, Failure};
use crate::utils;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use tokio::sync::Notify;

thread_local! {
    static WAYS: RefCell<HashMap<[u8; 8], Rc<Way>>> = RefCell::new(HashMap::new());
}

pub struct Way {
    net: RefCell<Rc<Network>>,
    road: Cell<usize>,
    turn: Cell<u32>,
    open: Cell<usize>,
    older: Cell<usize>,
    left_at: Cell<f64>,
    working: Cell<usize>,
    worked: Cell<bool>,
    good_at: Cell<f64>,
    moves: Cell<u32>,
    looking: Cell<bool>,
    vain: Cell<bool>,
    fresh: Cell<bool>,
    moved: Notify,
}

pub struct Open {
    way: Rc<Way>,
    turn: u32,
    works: Cell<bool>,
}

pub struct Route {
    turn: u32,
    pub net: Rc<Network>,
    pub road: usize,
}

fn add(cell: &Cell<usize>, up: bool) {
    cell.set(if up { cell.get() + 1 } else { cell.get() - 1 });
}

pub fn of(key: [u8; 8], net: &Rc<Network>) -> Rc<Way> {
    let way = WAYS.with_borrow_mut(|ways| {
        if ways.len() > WAYS_KEPT {
            ways.retain(|_, w| Rc::strong_count(w) > 1);
        }
        let new = || Way {
            net: RefCell::new(net.clone()),
            road: Cell::new(net.first.get()),
            turn: Cell::new(0),
            open: Cell::new(0),
            older: Cell::new(0),
            left_at: Cell::new(f64::NEG_INFINITY),
            working: Cell::new(0),
            worked: Cell::new(false),
            good_at: Cell::new(utils::now()),
            moves: Cell::new(0),
            looking: Cell::new(false),
            vain: Cell::new(false),
            fresh: Cell::new(false),
            moved: Notify::new(),
        };
        ways.entry(key).or_insert_with(|| Rc::new(new())).clone()
    });
    if !Rc::ptr_eq(&way.net.borrow(), net) {
        way.net.replace(net.clone());
        way.moves.set(0);
        way.worked.set(false);
        way.take(net.first.get());
    }
    way
}

pub fn current(key: [u8; 8], net: &Rc<Network>) -> Option<usize> {
    WAYS.with_borrow(|ways| ways.get(&key).filter(|w| Rc::ptr_eq(&w.net.borrow(), net) && w.working.get() > 0).map(|w| w.road.get()))
}

pub fn road(key: [u8; 8], net: &Rc<Network>) -> usize {
    of(key, net).road.get()
}

pub fn lead(key: [u8; 8], net: &Rc<Network>, road: usize) {
    net.first.set(road);
    of(key, net).take(road);
}

impl Way {
    fn take(&self, road: usize) {
        self.road.set(road);
        self.turn.set(self.turn.get() + 1);
        self.older.set(self.older.get() + self.open.replace(0));
        self.good_at.set(utils::now());
        self.vain.set(false);
        self.fresh.set(true);
        self.moved.notify_waiters();
    }

    pub async fn rest(&self) {
        while self.older.get() > 0 || self.fresh.get() && utils::now() < self.left_at.get() + WAY_REST {
            pause(WAY_LOOK_AGAIN).await;
        }
    }

    pub fn route(&self) -> Route {
        Route { turn: self.turn.get(), net: self.net.borrow().clone(), road: self.road.get() }
    }

    pub fn enter(self: &Rc<Self>, route: &Route) -> Result<Open, Failure> {
        if route.turn != self.turn.get() || self.older.get() > 0 {
            return Err(Failure::down("this login uses another way to Telegram now"));
        }
        self.fresh.set(false);
        add(&self.open, true);
        Ok(Open { way: self.clone(), turn: route.turn, works: Cell::new(false) })
    }

    fn stuck(&self, at_once: bool) -> bool {
        let early = !self.worked.get() && !self.net.borrow().is_direct();
        let after = if early { CHANGE_EARLY } else { CHANGE_AFTER };
        self.working.get() == 0 && (at_once || utils::now() - self.good_at.get() > after * 2f64.powi(self.moves.get().min(LONGEST_DOUBLING) as i32))
    }

    pub fn has_left(&self, route: &Route) -> bool {
        self.turn.get() != route.turn
    }

    pub fn has_worked(&self) -> bool {
        self.worked.get()
    }

    pub fn is_vain(&self) -> bool {
        self.vain.get()
    }

    pub fn look_elsewhere(self: &Rc<Self>, dc: i32, at_once: bool) {
        if !self.stuck(at_once) || self.looking.replace(true) {
            return;
        }
        let me = self.clone();
        tokio::task::spawn_local(async move {
            let (net, road, turn) = (me.net.borrow().clone(), me.road.get(), me.turn.get());
            let found = net.quickest(dc, 0..net.roads.len(), Some(road)).await;
            me.looking.set(false);
            me.vain.set(found.is_none() && me.turn.get() == turn);
            if let Some(other) = found.filter(|_| me.stuck(at_once) && me.turn.get() == turn) {
                crate::warning!("[Telegram] There is no answer over {}. Trying {}.", net.name(road), net.name(other));
                me.moves.set(me.moves.get() + 1);
                net.first.set(other);
                me.take(other);
            }
        });
    }
}

impl Route {
    pub fn is_direct(&self) -> bool {
        self.net.entry(self.road).is_none()
    }
}

impl Open {
    pub fn answered(&self) {
        if !self.works.replace(true) {
            add(&self.way.working, true);
            self.way.worked.set(true);
            self.way.vain.set(false);
        }
    }

    pub fn has_answered(&self) -> bool {
        self.works.get()
    }

    pub fn moved(&self) -> &Notify {
        &self.way.moved
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        if self.turn == self.way.turn.get() {
            add(&self.way.open, false);
        } else {
            add(&self.way.older, false);
        }
        self.way.left_at.set(utils::now());
        if self.works.get() {
            add(&self.way.working, false);
            self.way.good_at.set(utils::now());
            self.way.moves.set(0);
        }
    }
}
