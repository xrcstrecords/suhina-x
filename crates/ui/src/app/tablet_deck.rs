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
use suhina_engine::LiveEvent;

/// How many pads, mute pads and strips the deck shows at most.
const PADS: usize = 16;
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
}

/// The eight knobs for `track`'s chain: the macros of its first device group, or else the first
/// eight parameters of the device `selected` (the first device when none is) when it is one of
/// Suhina's own.
pub(super) fn deck_knobs(
    project: &suhina_engine::model::Project,
    track: TrackId,
    selected: Option<usize>,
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
                }
            })
            .collect();
    }
    let index = selected.filter(|i| *i < channel.devices.len()).unwrap_or(0);
    let Some(device) = channel.devices.get(index) else { return Vec::new() };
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
        match mode {
            DeckMode::Pads => self.deck_pads(ui, inner, grid),
            DeckMode::Keys => self.deck_keys(ui, inner),
            DeckMode::Knobs => self.deck_knobs(ui, inner, actions),
            DeckMode::Mute => self.deck_mutes(ui, inner, grid, actions),
            DeckMode::Mix => self.deck_mix(ui, inner, grid, actions),
            DeckMode::Steps => self.deck_steps(ui, inner, actions),
        }
    }

    /// A note held down on a pad or key while `down`, let go when not.
    fn deck_note(&mut self, id: Id, key: u8, down: bool) {
        let held = self.tablet.held.iter().position(|(i, _)| *i == id);
        let input = self.projects.live_input();
        match (down, held) {
            (true, None) => {
                input.send(LiveEvent::NoteOn { key, velocity: VELOCITY });
                self.tablet.held.push((id, key));
            }
            (false, Some(index)) => {
                let (_, key) = self.tablet.held.swap_remove(index);
                input.send(LiveEvent::NoteOff { key });
            }
            _ => {}
        }
    }

    fn deck_hint(ui: &Ui, rect: Rect, text: &str) {
        let style = el::LABEL.attribute("kind", "hint").enter();
        widgets::text_in(ui.painter(), rect, Align2::CENTER_CENTER, text, font(), style.color());
    }

    /// Sixteen pads in two rows, from C1 up (the octave buttons move them).
    fn deck_pads(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid) {
        let tint = self
            .tablet_track()
            .and_then(|t| grid.columns.iter().find(|c| c.track == t))
            .map_or(Color32::GRAY, |c| color(c.color));
        let base = 36 + 12 * self.tablet.octave;
        let (columns, rows) = (8, 2);
        let size = Vec2::new((rect.width() - 6.0 * 7.0) / 8.0, (rect.height() - 6.0) / 2.0);
        for index in 0..columns * rows {
            let (column, row) = (index % columns, index / columns);
            // The first row is the bottom one, as on a drum machine's pads.
            let at = Pos2::new(
                rect.left() + column as f32 * (size.x + 6.0),
                rect.bottom() - (row as f32 + 1.0) * size.y - row as f32 * 6.0,
            );
            let Ok(key) = u8::try_from(base + index) else { continue };
            if key > 127 {
                continue;
            }
            let id = Id::unique(("deck-pad", key));
            let held = self.tablet.held.iter().any(|(i, _)| *i == id);
            let name = crate::interaction::key_name::key_name(key);
            let response = pad(
                ui,
                Rect::from_min_size(at, size),
                id,
                (&name, &format!("Pad {name}")),
                "note",
                [held, held, false, false],
                tint,
            );
            self.deck_note(id, key, response.is_pointer_button_down_on());
        }
    }

    /// Two octaves of keys from C3 (the octave buttons move them).
    fn deck_keys(&mut self, ui: &mut Ui, rect: Rect) {
        let base = 48 + 12 * self.tablet.octave;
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
        // Drawn white first, so the black keys lie over them.
        let pointer = ui.ctx().pointer_interact_pos();
        let mut taken = false;
        let mut down_keys = Vec::new();
        for (key, key_rect, _) in &pressed {
            let down =
                ui.input(|i| i.pointer.primary_down()) && !taken && pointer.is_some_and(|p| key_rect.contains(p));
            if down {
                taken = true;
                down_keys.push(*key);
            }
        }
        for (key, key_rect, kind) in pressed.iter().rev() {
            let id = Id::unique(("deck-key", *key));
            let down = down_keys.contains(key);
            let name = crate::interaction::key_name::key_name(*key);
            let label = if *kind == "white" && key % 12 == 0 { name.clone() } else { String::new() };
            pad(ui, *key_rect, id, (&label, &format!("Key {name}")), kind, [down, down, false, false], Color32::WHITE);
            self.deck_note(id, *key, down);
        }
    }

    /// Eight knobs: the track's macros, or its device's parameters.
    fn deck_knobs(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let Some(track) = self.tablet_track() else {
            Self::deck_hint(ui, rect, "Select a track");
            return;
        };
        let selected = self.selected_device.as_ref().filter(|(t, _)| *t == track).and_then(|(_, at)| at.index());
        let knobs = self.session().map_or_else(Vec::new, |s| deck_knobs(s.project(), track, selected));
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
                actions.push(Action::new(
                    "device.setParam",
                    json!({
                        "track": track.0,
                        "device": knob.device,
                        "param": knob.param,
                        "normalized": shown,
                        "gesture": crate::interaction::commands::gesture(format_args!("deck:{}:{}", knob.device, knob.param)),
                    }),
                ));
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
            let label = format!("{} {}", index + 1, column.name.to_uppercase());
            let response = pad(
                ui,
                Rect::from_min_size(at, size),
                Id::unique(("deck-mute", column.track.0)),
                (&label, &format!("Mute {}", column.name)),
                "mute",
                [!column.mute, false, column.mute, selected == Some(column.track)],
                color(column.color),
            );
            if response.clicked() {
                actions.push(Action::new("track.setMute", json!({ "tracks": [column.track.0], "mute": !column.mute })));
            }
        }
    }

    /// A small mixer: a fader and a meter for each track.
    fn deck_mix(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let tracks: Vec<&crate::interaction::grid::Column> =
            grid.columns.iter().filter(|c| c.kind != crate::interaction::grid::ColumnKind::Return).take(PADS).collect();
        if tracks.is_empty() {
            Self::deck_hint(ui, rect, "No tracks");
            return;
        }
        let each = rect.width() / tracks.len().max(8) as f32;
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
