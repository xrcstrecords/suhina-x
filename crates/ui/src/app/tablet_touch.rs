// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's touches (`docs/spec/tablet-mode.md` › Touch): every finger on the screen acts
//! on its own. egui hands each touch point over as [`egui::Event::Touch`] (its id, phase and
//! place) beside the one pointer it makes of the first finger; the deck's pads and keys, the
//! mute pads, the mixer's faders and knobs and SHIFT read the touches, so several pads sound at
//! once and two faders move together. A touch belongs to what it started on until it lifts.
//! While no finger is down they read the pointer (a mouse) as before.

use egui::{Pos2, Rect, Vec2};

/// One finger on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Touch {
    pub id: u64,
    /// Where it went down.
    pub start: Pos2,
    /// Where it is now.
    pub pos: Pos2,
    /// How far it moved this frame.
    pub delta: Vec2,
    /// It went down this frame.
    pub new: bool,
    /// It lifted this frame: it still counts for this frame, then it is gone.
    pub ended: bool,
}

/// The fingers on the screen, kept between frames.
#[derive(Clone, Debug, Default)]
pub(crate) struct Touches {
    pub list: Vec<Touch>,
    /// Touches are in use: the pointer egui makes of the first finger is not read as a mouse.
    pub active: bool,
}

/// The most fingers followed at once.
const MOST: usize = 10;

impl Touches {
    /// Takes this frame's touch events: the fingers that lifted in the last frame go, new ones
    /// come, moved ones move.
    pub(crate) fn update(&mut self, ctx: &egui::Context) {
        let (events, mouse) = ctx.input(|i| {
            let touches: Vec<(u64, egui::TouchPhase, Pos2)> = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Touch { id, phase, pos, .. } => Some((id.0, *phase, *pos)),
                    _ => None,
                })
                .collect();
            let mouse = i.events.iter().any(|e| matches!(e, egui::Event::PointerMoved(_)));
            (touches, mouse)
        });
        self.take(&events, mouse);
    }

    /// Takes a frame's touch events (id, phase, place); `mouse`: the pointer moved.
    pub(crate) fn take(&mut self, events: &[(u64, egui::TouchPhase, Pos2)], mouse: bool) {
        self.list.retain(|t| !t.ended);
        for touch in &mut self.list {
            touch.new = false;
            touch.delta = Vec2::ZERO;
        }
        for (id, phase, pos) in events {
            let found = self.list.iter().position(|t| t.id == *id);
            match (phase, found) {
                (egui::TouchPhase::Start, None) if self.list.len() < MOST => self.list.push(Touch {
                    id: *id,
                    start: *pos,
                    pos: *pos,
                    delta: Vec2::ZERO,
                    new: true,
                    ended: false,
                }),
                (egui::TouchPhase::Move, Some(index)) => {
                    if let Some(touch) = self.list.get_mut(index) {
                        touch.delta += *pos - touch.pos;
                        touch.pos = *pos;
                    }
                }
                (egui::TouchPhase::End | egui::TouchPhase::Cancel, Some(index)) => {
                    if let Some(touch) = self.list.get_mut(index) {
                        touch.delta += *pos - touch.pos;
                        touch.pos = *pos;
                        touch.ended = true;
                    }
                }
                _ => {}
            }
        }
        if !events.is_empty() || !self.list.is_empty() {
            self.active = true;
        } else if mouse {
            // A mouse moved with no finger down: the pointer is a mouse again.
            self.active = false;
        }
    }

    /// The fingers that went down in `rect` and are still down this frame.
    pub(crate) fn held_in(&self, rect: Rect) -> impl Iterator<Item = &Touch> {
        self.list.iter().filter(move |t| !t.ended && rect.contains(t.start))
    }

    /// Whether a finger that went down in `rect` is still down.
    pub(crate) fn down_in(&self, rect: Rect) -> bool {
        self.held_in(rect).next().is_some()
    }

    /// How many fingers went down in `rect` this frame: each is a tap.
    pub(crate) fn taps_in(&self, rect: Rect) -> usize {
        self.list.iter().filter(|t| t.new && rect.contains(t.start)).count()
    }

    /// How far the fingers that went down in `rect` moved this frame, together.
    pub(crate) fn drag_in(&self, rect: Rect) -> Vec2 {
        self.list.iter().filter(|t| rect.contains(t.start)).fold(Vec2::ZERO, |sum, t| sum + t.delta)
    }

    /// The fingers down now, where they are (not where they went down): what a keyboard's keys
    /// read, so a finger slides from key to key.
    pub(crate) fn positions(&self) -> impl Iterator<Item = (u64, Pos2)> + '_ {
        self.list.iter().filter(|t| !t.ended).map(|t| (t.id, t.pos))
    }
}

#[cfg(test)]
#[path = "tablet_touch_tests.rs"]
mod tests;
