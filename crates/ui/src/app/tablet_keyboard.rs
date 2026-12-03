// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's keyboard on the screen (`docs/spec/tablet-mode.md` › Keyboard): while a text
//! field has the keys (a name to save, a search, a field of Settings), a keyboard of big keys
//! comes up over the deck and types into it. A touch screen under X11 gets no keyboard from the
//! system, so tablet mode brings its own. Its keys are `keyboard-key`s on a `keyboard`, the look
//! the theme's.
//!
//! A key's press is typed into the field the next frame, as the system's keys are: the field
//! gets the keys back first, then the key's text or its key event.

use super::*;
use crate::kit::element::{self as el, Checked};

/// The keyboard's height on the screen.
pub(super) const KEYBOARD: f32 = 330.0;
/// The room between two keys.
const GAP: f32 = 8.0;

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Key {
    /// Types its character (in capitals while SHIFT is on).
    Char(char),
    Backspace,
    Enter,
    Shift,
    Space,
    Left,
    Right,
    /// Lets go of the field: the keyboard goes away.
    Hide,
}

impl Key {
    /// The words on the key.
    fn label(self, shift: bool) -> String {
        match self {
            // The keycaps read in capitals, as a keyboard's do; SHIFT lights itself.
            Key::Char(c) => {
                let _ = shift;
                c.to_uppercase().to_string()
            }
            Key::Backspace => "BACKSPACE".to_owned(),
            Key::Enter => "OK".to_owned(),
            Key::Shift => "SHIFT".to_owned(),
            Key::Space => "SPACE".to_owned(),
            Key::Left => "<".to_owned(),
            Key::Right => ">".to_owned(),
            Key::Hide => "HIDE".to_owned(),
        }
    }

    /// The key's `kind`, for the theme: `char`, or what it does.
    fn kind(self) -> &'static str {
        match self {
            Key::Char(_) => "char",
            Key::Backspace => "backspace",
            Key::Enter => "enter",
            Key::Shift => "shift",
            Key::Space => "space",
            Key::Left | Key::Right => "arrow",
            Key::Hide => "hide",
        }
    }

    /// The event the field gets for the key, with SHIFT as it is.
    pub(super) fn event(self, shift: bool) -> Option<egui::Event> {
        let key = |key: egui::Key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        match self {
            Key::Char(c) => {
                let c = if shift { c.to_uppercase().next().unwrap_or(c) } else { c };
                Some(egui::Event::Text(c.to_string()))
            }
            Key::Space => Some(egui::Event::Text(" ".to_owned())),
            Key::Backspace => Some(key(egui::Key::Backspace)),
            Key::Enter => Some(key(egui::Key::Enter)),
            Key::Left => Some(key(egui::Key::ArrowLeft)),
            Key::Right => Some(key(egui::Key::ArrowRight)),
            Key::Shift | Key::Hide => None,
        }
    }
}

/// The rows of keys, each key with its width in key units.
pub(super) fn rows() -> Vec<Vec<(Key, f32)>> {
    let chars = |text: &str| text.chars().map(|c| (Key::Char(c), 1.0)).collect::<Vec<_>>();
    let mut numbers = chars("1234567890");
    numbers.push((Key::Backspace, 2.2));
    let top = chars("qwertyuiop");
    let mut middle = chars("asdfghjkl");
    middle.push((Key::Enter, 1.6));
    let mut bottom = vec![(Key::Shift, 1.6)];
    bottom.extend(chars("zxcvbnm-._"));
    let space = vec![(Key::Hide, 1.6), (Key::Space, 7.0), (Key::Left, 1.2), (Key::Right, 1.2)];
    vec![numbers, top, middle, bottom, space]
}

/// What the keyboard keeps between frames.
#[derive(Debug, Default)]
pub(super) struct KeyboardState {
    /// The text field it types into.
    pub target: Option<Id>,
    /// SHIFT is on: the next letter is a capital.
    pub shift: bool,
    /// What its keys typed this frame, for the field the next frame.
    pub pending: Vec<egui::Event>,
    /// HIDE let go of this field: the keyboard stays away until another field takes the keys.
    pub hidden_for: Option<Id>,
    /// The key the arrow keys are on (its row and its place in the row), once they were used.
    pub focus: Option<(usize, usize)>,
}

impl App {
    /// At the start of a frame: what the keyboard's keys typed goes to its field, which gets the
    /// keys back first.
    pub(super) fn tablet_keyboard_input(&mut self, ctx: &egui::Context) {
        let pending = std::mem::take(&mut self.tablet.keyboard.pending);
        if pending.is_empty() {
            return;
        }
        if let Some(target) = self.tablet.keyboard.target {
            ctx.memory_mut(|m| m.request_focus(target));
            ctx.input_mut(|i| i.events.extend(pending));
        }
    }

    /// At the end of a frame: the keyboard over the deck while a text field has the keys.
    pub(super) fn tablet_keyboard(&mut self, ctx: &egui::Context) {
        if !self.tablet_shows() {
            self.tablet.keyboard = KeyboardState::default();
            return;
        }
        let screen = ctx.content_rect();
        let rect = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - KEYBOARD), screen.max);
        let focused = ctx.memory(|m| m.focused()).filter(|id| egui::TextEdit::load_state(ctx, *id).is_some());
        // A press on the keys, or its release: by the time a finger lets go the pointer may be gone
        // (a touch screen sends no position after the finger leaves), and the field already let go
        // of the keys, so the release itself and the touch's own events count too (the keyboard
        // typed nothing on eitr-x, owner 2026-12-03).
        let on_keys = ctx.input(|i| {
            i.pointer.press_origin().is_some_and(|p| rect.contains(p))
                || (i.pointer.any_down() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)))
                || i.events.iter().any(|e| match e {
                    egui::Event::PointerButton { pos, .. } => rect.contains(*pos),
                    egui::Event::Touch { pos, .. } => rect.contains(*pos),
                    _ => false,
                })
        });
        let state = &mut self.tablet.keyboard;
        match focused {
            Some(id) => {
                if state.target != Some(id) {
                    state.shift = false;
                }
                state.target = Some(id);
                if state.hidden_for.is_some_and(|hidden| hidden != id) {
                    state.hidden_for = None;
                }
            }
            // A press on the keys takes the keys from the field for a moment: it gets them back.
            None if on_keys && state.target.is_some() => {
                if let Some(target) = state.target {
                    ctx.memory_mut(|m| m.request_focus(target));
                }
            }
            None => {
                state.target = None;
                state.hidden_for = None;
            }
        }
        let Some(target) = state.target else { return };
        if state.hidden_for == Some(target) {
            return;
        }
        let shift = state.shift;
        let mut pressed = None;
        let id = Id::unique("tablet-keyboard");
        crate::kit::floating::area(ctx, id, crate::kit::floating::Kind::Own)
            .order(egui::Order::Tooltip)
            .fixed_pos(rect.min)
            .constrain(false)
            .show(ctx, |ui| {
                ui.set_min_size(rect.size());
                // The keyboard takes every touch over it.
                let _ = ui.interact(rect, id.with("under"), Sense::click_and_drag());
                let _tablet = el::TABLET.attribute("kind", self.tablet.page.id()).enter();
                let keyboard = el::KEYBOARD.enter();
                // Its ground under everything, whatever is behind it (a dialog's veil).
                ui.painter().rect_filled(rect, 0.0, keyboard.background().to_opaque());
                let inner = keyboard.paint(ui.painter(), rect).content.shrink(12.0);
                let rows = rows();
                let height = (inner.height() - GAP * (rows.len() as f32 - 1.0)) / rows.len() as f32;
                let unit = rows
                    .iter()
                    .map(|row| {
                        let units: f32 = row.iter().map(|(_, w)| w).sum();
                        (inner.width() - GAP * (row.len() as f32 - 1.0)) / units
                    })
                    .fold(f32::INFINITY, f32::min);
                for (index, row) in rows.iter().enumerate() {
                    let units: f32 = row.iter().map(|(_, w)| w).sum();
                    let width = units * unit + GAP * (row.len() as f32 - 1.0);
                    let mut x = inner.center().x - width / 2.0;
                    let y = inner.top() + index as f32 * (height + GAP);
                    for (place, (key, w)) in row.iter().enumerate() {
                        let key_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w * unit, height));
                        x = key_rect.right() + GAP;
                        let label = key.label(shift);
                        let name = format!("Key {label}");
                        let response = widgets::button_area(
                            ui,
                            key_rect,
                            Id::unique(("keyboard-key", index, label.as_str())),
                            &name,
                        );
                        let style = el::KEYBOARD_KEY
                            .attribute("kind", key.kind())
                            .attr(Checked, *key == Key::Shift && shift)
                            .response(&response)
                            .enter();
                        let on = *key == Key::Shift && shift;
                        let ink = widgets::hover_face(ui, ui.painter(), key_rect, &style, &response, on, 6.0);
                        let size = if matches!(key, Key::Char(_)) { 24.0 } else { 18.0 };
                        widgets::text_in(
                            ui.painter(),
                            key_rect,
                            Align2::CENTER_CENTER,
                            &label,
                            theme::ui_font(size),
                            ink,
                        );
                        if response.clicked() {
                            pressed = Some(*key);
                        }
                        if self.tablet.nav_shown && self.tablet.keyboard.focus == Some((index, place)) {
                            super::tablet_mixer::focus_ring(ui, key_rect);
                        }
                    }
                }
            });
        if let Some(key) = pressed {
            self.tablet_keyboard_press(ctx, key);
        }
    }

    /// A key of the keyboard on the screen pressed: by a tap, or by Enter while the arrow keys
    /// are on it.
    pub(super) fn tablet_keyboard_press(&mut self, ctx: &egui::Context, key: Key) {
        let state = &mut self.tablet.keyboard;
        let Some(target) = state.target else { return };
        match Some(key) {
            Some(Key::Shift) => state.shift = !state.shift,
            Some(Key::Hide) => {
                state.hidden_for = Some(target);
                ctx.memory_mut(|m| m.surrender_focus(target));
            }
            Some(key) => {
                if let Some(event) = key.event(state.shift) {
                    state.pending.push(event);
                }
                if matches!(key, Key::Char(_)) {
                    state.shift = false;
                }
                ctx.memory_mut(|m| m.request_focus(target));
                ctx.request_repaint();
            }
            None => {}
        }
    }
}

#[cfg(test)]
#[path = "tablet_keyboard_tests.rs"]
mod tests;
