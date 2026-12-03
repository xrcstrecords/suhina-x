// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's keys (`docs/spec/tablet-mode.md` › Keys): the arrows, Enter and Escape. The
//! arrows move what is
//! selected (a strip on the mixer, the slot on the Launcher, the note on the clip page, the
//! device on the device page, an item of a sheet, a key of the keyboard on the screen), Enter
//! acts on it and Escape closes the top sheet or the keyboard, or goes back a level. The item
//! the keys are on shows the theme's `tablet-focus` outline while the keys are in use; a touch
//! hides it.

use super::tablet::Sheet;
use super::*;
use crate::settings::tablet_settings::Page;

/// An arrow or Enter, as the keymap's `selection.*` actions name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NavKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
}

impl NavKey {
    pub(super) fn of_action(action: &str) -> Option<Self> {
        match action {
            "selection.up" => Some(NavKey::Up),
            "selection.down" => Some(NavKey::Down),
            "selection.left" => Some(NavKey::Left),
            "selection.right" => Some(NavKey::Right),
            "selection.launch" => Some(NavKey::Enter),
            _ => None,
        }
    }
}

/// Where an arrow moves the focus among `count` items laid `columns` to a row, from `at`: Left
/// and Right one item, Up and Down a row, kept inside the list.
pub(super) fn step_focus(at: usize, key: NavKey, count: usize, columns: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let columns = columns.max(1);
    let at = at.min(count - 1);
    match key {
        NavKey::Left => at.saturating_sub(1),
        NavKey::Right => (at + 1).min(count - 1),
        NavKey::Up => at.saturating_sub(columns),
        NavKey::Down => (at + columns).min(count - 1),
        NavKey::Enter => at,
    }
}

/// What an arrow does on the clip page: without SHIFT it steps the note selection (Left and
/// Right the note before or after in time, Up and Down the nearest higher or lower note), with
/// SHIFT it moves the selected notes as the mouse interface's arrows do (Left and Right in time,
/// Up and Down in key). `None` for any other key.
pub(super) fn clip_page_action(key: egui::Key, shift: bool) -> Option<&'static str> {
    Some(match (key, shift) {
        (egui::Key::ArrowLeft, false) => "pianoRoll.selectPreviousNote",
        (egui::Key::ArrowRight, false) => "pianoRoll.selectNextNote",
        (egui::Key::ArrowUp, false) => "pianoRoll.selectHigherNote",
        (egui::Key::ArrowDown, false) => "pianoRoll.selectLowerNote",
        (egui::Key::ArrowLeft, true) => "pianoRoll.earlier",
        (egui::Key::ArrowRight, true) => "pianoRoll.later",
        (egui::Key::ArrowUp, true) => "pianoRoll.up",
        (egui::Key::ArrowDown, true) => "pianoRoll.down",
        _ => return None,
    })
}

/// The control an arrow moves to from the one at `from` among `controls`: Up and Down the nearest
/// in the nearest row above or below (rows are controls whose middles are within half a row of
/// each other), Left and Right the nearest in the same row. `None` where there is none.
pub(super) fn step_control(controls: &[(egui::Id, Rect)], from: Rect, key: NavKey) -> Option<egui::Id> {
    let same_row = |r: &Rect| (r.center().y - from.center().y).abs() < from.height().max(r.height()) / 2.0;
    let pick = |candidates: Vec<&(egui::Id, Rect)>, score: &dyn Fn(&Rect) -> (f32, f32)| {
        candidates
            .into_iter()
            .min_by(|a, b| {
                let (a, b) = (score(&a.1), score(&b.1));
                a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .map(|(id, _)| *id)
    };
    match key {
        NavKey::Up | NavKey::Down => {
            let down = key == NavKey::Down;
            let beyond: Vec<_> = controls
                .iter()
                .filter(|(_, r)| {
                    !same_row(r) && if down { r.center().y > from.center().y } else { r.center().y < from.center().y }
                })
                .collect();
            pick(beyond, &|r| ((r.center().y - from.center().y).abs().round(), (r.left() - from.left()).abs()))
        }
        NavKey::Left | NavKey::Right => {
            let right = key == NavKey::Right;
            let along: Vec<_> = controls
                .iter()
                .filter(|(_, r)| {
                    same_row(r)
                        && if right {
                            r.center().x > from.center().x + 0.5
                        } else {
                            r.center().x < from.center().x - 0.5
                        }
                })
                .collect();
            pick(along, &|r| ((r.center().x - from.center().x).abs(), 0.0))
        }
        NavKey::Enter => None,
    }
}

impl App {
    /// At the start of a frame in tablet mode: the keys the keyboard on the screen takes (its
    /// arrows move along its keys, Enter presses the one it is on, Escape hides it), and whether
    /// the focus shows.
    pub(super) fn tablet_nav_keys(&mut self, ctx: &egui::Context) {
        self.tablet.nav_count = 0;
        self.tablet.nav_rects.clear();
        let frame = ctx.cumulative_pass_nr();
        if self.tablet.nav_enter.is_some_and(|at| frame > at + 1) {
            self.tablet.nav_enter = None;
        }
        let (arrows, pressed_pointer) = ctx.input(|i| {
            let arrows = i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key, pressed: true, .. } if matches!(key,
                    egui::Key::ArrowUp | egui::Key::ArrowDown | egui::Key::ArrowLeft | egui::Key::ArrowRight | egui::Key::Enter))
            });
            (arrows, i.pointer.any_pressed())
        });
        if arrows {
            self.tablet.nav_shown = true;
        } else if pressed_pointer || self.tablet.touches.list.iter().any(|t| t.new) {
            self.tablet.nav_shown = false;
        }
        // The keyboard on the screen, while it shows: its keys take the arrows, Enter and Escape.
        let keyboard = &mut self.tablet.keyboard;
        if let Some(target) = keyboard.target.filter(|t| keyboard.hidden_for != Some(*t)) {
            let rows = super::tablet_keyboard::rows();
            let mut press = None;
            let mut hide = false;
            ctx.input_mut(|i| {
                i.events.retain(|event| {
                    let egui::Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
                    if !modifiers.is_none() {
                        return true;
                    }
                    let (row, column) = keyboard.focus.unwrap_or((2, 0));
                    let width = |r: usize| rows.get(r).map_or(1, Vec::len);
                    match key {
                        egui::Key::ArrowUp => {
                            let up = row.saturating_sub(1);
                            keyboard.focus = Some((up, column.min(width(up) - 1)));
                        }
                        egui::Key::ArrowDown => {
                            let down = (row + 1).min(rows.len() - 1);
                            keyboard.focus = Some((down, column.min(width(down) - 1)));
                        }
                        egui::Key::ArrowLeft => keyboard.focus = Some((row, column.saturating_sub(1))),
                        egui::Key::ArrowRight => keyboard.focus = Some((row, (column + 1).min(width(row) - 1))),
                        egui::Key::Enter => {
                            press = rows.get(row).and_then(|r| r.get(column)).map(|(k, _)| *k);
                            keyboard.focus = Some((row, column));
                        }
                        egui::Key::Escape => hide = true,
                        _ => return true,
                    }
                    false
                });
            });
            if hide {
                keyboard.hidden_for = Some(target);
                ctx.memory_mut(|m| m.surrender_focus(target));
            } else if let Some(key) = press {
                self.tablet_keyboard_press(ctx, key);
            }
        }
    }

    /// Before the keymap's shortcuts in tablet mode: the clip page's arrows
    /// (`clip_page_action`). The arrows step the note selection, and with SHIFT held (Shift, or
    /// SHIFT on the screen, latched or held) they move the selected notes. The arrows taken here run no shortcut.
    pub(super) fn tablet_clip_keys(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if self.tablet_shows()
            && self.tablet.page == Page::Clip
            && self.tablet.sheet == Sheet::None
            && !ctx.egui_wants_keyboard_input()
            && !egui::Popup::is_any_open(ctx)
            && !self.dialog_holds_actions()
        {
            let screen_shift = self.tablet.shift
                || (self.tablet.touches.active && self.tablet.touches.down_in(self.tablet.shift_rect));
            let mut run = Vec::new();
            ctx.input_mut(|i| {
                i.events.retain(|event| {
                    let egui::Event::Key { key, pressed, modifiers, .. } = event else { return true };
                    let shift = if modifiers.is_none() {
                        screen_shift
                    } else if *modifiers == egui::Modifiers::SHIFT {
                        true
                    } else {
                        return true;
                    };
                    let Some(action) = clip_page_action(*key, shift) else { return true };
                    if *pressed {
                        run.push(action);
                    }
                    false
                });
            });
            if !run.is_empty() {
                self.tablet.nav_shown = true;
                // The clip page is the piano roll's: its keys act there without a click in it first.
                self.piano_roll.focused = true;
            }
            for action in run {
                self.do_action(action, actions);
            }
        }
    }

    /// An arrow or Enter in tablet mode (`selection.*`): the sheet over the page has them first,
    /// then the mixer page and the device page. Whether it was taken; the Launcher and the
    /// Arrangement keep their own.
    pub(super) fn tablet_key(&mut self, action: &str, actions: &mut Vec<Action>) -> bool {
        if !self.tablet_shows() {
            return false;
        }
        let Some(key) = NavKey::of_action(action) else { return false };
        self.tablet.nav_shown = true;
        // A page of Settings: egui's keyboard focus moves through its controls
        // (`tablet_settings_focus`); nothing else acts on the arrows or Enter.
        if self.tablet.io_sheet.is_none() && matches!(self.tablet.sheet, Sheet::Settings(_)) {
            if key != NavKey::Enter {
                self.tablet.settings_move = Some(key);
            }
            return true;
        }
        let frame = self.tablet.frame;
        if self.tablet.io_sheet.is_some() || self.tablet.sheet != Sheet::None {
            if key == NavKey::Enter {
                self.tablet.nav_enter = Some(frame);
            } else {
                let columns = if self.tablet.io_sheet.is_some() { 1 } else { self.tablet.sheet_columns };
                // The project sheet's items are in columns and a row of buttons: the arrows go to
                // the nearest item that way, as on a page of Settings.
                let spatial = (self.tablet.io_sheet.is_none() && self.tablet.sheet == Sheet::Project)
                    .then(|| {
                        let rects = &self.tablet.sheet_rects;
                        let from = *rects.get(self.tablet.sheet_focus)?;
                        let controls: Vec<(egui::Id, Rect)> =
                            rects.iter().enumerate().map(|(i, r)| (egui::Id::unique(("sheet-nav", i)), *r)).collect();
                        let to = step_control(&controls, from, key)?;
                        controls.iter().position(|(id, _)| *id == to)
                    })
                    .flatten();
                self.tablet.sheet_focus = spatial
                    .unwrap_or_else(|| step_focus(self.tablet.sheet_focus, key, self.tablet.sheet_items, columns));
            }
            return true;
        }
        match self.tablet.page {
            Page::Mixer => {
                match key {
                    NavKey::Left | NavKey::Right => {
                        let tracks: Vec<TrackId> = self
                            .session()
                            .map(|s| TrackGrid::build(s.project(), None))
                            .map(|g| super::tablet_mixer::strip_tracks(&g).iter().map(|c| c.track).collect())
                            .unwrap_or_default();
                        let at = self.tablet_track().and_then(|t| tracks.iter().position(|x| *x == t));
                        let next = match (at, key) {
                            (None, _) => 0,
                            (Some(i), NavKey::Left) => i.saturating_sub(1),
                            (Some(i), _) => (i + 1).min(tracks.len().saturating_sub(1)),
                        };
                        if let Some(track) = tracks.get(next) {
                            self.select_tracks(vec![*track]);
                            self.tablet.bank = next / super::tablet_mixer::BANK;
                        }
                    }
                    NavKey::Up => self.tablet.mixer_focus = self.tablet.mixer_focus.saturating_sub(1),
                    NavKey::Down => {
                        self.tablet.mixer_focus =
                            (self.tablet.mixer_focus + 1).min(self.tablet.mixer_items.saturating_sub(1));
                    }
                    NavKey::Enter => self.tablet.nav_enter = Some(frame),
                }
                true
            }
            Page::Device => {
                match key {
                    NavKey::Left => self.do_action("device.selectPrevious", actions),
                    NavKey::Right => self.do_action("device.selectNext", actions),
                    NavKey::Enter => self.do_action("view.plugin", actions),
                    NavKey::Up | NavKey::Down => self.do_action("device.fold", actions),
                }
                true
            }
            _ => false,
        }
    }

    /// Whether the settings sheet shows in tablet mode, its controls taking the arrows and Enter.
    pub(super) fn tablet_settings_keys(&self) -> bool {
        self.tablet_shows() && self.tablet.io_sheet.is_none() && matches!(self.tablet.sheet, Sheet::Settings(_))
    }

    /// After a page of Settings (or the plug-in manager) was drawn on the settings sheet, on its
    /// layer: an arrow moves egui's keyboard focus among the controls the page drew
    /// ([`widgets::offer_key_focus`]): Up and Down to the nearest control in the row above or
    /// below, Left and Right along the row; the first arrow takes the control focused last, or
    /// the first. Enter clicks the control focused (egui: a switch changes, a drop-down or a
    /// button opens), and its outline shows while the keys are in use. The keys never leave the
    /// page for what is behind the sheet.
    pub(super) fn tablet_settings_focus(&mut self, ui: &Ui) {
        let ctx = ui.ctx().clone();
        let controls = widgets::take_key_focus();
        // With a control focused egui has the keys and no shortcut runs: the arrows are read here.
        // With none, the keymap's `selection.*` brought the first one (`tablet_key`).
        let pressed = ctx.input(|i| {
            [
                (egui::Key::ArrowUp, NavKey::Up),
                (egui::Key::ArrowDown, NavKey::Down),
                (egui::Key::ArrowLeft, NavKey::Left),
                (egui::Key::ArrowRight, NavKey::Right),
            ]
            .into_iter()
            .find(|(k, _)| i.key_pressed(*k) && i.modifiers.is_none())
            .map(|(_, key)| key)
        });
        let key = self.tablet.settings_move.take().or(pressed);
        if key.is_some() {
            self.tablet.nav_shown = true;
        }
        let focused = ctx.memory(|m| m.focused());
        let at = focused.or(self.tablet.settings_focus).and_then(|id| controls.iter().find(|(c, _)| *c == id));
        let typing = focused.is_some_and(|id| egui::text_edit::TextEditState::load(&ctx, id).is_some());
        if let Some(key) = key
            && !typing
        {
            let target = match at {
                Some((_, from)) => step_control(&controls, *from, key),
                None => controls.first().map(|(id, _)| *id),
            };
            if let Some(id) = target.or(at.map(|(id, _)| *id)) {
                // Ours, not egui's: its own move would look across every layer.
                ctx.memory_mut(|m| {
                    m.request_focus(id);
                    m.move_focus(egui::FocusDirection::None);
                });
                self.tablet.settings_focus = Some(id);
            }
        } else if let Some((id, _)) = focused.and_then(|id| controls.iter().find(|(c, _)| *c == id)) {
            self.tablet.settings_focus = Some(*id);
        }
        let shown = ctx.memory(|m| m.focused()).and_then(|id| controls.iter().find(|(c, _)| *c == id));
        if self.tablet.nav_shown
            && let Some((_, rect)) = shown
        {
            super::tablet_mixer::focus_ring(ui, *rect);
        }
    }

    /// One item the keys can reach on the sheet drawn now, in `rect`: its outline while the keys
    /// are on it. Whether Enter acted on it.
    pub(super) fn nav_item(&mut self, ui: &Ui, rect: Rect) -> bool {
        let index = self.tablet.nav_count;
        self.tablet.nav_count += 1;
        self.tablet.nav_rects.push(rect);
        let focused = self.tablet.nav_shown && index == self.tablet.sheet_focus;
        if focused {
            super::tablet_mixer::focus_ring(ui, rect);
        }
        if focused && self.tablet.nav_enter.is_some() {
            self.tablet.nav_enter = None;
            return true;
        }
        false
    }

    /// The notes the deck's pads, keys and chords hold now: each control's keys and the track
    /// they sound on (`None` for the live input), for tests.
    #[doc(hidden)]
    pub fn tablet_deck_held(&self) -> Vec<(Vec<u8>, Option<u64>)> {
        self.tablet
            .held
            .iter()
            .map(|h| {
                let track = match h.target {
                    Some(super::tablet_deck::DeckTarget::Track(t)) => Some(t),
                    _ => None,
                };
                (h.keys.clone(), track)
            })
            .collect()
    }

    /// Shows or hides Options › System settings… and the menu page's SYSTEM tile, whatever
    /// `SUHINA_SYSTEM_SETTINGS_CMD` says, for tests.
    #[doc(hidden)]
    pub fn set_system_settings_available(&mut self, available: bool) {
        self.system_settings = available;
    }

    /// The mixer's bank (from 0) and how far the Launcher is scrolled sideways, for tests.
    #[doc(hidden)]
    pub fn tablet_bank_and_scroll(&self) -> (usize, f32) {
        (self.tablet.bank, self.view.scroll.x)
    }

    /// The item the keys are on in the sheet shown, and how many it has, for tests.
    #[doc(hidden)]
    pub fn tablet_sheet_focus(&self) -> (usize, usize) {
        (self.tablet.sheet_focus, self.tablet.sheet_items)
    }

    /// Whether the list a mixer pill opened shows, for tests.
    #[doc(hidden)]
    pub fn tablet_io_sheet_open(&self) -> bool {
        self.tablet.io_sheet.is_some()
    }

    /// Whether Enter acts on the mixer's item `index` of the selected strip: taken once.
    pub(super) fn nav_enter_on(&mut self, focused: bool) -> bool {
        if focused && self.tablet.nav_enter.is_some() {
            self.tablet.nav_enter = None;
            return true;
        }
        false
    }
}

#[cfg(test)]
#[path = "tablet_nav_tests.rs"]
mod tests;
