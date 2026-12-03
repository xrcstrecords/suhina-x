// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's deck (`docs/spec/tablet-mode.md` › Deck): pads and keys that play the selected
//! track through the live input the computer keyboard plays, eight knobs on the track's macros
//! or its device's parameters, a mute pad for each track, a small mixer, and sixteen steps of
//! the open clip. Every change is a command Suhina has: `track.setMute`, `track.setVolume`,
//! `device.setParam`, `note.add` and `note.delete`.

use super::tablet::font;
use super::*;
use crate::kit::element::{self as el, Checked, Muted, Playing, Selected};
use crate::settings::tablet_settings::DeckMode;
use egui::{Color32, Response};
use serde_json::json;
use suhina_engine::LiveEvent;

/// How many pads, mute pads and strips the deck shows at most.
const PADS: usize = 16;
/// How many faders the deck's mixer shows at once.
pub(super) const DECK_FADERS: usize = 8;
/// The width of the deck mixer's < BANK and BANK > column.
const DECK_BANK_WIDTH: f32 = 110.0;
/// The velocity the pads and keys play at, 0 to 1.
const VELOCITY: f32 = 0.8;
/// A knob's or fader's travel for a drag of this many points (ten times that with SHIFT).
const DRAG_TRAVEL: f32 = 160.0;

/// One of the deck's eight knobs: what it shows and what it sets.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct DeckKnob {
    pub label: String,
    /// Where its dial sits, 0 to 1.
    pub normalized: f64,
    /// The device's index on the track, and the parameter's id.
    pub device: usize,
    pub param: String,
    /// A plug-in's parameter: its own range, which the knob's travel spans (it is set by value).
    pub range: Option<(f64, f64)>,
}

/// The eight knobs for `track`'s chain: the macros of its first device group, or else the first
/// eight parameters of the device `selected` (the first device when none is): one of Suhina's
/// own, or a plug-in, whose `listed` parameters it shows: those it is configured to show, in
/// their order (`Device::shown_params`), or the first it lists.
pub(super) fn deck_knobs(
    project: &suhina_engine::model::Project,
    track: TrackId,
    selected: Option<usize>,
    listed: Option<&[suhina_plugins::ParamInfo]>,
) -> Vec<DeckKnob> {
    use suhina_engine::model::DeviceKind;
    let Some(channel) = project.channel_of_track(track) else { return Vec::new() };
    let value_of = |device: &suhina_engine::model::Device, id: &str| {
        device.params.iter().rev().find(|p| p.id == id).map(|p| p.value)
    };
    if let Some((index, device, group)) = channel.devices.iter().enumerate().find_map(|(i, d)| match &d.kind {
        DeviceKind::Group(group) => Some((i, d, group)),
        _ => None,
    }) {
        return group
            .macros
            .iter()
            .enumerate()
            .take(8)
            .map(|(n, m)| {
                let id = format!("macro.{}", n + 1);
                let label = if m.name.trim().is_empty() { format!("Macro {}", n + 1) } else { m.name.clone() };
                DeckKnob {
                    label,
                    normalized: value_of(device, &id).unwrap_or(0.0).clamp(0.0, 1.0),
                    device: index,
                    param: id,
                    range: None,
                }
            })
            .collect();
    }
    let index = selected.filter(|i| *i < channel.devices.len()).unwrap_or(0);
    let Some(device) = channel.devices.get(index) else { return Vec::new() };
    if let (DeviceKind::Clap { .. } | DeviceKind::Vst3 { .. } | DeviceKind::Vst2 { .. }, Some(list)) =
        (&device.kind, listed)
    {
        let usable = |p: &&suhina_plugins::ParamInfo| !p.hidden && !p.read_only && p.min < p.max;
        let shown = device.shown_params();
        let chosen: Vec<&suhina_plugins::ParamInfo> = if shown.is_empty() {
            list.iter().filter(usable).take(8).collect()
        } else {
            shown.iter().filter_map(|id| list.iter().find(|p| p.id.to_string() == *id)).filter(usable).take(8).collect()
        };
        return chosen
            .into_iter()
            .map(|p| {
                let id = p.id.to_string();
                let value = value_of(device, &id).unwrap_or(p.value).clamp(p.min, p.max);
                DeckKnob {
                    label: if p.name.is_empty() { id.clone() } else { p.name.clone() },
                    normalized: (value - p.min) / (p.max - p.min),
                    device: index,
                    param: id,
                    range: Some((p.min, p.max)),
                }
            })
            .collect();
    }
    let DeviceKind::Builtin(id) = &device.kind else { return Vec::new() };
    let Some(info) = suhina_device_registry::info(id) else { return Vec::new() };
    info.params
        .iter()
        .filter(|p| {
            matches!(p.kind, suhina_device_api::ParamKind::Continuous(_) | suhina_device_api::ParamKind::Integer)
        })
        .take(8)
        .map(|p| {
            let value = value_of(device, &p.id).map_or(p.default, |v| p.clamp(v));
            DeckKnob {
                label: p.name.to_string(),
                normalized: p.to_normalized(value),
                device: index,
                param: p.id.to_string(),
                range: None,
            }
        })
        .collect()
}

/// The steps of bar `bar` (from 0) of a clip whose bars are `bar_beats` long: for each of the
/// sixteen sixteenths, the indices of the notes that start in it.
pub(super) fn steps_of(notes: &[suhina_engine::model::Note], bar: usize, bar_beats: f64) -> [Vec<usize>; 16] {
    let start = bar as f64 * bar_beats;
    let step = bar_beats / 16.0;
    let mut steps: [Vec<usize>; 16] = Default::default();
    if step.is_nan() || step <= 0.0 {
        return steps;
    }
    for (index, note) in notes.iter().enumerate() {
        let at = (note.time - start) / step;
        if (-1e-6..16.0 - 1e-6).contains(&at) {
            let slot = (at + 1e-6).floor().clamp(0.0, 15.0) as usize;
            if let Some(list) = steps.get_mut(slot) {
                list.push(index);
            }
        }
    }
    steps
}

/// The key a new step plays: the clip's commonest key, or C3.
pub(super) fn step_key(notes: &[suhina_engine::model::Note]) -> u8 {
    let mut counts = [0usize; 128];
    for note in notes {
        if let Some(count) = counts.get_mut(usize::from(note.key)) {
            *count += 1;
        }
    }
    counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .max_by_key(|(key, count)| (**count, std::cmp::Reverse(*key)))
        .map_or(60, |(key, _)| key as u8)
}

/// Where the deck's notes go: the live input, or a track's instrument (`preview.noteOn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeckTarget {
    Live,
    Track(u64),
}

/// The notes a pad, key or chord holds down, and where they sound.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct HeldNotes {
    pub id: Id,
    pub keys: Vec<u8>,
    pub target: Option<DeckTarget>,
}

/// The sixteen pads' keys at `octave` (0 starts at C1): every key up from C1, or with a project
/// key the keys of its scale up from its root.
pub(super) fn pad_keys(key: Option<suhina_engine::model::Scale>, octave: i32) -> Vec<Option<u8>> {
    let base = 36 + 12 * octave;
    match key {
        None => (0..PADS as i32).map(|i| u8::try_from(base + i).ok().filter(|k| *k <= 127)).collect(),
        Some(scale) => {
            let steps = scale.mode.semitones();
            let count = steps.len().max(1);
            (0..PADS)
                .map(|i| {
                    let step = i32::from(steps.get(i % count).copied().unwrap_or(0));
                    let key = base + i32::from(scale.root()) + 12 * (i / count) as i32 + step;
                    u8::try_from(key).ok().filter(|k| *k <= 127)
                })
                .collect()
        }
    }
}

/// The keys of the chord on `degree` (from 0, the root; one past the last degree is the root an
/// octave up) of `scale`: its scale's notes stacked in thirds, three of them, four for a
/// `seventh`, from the octave of C3 (`octave` moves it).
pub(super) fn chord_keys(scale: suhina_engine::model::Scale, degree: usize, seventh: bool, octave: i32) -> Vec<u8> {
    let steps = scale.mode.semitones();
    let count = steps.len();
    if count == 0 {
        return Vec::new();
    }
    let base = 48 + 12 * octave + i32::from(scale.root());
    let note =
        |n: usize| -> i32 { base + 12 * (n / count) as i32 + i32::from(steps.get(n % count).copied().unwrap_or(0)) };
    let voices = if seventh { 4 } else { 3 };
    (0..voices).filter_map(|v| u8::try_from(note(degree + 2 * v)).ok().filter(|k| *k <= 127)).collect()
}

/// A chord pad's word: the degree as a roman numeral (upper case for a major third, lower for a
/// minor one, ° for a diminished fifth, + for an augmented one, 7 or maj7 for a seventh) and the
/// chord's root.
pub(super) fn chord_label(scale: suhina_engine::model::Scale, degree: usize, seventh: bool) -> String {
    const ROMAN: [&str; 8] = ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii"];
    let keys = chord_keys(scale, degree, seventh, 0);
    let (Some(root), Some(third), Some(fifth)) = (keys.first(), keys.get(1), keys.get(2)) else {
        return String::new();
    };
    let count = scale.mode.semitones().len().max(1);
    let numeral = ROMAN.get(degree % count).copied().unwrap_or("i");
    let major = third - root == 4;
    let mut word = if major { numeral.to_uppercase() } else { numeral.to_string() };
    let seventh = keys.get(3).map(|top| top - root);
    match (fifth - root, seventh) {
        // A diminished triad with a minor seventh: half-diminished.
        (6, Some(10)) => word.push('ø'),
        (6, _) => word.push('°'),
        (8, _) => word.push('+'),
        _ => {}
    }
    match seventh {
        Some(11) => word.push_str("maj7"),
        Some(_) => word.push('7'),
        None => {}
    }
    let name = suhina_engine::model::ROOT_NAMES.get(usize::from(root % 12)).copied().unwrap_or("C");
    format!("{word} {name}")
}

fn color(rgb: suhina_engine::model::Rgb) -> Color32 {
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

/// A pad of the deck: `deck-pad[kind]` in `color`, `label` on it. Returns its response.
fn pad(
    ui: &Ui,
    rect: Rect,
    id: Id,
    (label, name): (&str, &str),
    kind: &str,
    states: [bool; 4],
    tint: Color32,
) -> Response {
    let [checked, playing, muted, selected] = states;
    let response = ui.interact(rect, id, Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, checked, name));
    let style = el::DECK_PAD
        .attribute("kind", kind)
        .color(tint)
        .attr(Checked, checked)
        .attr(Playing, playing)
        .attr(Muted, muted)
        .attr(Selected, selected)
        .response(&response)
        .enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, checked, 6.0);
    widgets::text_in(ui.painter(), rect.shrink(6.0), Align2::CENTER_CENTER, label, font(), ink);
    response
}

impl App {
    pub(super) fn tablet_deck(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        grid: &TrackGrid,
        mode: DeckMode,
        actions: &mut Vec<Action>,
    ) {
        let inner = rect.shrink(8.0);
        // The notes held on a track that is no longer the selected one end: the pads and keys
        // always play the selected track.
        let target = self.deck_target(grid);
        if self.tablet.held.iter().any(|h| h.target != target) {
            self.release_deck_notes(actions);
        }
        match mode {
            DeckMode::Pads => self.deck_pads(ui, inner, grid, actions),
            DeckMode::Keys => self.deck_keys(ui, inner, grid, actions),
            DeckMode::Chords => self.deck_chords(ui, inner, grid, actions),
            DeckMode::Knobs => self.deck_knobs(ui, inner, actions),
            DeckMode::Mute => self.deck_mutes(ui, inner, grid, actions),
            DeckMode::Mix => self.deck_mix(ui, inner, grid, actions),
            DeckMode::Steps => self.deck_steps(ui, inner, actions),
        }
        if !matches!(mode, DeckMode::Pads | DeckMode::Keys | DeckMode::Chords) && !self.tablet.held.is_empty() {
            self.release_deck_notes(actions);
        }
    }

    /// Where the pads, keys and chords play: the selected track. An armed track that hears every
    /// MIDI port plays them through the live input, as a controller's keys (so they record and
    /// monitor alike); any other track through its instrument as the piano roll's keys do
    /// (`preview.noteOn`), armed or not.
    fn deck_target(&self, grid: &TrackGrid) -> Option<DeckTarget> {
        let track = self.tablet_track()?;
        let column = grid.columns.iter().find(|c| c.track == track)?;
        let live = column.armed && column.midi_input.port == suhina_engine::model::MidiPort::All;
        Some(if live { DeckTarget::Live } else { DeckTarget::Track(u64::from(track.0)) })
    }

    /// Ends every note the pads, keys and chords hold.
    pub(super) fn release_deck_notes(&mut self, actions: &mut Vec<Action>) {
        let input = self.projects.live_input();
        for held in std::mem::take(&mut self.tablet.held) {
            for key in held.keys {
                match held.target {
                    Some(DeckTarget::Live) => {
                        input.send(LiveEvent::NoteOff { key });
                    }
                    Some(DeckTarget::Track(track)) => {
                        actions.push(Action::new("preview.noteOff", json!({ "track": track, "key": key })));
                    }
                    None => {}
                }
            }
        }
    }

    /// The notes `keys` held down on the control `id` while `down`, let go when not, on the
    /// selected track ([`App::deck_target`]).
    fn deck_note(&mut self, id: Id, keys: &[u8], down: bool, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let held = self.tablet.held.iter().position(|h| h.id == id);
        match (down, held) {
            (true, None) => {
                let target = self.deck_target(grid);
                match target {
                    Some(DeckTarget::Live) => {
                        let input = self.projects.live_input();
                        for key in keys {
                            input.send(LiveEvent::NoteOn { key: *key, velocity: VELOCITY });
                        }
                    }
                    Some(DeckTarget::Track(track)) if !keys.is_empty() => {
                        actions.push(Action::new(
                            "preview.noteOn",
                            json!({ "track": track, "keys": keys, "velocity": VELOCITY * 127.0, "add": true }),
                        ));
                    }
                    _ => {}
                }
                self.tablet.held.push(HeldNotes { id, keys: keys.to_vec(), target });
            }
            (false, Some(index)) => {
                let held = self.tablet.held.swap_remove(index);
                let input = self.projects.live_input();
                for key in held.keys {
                    match held.target {
                        Some(DeckTarget::Live) => {
                            input.send(LiveEvent::NoteOff { key });
                        }
                        Some(DeckTarget::Track(track)) => {
                            actions.push(Action::new("preview.noteOff", json!({ "track": track, "key": key })));
                        }
                        None => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether a pad is held: by a finger that went down on it, or by the mouse.
    fn pad_down(&self, rect: Rect, response: &Response) -> bool {
        if self.tablet.touches.active {
            self.tablet.touches.down_in(rect)
        } else {
            response.is_pointer_button_down_on()
        }
    }

    /// How many times a pad was tapped this frame: once for each finger that went down on it, or
    /// a click of the mouse.
    pub(super) fn pad_taps(&self, rect: Rect, response: &Response) -> usize {
        if self.tablet.touches.active { self.tablet.touches.taps_in(rect) } else { usize::from(response.clicked()) }
    }

    /// The project's key, if it has one.
    pub(super) fn project_key(&self) -> Option<suhina_engine::model::Scale> {
        self.session().and_then(|s| s.project().default_scale)
    }

    fn deck_hint(ui: &Ui, rect: Rect, text: &str) {
        let style = el::LABEL.attribute("kind", "hint").enter();
        widgets::text_in(ui.painter(), rect, Align2::CENTER_CENTER, text, font(), style.color());
    }

    /// The selected track's color, for the pads.
    fn deck_tint(&self, grid: &TrackGrid) -> Color32 {
        self.tablet_track()
            .and_then(|t| grid.columns.iter().find(|c| c.track == t))
            .map_or(Color32::GRAY, |c| color(c.color))
    }

    /// Sixteen pads in two rows, the bottom one first: the keys from C1 up, or with a project key
    /// the keys of its scale from its root (the octave buttons move them).
    fn deck_pads(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let tint = self.deck_tint(grid);
        let keys = pad_keys(self.project_key(), self.tablet.octave);
        let (columns, rows) = (8, 2);
        let size = Vec2::new((rect.width() - 6.0 * 7.0) / 8.0, (rect.height() - 6.0) / 2.0);
        for (index, key) in keys.iter().enumerate().take(columns * rows) {
            let (column, row) = (index % columns, index / columns);
            // The first row is the bottom one, as on a drum machine's pads.
            let at = Pos2::new(
                rect.left() + column as f32 * (size.x + 6.0),
                rect.bottom() - (row as f32 + 1.0) * size.y - row as f32 * 6.0,
            );
            let Some(key) = *key else { continue };
            let id = Id::unique(("deck-pad", index));
            let held = self.tablet.held.iter().any(|h| h.id == id);
            let name = crate::interaction::key_name::key_name(key);
            let pad_rect = Rect::from_min_size(at, size);
            let root = self.project_key().is_some_and(|s| key % 12 == s.root());
            let kind = if root { "root" } else { "note" };
            let response =
                pad(ui, pad_rect, id, (&name, &format!("Pad {name}")), kind, [held, held, false, false], tint);
            let down = self.pad_down(pad_rect, &response);
            self.deck_note(id, &[key], down, grid, actions);
        }
    }

    /// Two octaves of keys from C3 (the octave buttons move them); with a project key, the keys
    /// of its scale are marked (`deck-pad[kind][scale]`).
    fn deck_keys(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        // 60 is C3 (`key_name`), as the pads' 36 is C1.
        let base = 60 + 12 * self.tablet.octave;
        let scale = self.project_key();
        const WHITE: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
        const BLACK: [(i32, f32); 5] = [(1, 1.0), (3, 2.0), (6, 4.0), (8, 5.0), (10, 6.0)];
        let whites = 14;
        let width = rect.width() / whites as f32;
        let mut pressed = Vec::new();
        // The black keys first: they are on top, so they take the touch.
        for octave in 0..2 {
            for (semitone, edge) in BLACK {
                let Ok(key) = u8::try_from(base + octave * 12 + semitone) else { continue };
                if key > 127 {
                    continue;
                }
                let x = rect.left() + (octave as f32 * 7.0 + edge) * width - width * 0.3;
                let key_rect =
                    Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(width * 0.6, rect.height() * 0.6));
                pressed.push((key, key_rect, "black"));
            }
        }
        for octave in 0..2 {
            for (n, semitone) in WHITE.iter().enumerate() {
                let Ok(key) = u8::try_from(base + octave * 12 + semitone) else { continue };
                if key > 127 {
                    continue;
                }
                let x = rect.left() + (octave as f32 * 7.0 + n as f32) * width;
                pressed.push((
                    key,
                    Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(width - 3.0, rect.height())),
                    "white",
                ));
            }
        }
        // Each finger (or the mouse) plays the key it is on now, the black keys taking it first,
        // so a finger slides from key to key.
        let points: Vec<Pos2> = if self.tablet.touches.active {
            self.tablet.touches.positions().map(|(_, p)| p).collect()
        } else if ui.input(|i| i.pointer.primary_down()) {
            ui.ctx().pointer_interact_pos().into_iter().collect()
        } else {
            Vec::new()
        };
        let mut down_keys = Vec::new();
        for point in points {
            if let Some((key, _, _)) = pressed.iter().find(|(_, r, _)| r.contains(point)) {
                down_keys.push(*key);
            }
        }
        // Drawn white first, so the black keys lie over them.
        for (key, key_rect, kind) in pressed.iter().rev() {
            let id = Id::unique(("deck-key", *key));
            let down = down_keys.contains(key);
            let name = crate::interaction::key_name::key_name(*key);
            let label = if *kind == "white" && key % 12 == 0 { name.clone() } else { String::new() };
            let mark = match scale {
                Some(s) if key % 12 == s.root() => "root",
                Some(s) if s.contains(*key) => "in",
                Some(_) => "out",
                None => "",
            };
            let response = ui.interact(*key_rect, id, Sense::click_and_drag());
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, down, format!("Key {name}")));
            let style = el::DECK_PAD
                .attribute("kind", kind)
                .attribute("scale", mark)
                .color(Color32::WHITE)
                .attr(Checked, down)
                .attr(Playing, down)
                .response(&response)
                .enter();
            let ink = widgets::hover_face(ui, ui.painter(), *key_rect, &style, &response, down, 6.0);
            widgets::text_in(ui.painter(), key_rect.shrink(6.0), Align2::CENTER_BOTTOM, &label, font(), ink);
            drop(style);
            self.deck_note(id, &[*key], down, grid, actions);
        }
    }

    /// Chords of the project's key (C major without one): the bottom row its triads on each
    /// degree, I to vii and I an octave up, the top row their sevenths. A pad holds its chord.
    fn deck_chords(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let tint = self.deck_tint(grid);
        let scale =
            self.project_key().or_else(|| suhina_engine::model::Scale::new(0, suhina_engine::model::ScaleMode::Major));
        let Some(scale) = scale else { return };
        let degrees = scale.mode.semitones().len();
        let columns = degrees + 1;
        let size =
            Vec2::new((rect.width() - 6.0 * (columns as f32 - 1.0)) / columns as f32, (rect.height() - 6.0) / 2.0);
        for row in 0..2 {
            let seventh = row == 1;
            for column in 0..columns {
                let at = Pos2::new(
                    rect.left() + column as f32 * (size.x + 6.0),
                    rect.bottom() - (row as f32 + 1.0) * size.y - row as f32 * 6.0,
                );
                let keys = chord_keys(scale, column, seventh, self.tablet.octave);
                if keys.is_empty() {
                    continue;
                }
                let label = chord_label(scale, column, seventh);
                let id = Id::unique(("deck-chord", row, column));
                let held = self.tablet.held.iter().any(|h| h.id == id);
                let pad_rect = Rect::from_min_size(at, size);
                let response = pad(
                    ui,
                    pad_rect,
                    id,
                    (&label, &format!("Chord {label}")),
                    "chord",
                    [held, held, false, false],
                    tint,
                );
                let down = self.pad_down(pad_rect, &response);
                self.deck_note(id, &keys, down, grid, actions);
            }
        }
    }

    /// Eight knobs: the track's macros, or its device's parameters.
    fn deck_knobs(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let Some(track) = self.tablet_track() else {
            Self::deck_hint(ui, rect, "Select a track");
            return;
        };
        let selected = self.selected_device.as_ref().filter(|(t, _)| *t == track).and_then(|(_, at)| at.index());
        // A plug-in's parameters, as it listed them, for its knobs' ranges.
        let listed = self.projects.session_mut(None).ok().and_then(|session| {
            let index = selected.unwrap_or(0);
            session.plugin_report_at(track, &[index]).and_then(|r| r.params)
        });
        let knobs =
            self.session().map_or_else(Vec::new, |s| deck_knobs(s.project(), track, selected, listed.as_deref()));
        if knobs.is_empty() {
            Self::deck_hint(ui, rect, "No macros or parameters on this track's device");
            return;
        }
        let each = rect.width() / 8.0;
        for (index, knob) in knobs.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + each * index as f32, rect.top()),
                Vec2::new(each, rect.height()),
            );
            let id = Id::unique(("deck-knob", track.0, knob.device, &knob.param));
            let response = ui.interact(cell, id, Sense::drag());
            response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &knob.label);
                info.value = Some(knob.normalized);
                info
            });
            let mut shown = match self.tablet.dragging {
                Some((dragged, value)) if dragged == id => value,
                _ => knob.normalized,
            };
            if response.dragged() {
                let travel = if self.tablet.shift { DRAG_TRAVEL * 10.0 } else { DRAG_TRAVEL };
                shown = (shown - f64::from(response.drag_delta().y / travel)).clamp(0.0, 1.0);
                self.tablet.dragging = Some((id, shown));
                let mut params = json!({
                    "track": track.0,
                    "device": knob.device,
                    "param": knob.param,
                    "gesture": crate::interaction::commands::gesture(format_args!("deck:{}:{}", knob.device, knob.param)),
                });
                // A plug-in's parameter goes by its value in its own range; Suhina's by its travel.
                match knob.range {
                    Some((min, max)) => params["value"] = json!(min + (max - min) * shown),
                    None => params["normalized"] = json!(shown),
                }
                actions.push(Action::new("device.setParam", params));
            } else if response.drag_stopped() {
                self.tablet.dragging = None;
            }
            let label_rect = Rect::from_min_max(Pos2::new(cell.left(), cell.bottom() - 24.0), cell.max);
            let size = (cell.height() - 30.0).min(cell.width() - 12.0).max(16.0);
            let center = Pos2::new(cell.center().x, cell.top() + size / 2.0 + 2.0);
            let _knob = el::KNOB.attribute("kind", "deck").enter();
            widgets::knob(ui.painter(), center, size, shown as f32, Color32::WHITE, Some(&response));
            let style = el::LABEL.enter();
            widgets::text_in(
                ui.painter(),
                label_rect,
                Align2::CENTER_CENTER,
                &knob.label.to_uppercase(),
                font(),
                style.color(),
            );
        }
    }

    /// A mute pad for each track, lit while the track sounds.
    fn deck_mutes(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let tracks: Vec<&crate::interaction::grid::Column> =
            grid.columns.iter().filter(|c| c.kind != crate::interaction::grid::ColumnKind::Return).take(PADS).collect();
        if tracks.is_empty() {
            Self::deck_hint(ui, rect, "No tracks");
            return;
        }
        let columns = tracks.len().clamp(1, 8);
        let rows = tracks.len().div_ceil(8).max(1);
        let size = Vec2::new(
            (rect.width() - 6.0 * (columns as f32 - 1.0)) / columns as f32,
            (rect.height() - 6.0 * (rows as f32 - 1.0)) / rows as f32,
        );
        let selected = self.tablet_track();
        for (index, column) in tracks.iter().enumerate() {
            let at = Pos2::new(
                rect.left() + (index % 8) as f32 * (size.x + 6.0),
                rect.top() + (index / 8) as f32 * (size.y + 6.0),
            );
            let label = super::tablet::numbered(index + 1, &column.name).to_uppercase();
            let response = pad(
                ui,
                Rect::from_min_size(at, size),
                Id::unique(("deck-mute", column.track.0)),
                (&label, &format!("Mute {}", column.name)),
                "mute",
                [!column.mute, false, column.mute, selected == Some(column.track)],
                color(column.color),
            );
            // Each finger on a mute pad toggles it: several pads toggle together.
            let pad_rect = Rect::from_min_size(at, size);
            if self.pad_taps(pad_rect, &response) % 2 == 1 {
                actions.push(Action::new("track.setMute", json!({ "tracks": [column.track.0], "mute": !column.mute })));
            }
        }
    }

    /// A small mixer: a fader and a meter for each track, eight at a time (owner 2026-12-03);
    /// with more tracks, < BANK and BANK > on the right move by eight, the MIXER page's bank.
    fn deck_mix(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let all: Vec<&crate::interaction::grid::Column> =
            grid.columns.iter().filter(|c| c.kind != crate::interaction::grid::ColumnKind::Return).collect();
        if all.is_empty() {
            Self::deck_hint(ui, rect, "No tracks");
            return;
        }
        let banks = all.len().div_ceil(DECK_FADERS);
        self.tablet.bank = self.tablet.bank.min(banks - 1);
        let rect = if banks > 1 {
            let side = Rect::from_min_max(Pos2::new(rect.right() - DECK_BANK_WIDTH, rect.top()), rect.max);
            let half = (side.height() - 6.0) / 2.0;
            let back = Rect::from_min_size(side.min, Vec2::new(side.width(), half));
            let on = Rect::from_min_max(Pos2::new(side.left(), side.bottom() - half), side.max);
            let bank = self.tablet.bank;
            if super::tablet::button_named(ui, back, "< BANK", "Deck < BANK", "step", false).clicked() {
                self.tablet.bank = bank.saturating_sub(1);
            }
            if super::tablet::button_named(ui, on, "BANK >", "Deck BANK >", "step", false).clicked() {
                self.tablet.bank = (bank + 1).min(banks - 1);
            }
            Rect::from_min_max(rect.min, Pos2::new(side.left() - 8.0, rect.bottom()))
        } else {
            rect
        };
        let first = self.tablet.bank * DECK_FADERS;
        let tracks = &all[first..(first + DECK_FADERS).min(all.len())];
        let each = rect.width() / DECK_FADERS as f32;
        let selected = self.tablet_track();
        for (index, column) in tracks.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + each * index as f32, rect.top()),
                Vec2::new(each - 6.0, rect.height()),
            );
            let strip = el::DECK_PAD
                .attribute("kind", "strip")
                .color(color(column.color))
                .attr(Selected, selected == Some(column.track))
                .attr(Muted, column.mute)
                .enter();
            let inner = strip.paint(ui.painter(), cell).content.shrink(4.0);
            let name = Rect::from_min_max(inner.min, Pos2::new(inner.right(), inner.top() + 20.0));
            widgets::text_in(
                ui.painter(),
                name,
                Align2::CENTER_CENTER,
                &column.name.to_uppercase(),
                font(),
                strip.color(),
            );
            let db_rect = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - 18.0), inner.max);
            let body = Rect::from_min_max(
                Pos2::new(inner.left(), name.bottom() + 4.0),
                Pos2::new(inner.right(), db_rect.top() - 2.0),
            );
            let meter_rect = Rect::from_min_max(Pos2::new(body.right() - 12.0, body.top()), body.max);
            let fader_rect = Rect::from_min_max(body.min, Pos2::new(meter_rect.left() - 6.0, body.bottom()));
            let id = Id::unique(("deck-fader", column.track.0));
            let response = ui.interact(fader_rect, id, Sense::click_and_drag());
            response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, format!("Volume {}", column.name));
                info.value = Some(column.volume_db);
                info
            });
            let position = suhina_engine::model::automation::volume_position(column.volume_db);
            let mut shown = match self.tablet.dragging {
                Some((dragged, value)) if dragged == id => value,
                _ => position,
            };
            if response.double_clicked() {
                shown = suhina_engine::model::automation::volume_position(0.0);
                actions.push(crate::interaction::commands::set_volume(&[column.track.0], 0.0, false));
            } else if response.dragged() {
                let travel = if self.tablet.shift { fader_rect.height() * 10.0 } else { fader_rect.height() };
                shown = (shown - f64::from(response.drag_delta().y / travel.max(1.0))).clamp(0.0, 1.0);
                self.tablet.dragging = Some((id, shown));
                let db = suhina_engine::model::automation::volume_db(shown).max(widgets::VOLUME_RANGE.0);
                actions.push(crate::interaction::commands::set_volume(&[column.track.0], db, true));
            } else if response.drag_stopped() {
                self.tablet.dragging = None;
            }
            // The fader: its rail and its fill up to the volume, `fader` in the track's color.
            let fader = el::FADER.color(color(column.color)).response(&response).enter();
            let rail = Rect::from_center_size(fader_rect.center(), Vec2::new(4.0, fader_rect.height()));
            ui.painter().rect_filled(rail, 2.0, fader.background());
            let level_y = fader_rect.bottom() - fader_rect.height() * shown as f32;
            let cap = Rect::from_center_size(
                Pos2::new(fader_rect.center().x, level_y),
                Vec2::new(fader_rect.width().min(28.0), 8.0),
            );
            ui.painter().rect_filled(
                Rect::from_min_max(Pos2::new(rail.left(), level_y), rail.max),
                2.0,
                fader.accent(),
            );
            ui.painter().rect_filled(cap, 2.0, fader.color());
            drop(fader);
            let level = self.view.meters.track(column.track);
            crate::kit::meter::show(
                ui,
                ui.painter(),
                meter_rect,
                &column.name,
                crate::kit::meter::Source::Track(column.track),
                &level,
                actions,
            );
            let db = suhina_engine::model::automation::volume_db(shown);
            let label = el::LABEL.attribute("kind", "value").enter();
            widgets::text_in(
                ui.painter(),
                db_rect,
                Align2::CENTER_CENTER,
                &widgets::format_db(db),
                theme::mono_font(12.0),
                label.color(),
            );
        }
    }

    /// Sixteen steps of the open clip's bar: a tap adds a note there or takes the notes away.
    fn deck_steps(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let Some(piano) = self.piano_clip(self.shown_clip()) else {
            Self::deck_hint(ui, rect, "Open a MIDI clip on the CLIP page to edit its steps");
            return;
        };
        let bars = (piano.length / piano.bar_beats.max(1e-6)).ceil().max(1.0) as usize;
        let bar = self.tablet.bar.min(bars.saturating_sub(1));
        let steps = steps_of(&piano.notes, bar, piano.bar_beats);
        let key = step_key(&piano.notes);
        let size = Vec2::new((rect.width() - 6.0 * 15.0) / 16.0, rect.height());
        for (index, notes) in steps.iter().enumerate() {
            let at = Pos2::new(rect.left() + index as f32 * (size.x + 6.0), rect.top());
            let label = (index + 1).to_string();
            let response = pad(
                ui,
                Rect::from_min_size(at, size),
                Id::unique(("deck-step", index)),
                (&label, &format!("Step {}", index + 1)),
                "step",
                [!notes.is_empty(), false, false, index % 4 == 0],
                piano.color,
            );
            if response.clicked() {
                let mut params = piano.address.clone();
                if notes.is_empty() {
                    let step = piano.bar_beats / 16.0;
                    params["notes"] = json!([{
                        "time": bar as f64 * piano.bar_beats + index as f64 * step,
                        "length": step,
                        "key": key,
                        "velocity": 100,
                    }]);
                    actions.push(Action::new("note.add", params));
                } else {
                    params["notes"] = json!(notes);
                    actions.push(Action::new("note.delete", params));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "tablet_deck_tests.rs"]
mod tests;
