// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The keyboard's areas: where the arrows, Enter and Escape act (`docs/spec/keyboard-areas.md`).
//! The browser has the keys while its list is focused; otherwise the Launcher view's slots, its
//! mixer or the device panel do. F6 and Shift+F6 go round the areas; an arrow pressed at an
//! area's edge goes to the area beside it, as the areas lie on the screen.

use super::*;
use crate::session::session_view::Step;

/// An area that takes the arrows, Enter and Escape, besides the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyArea {
    Launcher,
    Mixer,
    Devices,
}

/// Where the keys are, the browser included, in the order F6 goes round them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Browser,
    Launcher,
    Mixer,
    Devices,
}

const ROUND: [Place; 4] = [Place::Browser, Place::Launcher, Place::Mixer, Place::Devices];

/// The place after `from` (or before it, `back`) among those `shown`, going round.
pub(crate) fn next_place(from: Place, back: bool, shown: impl Fn(Place) -> bool) -> Place {
    let at = ROUND.iter().position(|p| *p == from).unwrap_or(1);
    for step in 1..=ROUND.len() {
        let index = if back { (at + ROUND.len() * 2 - step) % ROUND.len() } else { (at + step) % ROUND.len() };
        if let Some(place) = ROUND.get(index).copied().filter(|p| shown(*p)) {
            return place;
        }
    }
    from
}

/// Where Up or Down goes from `at` among a strip's `fields` I/O fields (`None` is the strip
/// itself): to another field, back to the strip, or out of the mixer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IoStep {
    Field(Option<usize>),
    Leave,
}

pub(crate) fn io_step(at: Option<usize>, down: bool, fields: usize) -> IoStep {
    match (at, down) {
        (None, true) if fields > 0 => IoStep::Field(Some(0)),
        (None, _) => IoStep::Leave,
        (Some(i), true) if i + 1 < fields => IoStep::Field(Some(i + 1)),
        (Some(_), true) => IoStep::Leave,
        (Some(0), false) => IoStep::Field(None),
        (Some(i), false) => IoStep::Field(Some(i - 1)),
    }
}

/// The item `step` (−1 or +1) from `current` among `count`, or `None` past either end.
pub(crate) fn step_index(current: Option<usize>, step: isize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match current {
        None => Some(0),
        Some(at) => at.checked_add_signed(step).filter(|next| *next < count),
    }
}

impl App {
    /// Where the keys are now.
    pub(super) fn key_place(&self) -> Place {
        if self.browser.list_focused && self.browser_part > 0.001 {
            return Place::Browser;
        }
        match self.key_area {
            KeyArea::Launcher => Place::Launcher,
            KeyArea::Mixer => Place::Mixer,
            KeyArea::Devices => Place::Devices,
        }
    }

    fn place_shown(&self, place: Place) -> bool {
        match place {
            Place::Browser => self.browser_part > 0.001,
            Place::Launcher => true,
            Place::Mixer | Place::Devices => self.shown == View::Session,
        }
    }

    /// F6 (`view.nextArea`) and Shift+F6 (`view.previousArea`).
    pub(super) fn cycle_key_area(&mut self, back: bool) {
        let to = next_place(self.key_place(), back, |p| self.place_shown(p));
        self.enter_place(to);
    }

    /// Gives the keys to `place`, with something selected in it to act on.
    pub(super) fn enter_place(&mut self, place: Place) {
        self.browser.list_focused = place == Place::Browser;
        match place {
            Place::Browser => {
                if self.browser.selected.is_empty() {
                    crate::browser::browser_view::step_selection(&mut self.browser, 1);
                }
                self.status = Status::Hint("Browser: arrows move, Enter adds or opens, Escape goes back".into());
            }
            Place::Launcher => {
                self.key_area = KeyArea::Launcher;
                self.view.io_focus = None;
                if self.shown == View::Session && self.view.selected_slot.is_none() {
                    let first = self.mixer_tracks().first().copied();
                    let track = self.view.selected.filter(|t| *t != TrackId::MAIN).or(first);
                    if let Some(track) = track {
                        self.view.select_slot(track, 0);
                        self.view.reveal = Some(track);
                        self.view.reveal_scene = Some(0);
                    }
                }
            }
            Place::Mixer => {
                self.key_area = KeyArea::Mixer;
                if self.view.selected.is_none() {
                    self.view.selected = self.mixer_tracks().first().copied();
                }
                self.status = Status::Hint("Mixer: Left and Right choose the track, Enter shows its devices".into());
            }
            Place::Devices => {
                self.key_area = KeyArea::Devices;
                self.view.io_focus = None;
                if let Some(track) = self.view.selected {
                    self.view.open_devices = Some(track);
                    if self.selected_device.as_ref().is_none_or(|(t, _)| *t != track)
                        && self.device_count(track).unwrap_or(0) > 0
                    {
                        self.selected_device = Some((track, detail_view::DeviceAt::at(0)));
                    }
                    self.device_focus = true;
                }
                self.status = Status::Hint("Devices: Left and Right choose the device, Enter opens its editor".into());
            }
        }
    }

    /// The tracks of the Launcher's mixer from left to right, folders left out.
    fn mixer_tracks(&self) -> Vec<TrackId> {
        self.session()
            .map(|s| TrackGrid::build(s.project(), None))
            .map(|g| g.columns.iter().filter(|c| !c.folder).map(|c| c.track).collect())
            .unwrap_or_default()
    }

    /// An arrow or Enter (`selection.*`) in the mixer or the device panel. Whether it was taken.
    pub(super) fn area_key(&mut self, action: &str, actions: &mut Vec<Action>) -> bool {
        if self.shown != View::Session {
            return false;
        }
        match (self.key_area, action) {
            (KeyArea::Launcher, _) => return false,
            (KeyArea::Mixer, "selection.left" | "selection.right") => {
                let tracks = self.mixer_tracks();
                let at = self.view.selected.and_then(|t| tracks.iter().position(|x| *x == t));
                let step = if action == "selection.left" { -1 } else { 1 };
                if let Some(track) = step_index(at, step, tracks.len()).and_then(|i| tracks.get(i)) {
                    self.view.selected = Some(*track);
                    self.view.selected_tracks = vec![*track];
                    self.view.reveal = Some(*track);
                }
            }
            (KeyArea::Mixer, "selection.up" | "selection.down") => {
                // Through the strip's I/O fields while they show, then out of the mixer.
                let down = action == "selection.down";
                let fields = if self.view.show_io { crate::session::mixer_io::FIELDS } else { 0 };
                match io_step(self.view.io_focus, down, fields) {
                    IoStep::Field(at) => self.view.io_focus = at,
                    IoStep::Leave => {
                        self.view.io_focus = None;
                        if down {
                            self.enter_place(Place::Devices);
                        } else {
                            self.view.selected_slot = None;
                            self.enter_place(Place::Launcher);
                        }
                    }
                }
            }
            (KeyArea::Mixer, "selection.launch") => {
                if self.view.io_focus.is_some() {
                    self.view.io_open = true;
                } else if let Some(track) = self.view.selected {
                    self.view.open_devices = Some(track);
                }
            }
            (KeyArea::Devices, "selection.left" | "selection.right") => {
                let Some(track) = self.view.selected else { return true };
                let count = self.device_count(track).unwrap_or(0);
                let at = self.selected_device.as_ref().filter(|(t, _)| *t == track).and_then(|(_, at)| at.index());
                let step = if action == "selection.left" { -1 } else { 1 };
                if let Some(next) = step_index(at, step, count) {
                    self.selected_device = Some((track, detail_view::DeviceAt::at(next)));
                    self.device_picks = vec![(track, detail_view::DeviceAt::at(next))];
                    self.device_focus = true;
                }
            }
            (KeyArea::Devices, "selection.up") => self.enter_place(Place::Mixer),
            (KeyArea::Devices, "selection.down") => {}
            (KeyArea::Devices, "selection.launch") => {
                if let Some((track, at)) = self.selected_device.clone()
                    && let Some(index) = at.index()
                {
                    actions.push(Action::new("device.openEditor", json!({ "track": track.0, "device": index })));
                }
            }
            _ => return false,
        }
        true
    }

    /// An arrow in the Launcher's slots that has nowhere to go: at the left edge the browser
    /// takes the keys, at the bottom the mixer does.
    pub(super) fn launcher_edge(&mut self, step: Step) {
        match step {
            Step::Left if self.place_shown(Place::Browser) => self.enter_place(Place::Browser),
            Step::Down => self.enter_place(Place::Mixer),
            _ => {}
        }
    }

    /// Escape in the mixer or the device panel gives the keys back to the Launcher's slots.
    /// Whether it was taken.
    pub(super) fn area_escape(&mut self, ui: &Ui) -> bool {
        if self.key_area == KeyArea::Launcher || self.key_place() == Place::Browser {
            return false;
        }
        if !ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            return false;
        }
        self.enter_place(Place::Launcher);
        true
    }

    /// A press of the pointer leaves the keys where the pointer works: in the Launcher's slots.
    pub(super) fn pointer_takes_keys(&mut self, ui: &Ui) {
        if ui.input(|i| i.pointer.any_pressed()) {
            self.key_area = KeyArea::Launcher;
            self.view.io_focus = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f6_goes_round_the_shown_areas() {
        let all = |_: Place| true;
        assert_eq!(next_place(Place::Browser, false, all), Place::Launcher);
        assert_eq!(next_place(Place::Devices, false, all), Place::Browser);
        assert_eq!(next_place(Place::Browser, true, all), Place::Devices);
        // The browser hidden, and the Arrangement shown: only the main view is left.
        let arrangement = |p: Place| p == Place::Launcher;
        assert_eq!(next_place(Place::Launcher, false, arrangement), Place::Launcher);
        let no_browser = |p: Place| p != Place::Browser;
        assert_eq!(next_place(Place::Devices, false, no_browser), Place::Launcher);
    }

    /// The Launcher view of the demo project, the browser hidden, two devices on its first track.
    fn launcher() -> (App, TrackId) {
        let mut app = App::new();
        let mut session = Session::new(crate::demo::demo_project());
        let track = session.project().tracks[0].id;
        session.execute("device.add", &json!({ "track": track.0, "id": "utility" })).unwrap();
        session.execute("device.add", &json!({ "track": track.0, "id": "fm-synth" })).unwrap();
        app.set_session(session, &[]);
        app.shown = View::Session;
        app.browser_part = 0.0;
        (app, track)
    }

    #[test]
    fn the_arrows_walk_from_the_slots_to_the_mixer_and_the_devices_and_escape_comes_back() {
        let (mut app, track) = launcher();
        let mut actions = Vec::new();
        // The first arrow selects a slot to move from, and shows it.
        app.do_action("selection.down", &mut actions);
        assert_eq!(app.view.selected_slot, Some((track, 0)));
        // Down past the last scene: the mixer has the keys; Right picks the next strip.
        for _ in 0..64 {
            if app.key_area == KeyArea::Mixer {
                break;
            }
            app.do_action("selection.down", &mut actions);
        }
        assert_eq!(app.key_area, KeyArea::Mixer);
        app.do_action("selection.right", &mut actions);
        let second = app.view.selected;
        assert!(second.is_some() && second != Some(track));
        app.do_action("selection.left", &mut actions);
        assert_eq!(app.view.selected, Some(track));
        // Down again: the track's devices, the first picked; Right picks the second.
        app.do_action("selection.down", &mut actions);
        assert_eq!(app.key_area, KeyArea::Devices);
        assert_eq!(app.selected_device, Some((track, detail_view::DeviceAt::at(0))));
        app.do_action("selection.right", &mut actions);
        assert_eq!(app.selected_device, Some((track, detail_view::DeviceAt::at(1))));
        app.do_action("selection.right", &mut actions);
        assert_eq!(app.selected_device, Some((track, detail_view::DeviceAt::at(1))), "it stops at the end");
        // F6 goes round: from the devices (the browser hidden) back to the slots.
        app.do_action("view.nextArea", &mut actions);
        assert_eq!(app.key_area, KeyArea::Launcher);
        assert!(actions.is_empty(), "moving between areas runs no command: {actions:?}");
    }

    #[test]
    fn up_and_down_walk_the_io_fields_between_the_strip_and_the_areas_beside() {
        assert_eq!(io_step(None, true, 5), IoStep::Field(Some(0)));
        assert_eq!(io_step(Some(4), true, 5), IoStep::Leave);
        assert_eq!(io_step(Some(0), false, 5), IoStep::Field(None));
        assert_eq!(io_step(None, false, 5), IoStep::Leave);
        // The section hidden: Up and Down leave the mixer at once.
        assert_eq!(io_step(None, true, 0), IoStep::Leave);
    }

    #[test]
    fn a_step_stops_at_either_end() {
        assert_eq!(step_index(None, 1, 3), Some(0));
        assert_eq!(step_index(Some(0), -1, 3), None);
        assert_eq!(step_index(Some(1), 1, 3), Some(2));
        assert_eq!(step_index(Some(2), 1, 3), None);
        assert_eq!(step_index(Some(0), 1, 0), None);
    }
}
