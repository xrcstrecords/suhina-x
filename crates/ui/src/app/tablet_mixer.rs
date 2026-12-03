// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's mixer page (`docs/spec/tablet-mode.md` › Mixer): eight strips and the main one,
//! each the same width, tinted with its track's color under a solid name block. BANK < and
//! BANK > (or a swipe over the strips) show the next eight. The middle bar's MIX, I/O and
//! DEVICES change only the top of each strip (pan and the two sends as big knobs, one to a row;
//! three pills IN, OUT and MIDI TO; the device chain as rows and "+ DEVICE"); the name, M S R,
//! the fader and its dB stay where they are. A pill opens one big list over the mixer. Every
//! change is a command Suhina has: `track.setVolume`, `track.setPan`, `track.setSend`,
//! `track.setMute`, `track.setSolo`, `track.setArm`, `track.setMidiInput`, `track.setAudioInput`,
//! `track.setOutput`, `track.setMidiOutput`, `mixer.setMainVolume` and `mixer.resetClip`.

use super::tablet::{button_named, font};
use super::*;
use crate::interaction::grid::{Column, ColumnKind};
use crate::kit::element::{self as el, Checked, Selected};
use egui::{Color32, Response};
use suhina_engine::model::{InputChannels, MidiPort, MidiTarget, Monitor};

/// How many strips a bank shows, besides the main one.
pub(super) const BANK: usize = 8;
/// The room between strips and between the parts of a strip.
const GAP: f32 = 6.0;
/// A fader's travel for a drag of its own height (ten times finer with SHIFT).
const KNOB_TRAVEL: f32 = 200.0;
/// The peak readout turns `peak[kind="hot"]` above this many dBFS.
pub(super) const PEAK_HOT_DB: f64 = -6.0;
/// The id the main strip's held peak is kept under.
const MAIN_PEAK: u64 = u64::MAX;

/// What the top of each strip shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MixerMode {
    /// Pan and the sends to the first two return tracks.
    #[default]
    Mix,
    /// The pills IN, OUT and MIDI TO.
    Io,
    /// The device chain.
    Devices,
}

impl MixerMode {
    pub(super) const ALL: [MixerMode; 3] = [MixerMode::Mix, MixerMode::Io, MixerMode::Devices];

    pub(super) fn label(self) -> &'static str {
        match self {
            MixerMode::Mix => "MIX",
            MixerMode::Io => "I/O",
            MixerMode::Devices => "DEVICES",
        }
    }
}

/// Which pill's list the sheet over the mixer shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum IoKind {
    In,
    Out,
    MidiTo,
}

/// The strips a bank shows: every track but folders, in the Launcher's order (returns last).
pub(super) fn strip_tracks(grid: &TrackGrid) -> Vec<&Column> {
    grid.columns.iter().filter(|c| !c.folder).collect()
}

/// The peak readout's words and kind for a held peak of `peak` (linear): dBFS to one decimal,
/// `ok`, `hot` above [`PEAK_HOT_DB`] and `clip` at 0 dBFS or over (or when the meter clipped).
pub(super) fn peak_text(peak: f32, clipped: bool) -> (String, &'static str) {
    let db = 20.0 * f64::from(peak.max(0.0)).log10();
    let kind = if clipped || db >= 0.0 {
        "clip"
    } else if db > PEAK_HOT_DB {
        "hot"
    } else {
        "ok"
    };
    let text = if !db.is_finite() || db < -99.0 { "-inf".to_owned() } else { format!("{db:.1}") };
    (text, kind)
}

/// The parts of a strip, top to bottom: the name block, the part the mode changes, M S R, the
/// peak, the fader with its meter, the dB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StripLayout {
    pub name: Rect,
    pub top: Rect,
    pub buttons: Rect,
    pub peak: Rect,
    pub fader: Rect,
    pub meter: Rect,
    pub db: Rect,
}

/// Lays a strip out in `rect`. The top part is as tall in every mode, so nothing under it moves
/// when the mode changes.
pub(super) fn strip_layout(rect: Rect) -> StripLayout {
    let h = rect.height();
    let name_h = (h * 0.065).clamp(30.0, 46.0);
    let row = (h * 0.11).clamp(40.0, 66.0);
    let top_h = row * 3.0 + GAP * 2.0;
    let buttons_h = (h * 0.07).clamp(34.0, 52.0);
    let peak_h = (h * 0.04).clamp(22.0, 30.0);
    let db_h = (h * 0.05).clamp(24.0, 36.0);
    let inner = rect.shrink2(Vec2::new(GAP, 0.0));
    let name = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + name_h));
    let top = Rect::from_min_size(Pos2::new(inner.left(), name.bottom() + GAP), Vec2::new(inner.width(), top_h));
    let buttons = Rect::from_min_size(Pos2::new(inner.left(), top.bottom() + GAP), Vec2::new(inner.width(), buttons_h));
    let db = Rect::from_min_max(
        Pos2::new(inner.left(), rect.bottom() - db_h - GAP / 2.0),
        Pos2::new(inner.right(), rect.bottom() - GAP / 2.0),
    );
    let peak = Rect::from_min_size(Pos2::new(inner.left(), buttons.bottom() + GAP), Vec2::new(inner.width(), peak_h));
    let body =
        Rect::from_min_max(Pos2::new(inner.left(), peak.bottom() + 2.0), Pos2::new(inner.right(), db.top() - 2.0));
    // The meter beside the fader, the fader's area the rest: a wide cap in its middle.
    let meter_w = (inner.width() * 0.12).clamp(10.0, 22.0);
    let fader_w = (inner.width() * 0.42).clamp(36.0, 90.0);
    let pair = fader_w + GAP * 2.0 + meter_w;
    let left = body.center().x - pair / 2.0;
    let fader = Rect::from_min_size(Pos2::new(left, body.top()), Vec2::new(fader_w, body.height().max(0.0)));
    let meter = Rect::from_min_size(
        Pos2::new(fader.right() + GAP * 2.0, body.top()),
        Vec2::new(meter_w, body.height().max(0.0)),
    );
    StripLayout { name, top, buttons, peak, fader, meter, db }
}

fn color(rgb: suhina_engine::model::Rgb) -> Color32 {
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

/// What a drag on a fader or knob gave this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Moved {
    /// The value to show and send, 0 to 1.
    value: Option<f64>,
    /// A double tap asked for the control's reset value.
    reset: bool,
}

impl App {
    /// Moves a control of `rect`, now at `position` (0 to 1): a drag anywhere on it moves the
    /// value by how far it went (relative, so a short drag is a fine change; ten times finer with
    /// SHIFT), each finger that went down on it on its own; a double tap resets it.
    fn drag_control(&mut self, ui: &Ui, rect: Rect, id: Id, response: &Response, position: f64, travel: f32) -> Moved {
        let shown = match self.tablet.dragging {
            Some((dragged, value)) if dragged == id => value,
            _ => position,
        };
        if response.double_clicked() {
            self.tablet.dragging = None;
            return Moved { value: None, reset: true };
        }
        let delta = if self.tablet.touches.active {
            let down = self.tablet.touches.down_in(rect);
            if !down {
                if self.tablet.dragging.is_some_and(|(d, _)| d == id) {
                    self.tablet.dragging = None;
                }
                return Moved::default();
            }
            self.tablet.touches.drag_in(rect).y
        } else if response.dragged() {
            response.drag_delta().y
        } else {
            if response.drag_stopped() {
                self.tablet.dragging = None;
            }
            return Moved::default();
        };
        if delta == 0.0 {
            return Moved::default();
        }
        let shift = self.tablet.shift || self.tablet_shift_held(ui);
        let travel = if shift { travel * 10.0 } else { travel };
        let value = (shown - f64::from(delta / travel.max(1.0))).clamp(0.0, 1.0);
        self.tablet.dragging = Some((id, value));
        Moved { value: Some(value), reset: false }
    }

    /// SHIFT is held down by a finger (`tablet.shift_rect`), as well as latched by a tap.
    pub(super) fn tablet_shift_held(&self, _ui: &Ui) -> bool {
        self.tablet.touches.active && self.tablet.touches.down_in(self.tablet.shift_rect)
    }

    /// The mixer page over `rect`.
    pub(super) fn tablet_mixer(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let _tablet = el::TABLET.attribute("kind", "mixer").enter();
        let page = el::TABLET_MIXER.enter();
        let area = page.paint(ui.painter(), rect).content.shrink(GAP);
        let tracks = strip_tracks(grid);
        let banks = tracks.len().div_ceil(BANK).max(1);
        self.tablet.bank = self.tablet.bank.min(banks - 1);
        // A swipe across the strips (not on a control) moves a bank.
        let swipe = ui.interact(area, Id::unique("tablet-mixer-swipe"), Sense::drag());
        if swipe.drag_stopped() {
            let moved = swipe.drag_delta().x + ui.input(|i| i.pointer.velocity().x) * 0.1;
            let total = ui.ctx().data(|d| d.get_temp::<f32>(Id::unique("tablet-mixer-swipe-x"))).unwrap_or(0.0) + moved;
            if total < -120.0 {
                self.tablet.bank = (self.tablet.bank + 1).min(banks - 1);
            } else if total > 120.0 {
                self.tablet.bank = self.tablet.bank.saturating_sub(1);
            }
            ui.ctx().data_mut(|d| d.remove::<f32>(Id::unique("tablet-mixer-swipe-x")));
        } else if swipe.dragged() {
            let x = swipe.drag_delta().x;
            ui.ctx().data_mut(|d| *d.get_temp_mut_or_default::<f32>(Id::unique("tablet-mixer-swipe-x")) += x);
        }
        let each = (area.width() - GAP * BANK as f32) / (BANK as f32 + 1.1);
        // The browser beside the mixer can leave it too little room for strips: none rather than
        // strips squeezed to nothing.
        if each < MIN_STRIP {
            return;
        }
        let selected = self.tablet_track();
        let first = self.tablet.bank * BANK;
        for slot in 0..BANK {
            let strip_rect = Rect::from_min_size(
                Pos2::new(area.left() + slot as f32 * (each + GAP), area.top()),
                Vec2::new(each, area.height()),
            );
            let Some(column) = tracks.get(first + slot) else { continue };
            self.mixer_strip(ui, strip_rect, column, first + slot + 1, selected == Some(column.track), grid, actions);
        }
        let main_rect = Rect::from_min_max(Pos2::new(area.right() - each * 1.1, area.top()), area.max);
        self.main_strip(ui, main_rect, grid, actions);
        drop(page);
        if let Some((track, kind)) = self.tablet.io_sheet {
            match grid.columns.iter().find(|c| c.track == track) {
                Some(column) => self.io_sheet(ui, rect, column, kind, grid, actions),
                None => self.tablet.io_sheet = None,
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn mixer_strip(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        column: &Column,
        number: usize,
        selected: bool,
        grid: &TrackGrid,
        actions: &mut Vec<Action>,
    ) {
        let tint = color(column.color);
        let strip = el::TABLET_STRIP
            .attribute("kind", if column.kind == ColumnKind::Return { "return" } else { "track" })
            .color(tint)
            .attr(Selected, selected)
            .enter();
        // The strip's own background, with its `accent-color` (the track's color) over it.
        strip.paint(ui.painter(), rect);
        ui.painter().rect_filled(rect.shrink(1.0), strip.radius_or(8.0), strip.accent().gamma_multiply(0.16));
        let layout = strip_layout(rect);
        // A tap on the strip's name selects its track.
        let name_id = Id::unique(("tablet-strip-name", column.track.0));
        let name_response = widgets::button_area(ui, layout.name, name_id, format!("Strip {}", column.name));
        if name_response.clicked() || self.pad_taps(layout.name, &name_response) > 0 && self.tablet.touches.active {
            self.select_tracks(vec![column.track]);
        }
        {
            let name = el::STRIP_NAME.color(tint).enter();
            let inner = name.paint(ui.painter(), layout.name).content;
            // A return track is named by its letter (A Return), never numbered.
            let words = if column.kind == ColumnKind::Return {
                column.name.to_uppercase()
            } else {
                tablet::numbered(number, &column.name).to_uppercase()
            };
            widgets::text_in(
                ui.painter(),
                inner.shrink2(Vec2::new(8.0, 0.0)),
                Align2::LEFT_CENTER,
                &words,
                tablet::fitted_font(ui, &words, inner.width() - 16.0),
                name.color(),
            );
        }
        let focus = self.mixer_focus_of(column.track);
        if selected {
            self.tablet.mixer_items = self.mixer_top_items(column) + 3;
            self.tablet.mixer_focus = self.tablet.mixer_focus.min(self.tablet.mixer_items - 1);
        }
        match self.tablet.mixer_mode {
            MixerMode::Mix => self.strip_knobs(ui, layout.top, column, actions),
            MixerMode::Io => self.strip_pills(ui, layout.top, column, focus, grid),
            MixerMode::Devices => self.strip_devices(ui, layout.top, column, focus, actions),
        }
        self.strip_buttons(ui, layout.buttons, column, focus, actions);
        let level = self.view.meters.track(column.track);
        self.peak_readout(ui, layout.peak, u64::from(column.track.0), &level, Some(column.track), actions);
        self.strip_fader(ui, &layout, column.track, &column.name, column.volume_db, tint, actions);
        crate::kit::meter::show(
            ui,
            ui.painter(),
            layout.meter,
            &column.name,
            crate::kit::meter::Source::Track(column.track),
            &level,
            actions,
        );
        drop(strip);
    }

    /// The fader of a strip: a long throw with a wide cap; a drag anywhere on it moves it by how
    /// far the drag went, a double tap sets 0 dB. Its dB under it.
    #[allow(clippy::too_many_arguments)]
    fn strip_fader(
        &mut self,
        ui: &Ui,
        layout: &StripLayout,
        track: TrackId,
        name: &str,
        volume_db: f64,
        tint: Color32,
        actions: &mut Vec<Action>,
    ) {
        let area = layout.fader;
        let id = Id::unique(("tablet-fader", track.0));
        let response = ui.interact(area, id, Sense::click_and_drag());
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, format!("Volume {name}"));
            info.value = Some(volume_db);
            info
        });
        let position = suhina_engine::model::automation::volume_position(volume_db);
        let moved = self.drag_control(ui, area, id, &response, position, area.height().max(80.0));
        let mut shown = match self.tablet.dragging {
            Some((dragged, value)) if dragged == id => value,
            _ => position,
        };
        if moved.reset {
            shown = suhina_engine::model::automation::volume_position(0.0);
            actions.push(crate::interaction::commands::set_volume(&[track.0], 0.0, false));
        } else if let Some(value) = moved.value {
            shown = value;
            let db = suhina_engine::model::automation::volume_db(value).max(widgets::VOLUME_RANGE.0);
            actions.push(crate::interaction::commands::set_volume(&[track.0], db, true));
        }
        draw_fader(ui, area, shown, tint, &response);
        let db = suhina_engine::model::automation::volume_db(shown);
        let label = el::LABEL.attribute("kind", "db").enter();
        widgets::text_in(
            ui.painter(),
            layout.db,
            Align2::CENTER_CENTER,
            &widgets::format_db(db),
            font(),
            label.color(),
        );
    }

    /// The held peak in dBFS over a meter, `peak[kind]` by how high it went; a tap resets it (and
    /// the meter's clip light).
    fn peak_readout(
        &mut self,
        ui: &Ui,
        rect: Rect,
        key: u64,
        level: &suhina_engine::Level,
        track: Option<TrackId>,
        actions: &mut Vec<Action>,
    ) {
        let now = level.peak.iter().copied().fold(0.0_f32, f32::max);
        let held = self.tablet.peaks.entry(key).or_insert(0.0);
        if now.is_finite() && now > *held {
            *held = now;
        }
        let (text, kind) = peak_text(*held, level.clipped);
        let id = Id::unique(("tablet-peak", key));
        let response = widgets::button_area(ui, rect, id, format!("Peak {text}"));
        if response.clicked() || (self.tablet.touches.active && self.tablet.touches.taps_in(rect) > 0) {
            self.tablet.peaks.insert(key, 0.0);
            if level.clipped {
                actions.push(match track {
                    Some(track) => Action::new("mixer.resetClip", json!({ "track": track.0 })),
                    None => Action::new("mixer.resetClip", json!({ "main": true })),
                });
            }
        }
        let style = el::PEAK.attribute("kind", kind).enter();
        widgets::text_in(ui.painter(), rect, Align2::CENTER_CENTER, &text, font(), style.color());
    }

    /// Pan and the sends to the first two returns, each a big knob on a row of its own with its
    /// word and value beside it.
    fn strip_knobs(&mut self, ui: &Ui, rect: Rect, column: &Column, actions: &mut Vec<Action>) {
        use crate::interaction::commands::{ChannelControl, ChannelControlDrag};
        let row_h = (rect.height() - GAP * 2.0) / 3.0;
        let pan_text = if column.pan.abs() < 0.005 {
            "C".to_owned()
        } else if column.pan < 0.0 {
            format!("{}L", (-column.pan * 50.0).round())
        } else {
            format!("{}R", (column.pan * 50.0).round())
        };
        let mut rows: Vec<(String, String, f64, ChannelControl)> =
            vec![("PAN".to_owned(), pan_text, (column.pan + 1.0) / 2.0, ChannelControl::Pan)];
        for (send, word) in column.sends.iter().take(2).zip(["A", "B"]) {
            let position = suhina_engine::model::automation::volume_position(send.level_db);
            let text = if send.level_db <= widgets::VOLUME_RANGE.0 {
                "-inf".to_owned()
            } else {
                format!("{:.0}", send.level_db)
            };
            rows.push((word.to_owned(), text, position, ChannelControl::Send(send.target)));
        }
        for (index, (word, text, position, control)) in rows.into_iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + index as f32 * (row_h + GAP)),
                Vec2::new(rect.width(), row_h),
            );
            let id = Id::unique(("tablet-knob", column.track.0, index));
            let response = ui.interact(row, id, Sense::click_and_drag());
            response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, format!("{word} {}", column.name));
                info.value = Some(position);
                info
            });
            let moved = self.drag_control(ui, row, id, &response, position, KNOB_TRAVEL);
            let drag = ChannelControlDrag { track: column.track, control };
            let mut shown = match self.tablet.dragging {
                Some((dragged, value)) if dragged == id => value,
                _ => position,
            };
            let to_value = |p: f64| match control {
                ChannelControl::Pan => p * 2.0 - 1.0,
                _ => suhina_engine::model::automation::volume_db(p).max(widgets::VOLUME_RANGE.0),
            };
            if moved.reset {
                let reset = match control {
                    ChannelControl::Pan => 0.0,
                    _ => widgets::VOLUME_RANGE.0,
                };
                shown = match control {
                    ChannelControl::Pan => 0.5,
                    _ => 0.0,
                };
                actions.push(drag.action(reset, false));
            } else if let Some(value) = moved.value {
                shown = value;
                actions.push(drag.action(to_value(value), true));
            }
            let size = (row.height() - 4.0).min(row.width() * 0.45).max(20.0);
            let center = Pos2::new(row.left() + size / 2.0 + 2.0, row.center().y);
            {
                let knob = el::KNOB.attribute("kind", "strip").color(color(column.color)).enter();
                widgets::knob_lit(ui.painter(), center, size, shown as f32, knob.accent(), Some(&response));
            }
            let words = Rect::from_min_max(Pos2::new(center.x + size / 2.0 + 6.0, row.top()), row.max);
            let half = words.height() / 2.0;
            let caption = el::LABEL.attribute("kind", "caption").enter();
            widgets::text_in(
                ui.painter(),
                Rect::from_min_size(words.min, Vec2::new(words.width(), half)),
                Align2::LEFT_BOTTOM,
                &word,
                font(),
                caption.color(),
            );
            drop(caption);
            let value = el::LABEL.attribute("kind", "value-plain").enter();
            let shown_text = match self.tablet.dragging {
                Some((dragged, v)) if dragged == id => match control {
                    ChannelControl::Pan => {
                        let pan = v * 2.0 - 1.0;
                        if pan.abs() < 0.005 {
                            "C".to_owned()
                        } else if pan < 0.0 {
                            format!("{}L", (-pan * 50.0).round())
                        } else {
                            format!("{}R", (pan * 50.0).round())
                        }
                    }
                    _ => format!("{:.0}", to_value(v)),
                },
                _ => text,
            };
            widgets::text_in(
                ui.painter(),
                Rect::from_min_max(Pos2::new(words.left(), words.top() + half), words.max),
                Align2::LEFT_TOP,
                &shown_text,
                font(),
                value.color(),
            );
        }
    }

    /// I/O: three big pills, IN, OUT and MIDI TO; one with a route is outlined in the track's
    /// color. A tap opens its list over the mixer.
    fn strip_pills(&mut self, ui: &Ui, rect: Rect, column: &Column, focus: Option<usize>, grid: &TrackGrid) {
        let row_h = (rect.height() - GAP * 2.0) / 3.0;
        for (index, (kind, word, text, routed)) in pill_rows(column, grid).into_iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + index as f32 * (row_h + GAP)),
                Vec2::new(rect.width(), row_h),
            );
            let name = format!("{word} {}", column.name);
            let response = pill(ui, row, word, &text, &name, routed, color(column.color), focus == Some(index));
            if response.clicked() || self.nav_enter_on(focus == Some(index)) {
                self.tablet.io_sheet = Some((column.track, kind));
                self.tablet.sheet_focus = 0;
            }
        }
    }

    /// DEVICES: the chain as rows with a dot in the track's color; a tap opens the device on the
    /// DEVICE page; "+ DEVICE" opens the browser.
    fn strip_devices(&mut self, ui: &Ui, rect: Rect, column: &Column, focus: Option<usize>, actions: &mut Vec<Action>) {
        let rows = 4;
        let row_h = (rect.height() - GAP * (rows as f32 - 1.0)) / rows as f32;
        let shown: Vec<_> = column.devices.iter().take(rows - 1).collect();
        for (index, device) in shown.iter().enumerate() {
            let row = Rect::from_min_size(
                Pos2::new(rect.left(), rect.top() + index as f32 * (row_h + GAP)),
                Vec2::new(rect.width(), row_h),
            );
            let name = format!("Device {} {}", column.name, device.name);
            let response =
                device_row(ui, row, &device.name, &name, device.enabled, color(column.color), focus == Some(index));
            if response.clicked() || self.nav_enter_on(focus == Some(index)) {
                self.select_tracks(vec![column.track]);
                self.pick_device(column.track, detail_view::DeviceAt::at(device.at), false, false);
                self.tablet_go(crate::settings::tablet_settings::Page::Device, actions);
            }
        }
        let index = shown.len();
        let row = Rect::from_min_size(
            Pos2::new(rect.left(), rect.top() + index as f32 * (row_h + GAP)),
            Vec2::new(rect.width(), row_h),
        );
        let more = column.devices.len().saturating_sub(shown.len());
        let label = if more > 0 { format!("+{more} \u{b7} + DEVICE") } else { "+ DEVICE".to_owned() };
        let response =
            button_named(ui, row, &label, &format!("Add device {}", column.name), "add-device", focus == Some(index));
        if response.clicked() || self.nav_enter_on(focus == Some(index)) {
            self.select_tracks(vec![column.track]);
            if !self.settings.browser_open {
                self.do_action("view.browser", actions);
            }
        }
    }

    /// M, S and R: big buttons, lit blue, yellow and red.
    fn strip_buttons(&mut self, ui: &Ui, rect: Rect, column: &Column, focus: Option<usize>, actions: &mut Vec<Action>) {
        let each = (rect.width() - GAP * 2.0) / 3.0;
        let base = self.mixer_top_items(column);
        let items = [
            ("M", "strip-mute", column.mute, true),
            ("S", "strip-solo", column.solo, true),
            ("R", "strip-arm", column.armed, column.armable),
        ];
        for (index, (word, kind, on, shown)) in items.into_iter().enumerate() {
            if !shown {
                continue;
            }
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + index as f32 * (each + GAP), rect.top()),
                Vec2::new(each, rect.height()),
            );
            let name = format!("{} {}", kind_name(kind), column.name);
            let response = button_named(ui, cell, word, &name, kind, on);
            if focus == Some(base + index) {
                focus_ring(ui, cell);
            }
            let entered = self.nav_enter_on(focus == Some(base + index));
            if self.pad_taps(cell, &response) % 2 == 1 || entered {
                actions.push(strip_button_action(kind, column, !on));
            }
        }
    }

    /// The main strip: its name, OUT (the audio device), the fader and the meter.
    fn main_strip(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, actions: &mut Vec<Action>) {
        let strip = el::TABLET_STRIP.attribute("kind", "main").enter();
        strip.paint(ui.painter(), rect);
        let layout = strip_layout(rect);
        {
            let name = el::STRIP_NAME.attribute("kind", "main").enter();
            let inner = name.paint(ui.painter(), layout.name).content;
            widgets::text_in(
                ui.painter(),
                inner.shrink2(Vec2::new(8.0, 0.0)),
                Align2::LEFT_CENTER,
                "MAIN",
                font(),
                name.color(),
            );
        }
        let row_h = (layout.top.height() - GAP * 2.0) / 3.0;
        let out = Rect::from_min_size(layout.top.min, Vec2::new(layout.top.width(), row_h));
        let device = if grid.output_device.is_empty() { "No device" } else { grid.output_device.as_str() };
        // The main out is the audio device: a tap opens Settings › Audio, where it is chosen.
        if pill(ui, out, "OUT", device, "Main out", true, Color32::WHITE, false).clicked() {
            self.tablet.sheet = super::tablet::Sheet::Settings(crate::settings::settings_view::Page::Audio);
        }
        let level = self.view.meters.main;
        self.peak_readout(ui, layout.peak, MAIN_PEAK, &level, None, actions);
        let area = layout.fader;
        let id = Id::unique("tablet-fader-main");
        let response = ui.interact(area, id, Sense::click_and_drag());
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, "Volume Main");
            info.value = Some(grid.main_volume_db);
            info
        });
        let position = suhina_engine::model::automation::volume_position(grid.main_volume_db);
        let moved = self.drag_control(ui, area, id, &response, position, area.height().max(80.0));
        let mut shown = match self.tablet.dragging {
            Some((dragged, value)) if dragged == id => value,
            _ => position,
        };
        if moved.reset {
            shown = suhina_engine::model::automation::volume_position(0.0);
            actions.push(Action::new("mixer.setMainVolume", json!({ "db": 0.0 })));
        } else if let Some(value) = moved.value {
            shown = value;
            let db = suhina_engine::model::automation::volume_db(value).max(widgets::VOLUME_RANGE.0);
            actions.push(Action::new(
                "mixer.setMainVolume",
                json!({
                    "db": crate::interaction::commands::db_param(db, widgets::VOLUME_RANGE.0),
                    "gesture": crate::interaction::commands::gesture("main-volume"),
                }),
            ));
        }
        draw_fader(ui, area, shown, Color32::WHITE, &response);
        let label = el::LABEL.attribute("kind", "db").enter();
        let db = suhina_engine::model::automation::volume_db(shown);
        widgets::text_in(
            ui.painter(),
            layout.db,
            Align2::CENTER_CENTER,
            &widgets::format_db(db),
            font(),
            label.color(),
        );
        drop(label);
        crate::kit::meter::show(
            ui,
            ui.painter(),
            layout.meter,
            "Main",
            crate::kit::meter::Source::Main,
            &level,
            actions,
        );
    }

    /// The list a pill opens, over the mixer: rows as big as the browser's, the channel as
    /// "< n >" under them; MIDI FROM and Monitor in the IN sheet.
    fn io_sheet(
        &mut self,
        ui: &mut Ui,
        page: Rect,
        column: &Column,
        kind: IoKind,
        grid: &TrackGrid,
        actions: &mut Vec<Action>,
    ) {
        // A veil over the mixer: a tap on it closes the sheet.
        let veil = ui.interact(page, Id::unique("tablet-io-veil"), Sense::click());
        ui.painter().rect_filled(page, 0.0, Color32::from_black_alpha(150));
        if veil.clicked() {
            self.tablet.io_sheet = None;
            return;
        }
        let rect = Rect::from_min_max(
            Pos2::new(page.left() + page.width() * 0.18, page.top() + page.height() * 0.05),
            Pos2::new(page.right() - page.width() * 0.18, page.bottom() - page.height() * 0.05),
        );
        let sheet = el::TABLET_SHEET.enter();
        let inner = sheet.paint(ui.painter(), rect).content;
        // The sheet takes the touches over it, not the veil.
        let _ = ui.interact(rect, Id::unique("tablet-io-sheet"), Sense::click());
        let rows = io_rows(column, kind, grid);
        let title = format!("{} \u{b7} {}", column.name.to_uppercase(), io_title(column, kind));
        let head = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 48.0));
        let title_style = el::LABEL.attribute("kind", "title").enter();
        widgets::text_in(ui.painter(), head, Align2::LEFT_CENTER, &title, tablet::font_sized(1.4), title_style.color());
        drop(title_style);
        let close = Rect::from_min_size(Pos2::new(inner.right() - 140.0, inner.top()), Vec2::new(140.0, 48.0));
        if button_named(ui, close, "CLOSE", "Close I/O", "tablet", false).clicked() {
            self.tablet.io_sheet = None;
        }
        // The list has its own room between the title and the bottom row (channel, Monitor):
        // rows that do not fit scroll inside it, never under the bottom row.
        let bottom = io_sheet_bottom(inner);
        let list = io_sheet_list(inner);
        let row_h = io_row_height(list, rows.len());
        self.tablet.nav_count = 0;
        let mut scrolled = ui.new_child(egui::UiBuilder::new().max_rect(list));
        scrolled.set_clip_rect(list.intersect(ui.clip_rect()));
        egui::ScrollArea::vertical()
            .id_salt(("tablet-io-rows", column.track.0, io_title(column, kind)))
            .auto_shrink([false, false])
            .show(&mut scrolled, |ui| {
                let origin = ui.max_rect().min;
                let total = rows.len() as f32 * (row_h + GAP);
                ui.allocate_rect(Rect::from_min_size(origin, Vec2::new(list.width(), total)), Sense::hover());
                let mut y = origin.y;
                for (label, params, on, enabled) in rows {
                    let row = Rect::from_min_size(Pos2::new(list.left(), y), Vec2::new(list.width(), row_h));
                    y += row_h + GAP;
                    let response = sheet_row(ui, row, &label, on, enabled, false);
                    let entered = self.nav_item(ui, row);
                    if entered {
                        ui.scroll_to_rect(row, None);
                    }
                    if enabled && (response.clicked() || entered) && !on {
                        actions.push(io_action(column, kind, params));
                    }
                }
            });
        // The channel, "< n >", and Monitor for IN.
        let mut row = tablet::Row::new(bottom);
        let channel = match kind {
            IoKind::In if column.plays_notes => Some((column.midi_input.channel, "track.setMidiInput")),
            IoKind::MidiTo => Some((column.midi_output.channel, "track.setMidiOutput")),
            _ => None,
        };
        if let Some((current, command)) = channel {
            let shown = current.map_or_else(|| "ALL".to_owned(), |c| c.to_string());
            match tablet::stepper(ui, &mut row, "CHANNEL", (&shown, None), &column.name) {
                -1 => {
                    let next = current.map_or(16, |c| c.saturating_sub(1));
                    actions.push(Action::new(command, json!({ "track": column.track.0, "channel": next })));
                }
                1 => {
                    let next = current.map_or(1, |c| if c >= 16 { 0 } else { c + 1 });
                    actions.push(Action::new(command, json!({ "track": column.track.0, "channel": next })));
                }
                _ => {}
            }
        }
        if kind == IoKind::In && (column.plays_notes || column.plays_audio) {
            let monitor = if column.plays_notes { column.midi_input.monitor } else { column.audio_input.monitor };
            let command = if column.plays_notes { "track.setMidiInput" } else { "track.setAudioInput" };
            for (word, value, state) in
                [("OFF", "off", Monitor::Off), ("AUTO", "auto", Monitor::Auto), ("IN", "in", Monitor::In)]
            {
                let cell = row.take_right(tablet::width_for(ui, word).max(90.0));
                if button_named(ui, cell, word, &format!("Monitor {word} {}", column.name), "tablet", monitor == state)
                    .clicked()
                    && monitor != state
                {
                    actions.push(Action::new(command, json!({ "track": column.track.0, "monitor": value })));
                }
            }
            let caption = row.take_right(tablet::width_for(ui, "MONITOR"));
            let style = el::LABEL.attribute("kind", "caption").enter();
            widgets::text_in(ui.painter(), caption, Align2::RIGHT_CENTER, "MONITOR", font(), style.color());
        }
        drop(sheet);
        self.tablet.sheet_items = self.tablet.nav_count;
    }

    /// The items of the selected strip the arrow keys move between: the top part's (none for
    /// MIX's knobs), then M, S and R.
    pub(super) fn mixer_top_items(&self, column: &Column) -> usize {
        match self.tablet.mixer_mode {
            MixerMode::Mix => 0,
            MixerMode::Io => 3,
            MixerMode::Devices => column.devices.len().min(3) + 1,
        }
    }

    /// The item of `track`'s strip the keys are on, while the arrow keys are in use and it is the
    /// selected track.
    fn mixer_focus_of(&self, track: TrackId) -> Option<usize> {
        (self.tablet.nav_shown && self.tablet_track() == Some(track) && self.tablet.io_sheet.is_none())
            .then_some(self.tablet.mixer_focus)
    }
}

/// The I/O sheet's bottom row in its `inner` rect: the channel "< n >" and, for IN, Monitor.
pub(super) fn io_sheet_bottom(inner: Rect) -> Rect {
    Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - 56.0), inner.max)
}

/// The room the I/O sheet's list has in its `inner` rect: under the 48 pt title, above the
/// bottom row, with a gap to each.
pub(super) fn io_sheet_list(inner: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(inner.left(), inner.top() + 48.0 + GAP * 2.0),
        Pos2::new(inner.right(), (io_sheet_bottom(inner).top() - GAP * 2.0).max(inner.top() + 48.0 + GAP * 2.0)),
    )
}

/// A list row's height: 52 pt, smaller down to 40 pt to fit `count` rows in `list`; a longer
/// list scrolls.
pub(super) fn io_row_height(list: Rect, count: usize) -> f32 {
    let fit = list.height() / count.max(1) as f32 - GAP;
    fit.clamp(40.0, 52.0)
}

/// A word for a strip button's name.
fn kind_name(kind: &str) -> &'static str {
    match kind {
        "strip-mute" => "Mute",
        "strip-solo" => "Solo",
        _ => "Arm",
    }
}

/// The command a strip's M, S or R runs to turn it `on`.
pub(super) fn strip_button_action(kind: &str, column: &Column, on: bool) -> Action {
    match kind {
        "strip-mute" => Action::new("track.setMute", json!({ "tracks": [column.track.0], "mute": on })),
        "strip-solo" => {
            Action::new("track.setSolo", json!({ "tracks": [column.track.0], "solo": on, "exclusive": false }))
        }
        _ => Action::new("track.setArm", json!({ "track": column.track.0, "armed": on, "exclusive": false })),
    }
}

/// The pills of a strip: IN, OUT and MIDI TO, with what each is set to and whether it routes
/// anything.
/// The narrowest a strip is drawn.
const MIN_STRIP: f32 = 40.0;

pub(super) fn pill_rows(column: &Column, grid: &TrackGrid) -> Vec<(IoKind, &'static str, String, bool)> {
    let _ = grid;
    let input = if column.plays_notes {
        let port = crate::session::mixer_io::port_text(&column.midi_input.port);
        (port, column.midi_input.port != MidiPort::Nothing)
    } else if column.plays_audio {
        match column.audio_input.channels {
            InputChannels::None => ("No input".to_owned(), false),
            InputChannels::Mono(c) => (format!("In {c}"), true),
            InputChannels::Stereo(c) => (format!("In {c}/{}", c.saturating_add(1)), true),
        }
    } else {
        ("\u{2014}".to_owned(), false)
    };
    let out = column.output_name.clone().unwrap_or_else(|| "Main".to_owned());
    let midi_to = if column.plays_notes {
        let text = crate::session::mixer_io::target_text(&column.midi_output.target, &column.midi_targets);
        (text, column.midi_output.target != MidiTarget::Nothing)
    } else {
        ("\u{2014}".to_owned(), false)
    };
    vec![
        (IoKind::In, "IN", input.0, input.1),
        (IoKind::Out, "OUT", out, true),
        (IoKind::MidiTo, "MIDI TO", midi_to.0, midi_to.1),
    ]
}

fn io_title(column: &Column, kind: IoKind) -> &'static str {
    match kind {
        IoKind::In if column.plays_notes => "MIDI FROM",
        IoKind::In => "AUDIO FROM",
        IoKind::Out => "AUDIO TO",
        IoKind::MidiTo => "MIDI TO",
    }
}

/// The rows of a pill's list: each its words, the parameters its command takes, whether it is
/// the one set and whether it can be chosen.
pub(super) fn io_rows(column: &Column, kind: IoKind, grid: &TrackGrid) -> Vec<(String, serde_json::Value, bool, bool)> {
    let mut rows = Vec::new();
    match kind {
        IoKind::In if column.plays_notes => {
            let input = &column.midi_input;
            rows.push(("All ins".to_owned(), json!({ "port": "all" }), input.port == MidiPort::All, true));
            let chosen = match &input.port {
                MidiPort::Named(name) if !grid.midi_ports.contains(name) => Some(name),
                _ => None,
            };
            for name in grid.midi_ports.iter().chain(chosen) {
                let label = if Some(name) == chosen { format!("{name} (not connected)") } else { name.clone() };
                rows.push((label, json!({ "port": name }), input.port == MidiPort::Named(name.clone()), true));
            }
            rows.push(("No input".to_owned(), json!({ "port": "none" }), input.port == MidiPort::Nothing, true));
        }
        IoKind::In if column.plays_audio => {
            for (label, params) in
                crate::interaction::menus::audio_input_picks(&column.audio_input, grid.input_channels)
            {
                let on = crate::interaction::menus::audio_is(&column.audio_input, &params);
                rows.push((label, params, on, true));
            }
        }
        IoKind::In => {}
        IoKind::Out => {
            rows.push(("Main".to_owned(), json!({ "to": "main" }), column.output_name.is_none(), true));
            for group in
                grid.columns.iter().filter(|c| c.kind == ColumnKind::Group && !c.folder && c.track != column.track)
            {
                rows.push((
                    group.name.clone(),
                    json!({ "to": group.track.0 }),
                    column.output == Some(group.track),
                    true,
                ));
            }
        }
        IoKind::MidiTo if column.plays_notes => {
            let output = &column.midi_output;
            rows.push(("No output".to_owned(), json!({ "to": "none" }), output.target == MidiTarget::Nothing, true));
            for (other, name, refused) in &column.midi_targets {
                rows.push((
                    name.clone(),
                    json!({ "to": format!("track:{}", other.0) }),
                    output.target == MidiTarget::Track(*other),
                    !*refused,
                ));
            }
            let chosen = match &output.target {
                MidiTarget::Port(name) if !grid.midi_output_ports.contains(name) => Some(name),
                _ => None,
            };
            for name in grid.midi_output_ports.iter().chain(chosen) {
                let label =
                    if Some(name) == chosen { format!("{name} (not connected)") } else { format!("{name} (port)") };
                rows.push((label, json!({ "to": name }), output.target == MidiTarget::Port(name.clone()), true));
            }
        }
        IoKind::MidiTo => {}
    }
    rows
}

/// The command a row of a pill's list runs.
pub(super) fn io_action(column: &Column, kind: IoKind, params: serde_json::Value) -> Action {
    let mut params = params;
    params["track"] = json!(column.track.0);
    match kind {
        IoKind::In if column.plays_notes => Action::new("track.setMidiInput", params),
        IoKind::In => Action::new("track.setAudioInput", params),
        IoKind::Out => Action::new("track.setOutput", params),
        IoKind::MidiTo => Action::new("track.setMidiOutput", params),
    }
}

/// A pill: its word small at the left, what it is set to big beside it, outlined in `tint`
/// while it routes something (`button[kind="pill"][checked]`).
#[allow(clippy::too_many_arguments)]
fn pill(
    ui: &Ui,
    rect: Rect,
    word: &str,
    text: &str,
    name: &str,
    routed: bool,
    tint: Color32,
    focused: bool,
) -> Response {
    let id = Id::unique(("tablet-pill", name));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON.attribute("kind", "pill").color(tint).attr(Checked, routed).response(&response).enter();
    let inner = style.paint(ui.painter(), rect).content;
    let small = {
        let mut f = font();
        f.size *= 0.75;
        f
    };
    let caption_style = el::LABEL.attribute("kind", "caption").enter();
    // The word beside the route where both fit whole, else the word over the route (a narrow
    // strip): never cut to "MI...".
    let word_width = widgets::text_width(ui, word, small.clone());
    let text_width = widgets::text_width(ui, text, font());
    let room = inner.width() - 26.0;
    if word_width + text_width <= room {
        let caption =
            Rect::from_min_size(Pos2::new(inner.left() + 10.0, inner.top()), Vec2::new(word_width, inner.height()));
        widgets::text_in(ui.painter(), caption, Align2::LEFT_CENTER, word, small, caption_style.color());
        drop(caption_style);
        let words = Rect::from_min_max(
            Pos2::new(caption.right() + 6.0, inner.top()),
            Pos2::new(inner.right() - 10.0, inner.bottom()),
        );
        widgets::text_in(ui.painter(), words, Align2::LEFT_CENTER, text, font(), style.color());
    } else {
        let middle = inner.top() + inner.height() * 0.42;
        let caption =
            Rect::from_min_max(Pos2::new(inner.left() + 8.0, inner.top()), Pos2::new(inner.right() - 8.0, middle));
        widgets::text_in(ui.painter(), caption, Align2::CENTER_BOTTOM, word, small, caption_style.color());
        drop(caption_style);
        let words =
            Rect::from_min_max(Pos2::new(inner.left() + 8.0, middle), Pos2::new(inner.right() - 8.0, inner.bottom()));
        widgets::text_in(
            ui.painter(),
            words,
            Align2::CENTER_CENTER,
            text,
            tablet::fitted_font(ui, text, words.width()),
            style.color(),
        );
    }
    drop(style);
    if focused {
        focus_ring(ui, rect);
    }
    response
}

/// A device row: a dot in the track's color (dim when the device is off) and its name.
fn device_row(ui: &Ui, rect: Rect, label: &str, name: &str, enabled: bool, tint: Color32, focused: bool) -> Response {
    let id = Id::unique(("tablet-device-row", name));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON
        .attribute("kind", "device-row")
        .attribute("state", if enabled { "on" } else { "off" })
        .color(tint)
        .response(&response)
        .enter();
    let inner = style.paint(ui.painter(), rect).content;
    let dot = Rect::from_center_size(Pos2::new(inner.left() + 12.0, inner.center().y), Vec2::splat(10.0));
    ui.painter().rect_filled(dot, 1.0, if enabled { tint } else { style.accent() });
    let words = Rect::from_min_max(Pos2::new(dot.right() + 8.0, inner.top()), inner.max);
    widgets::text_in(
        ui.painter(),
        words,
        Align2::LEFT_CENTER,
        label,
        tablet::fitted_font(ui, label, words.width()),
        style.color(),
    );
    drop(style);
    if focused {
        focus_ring(ui, rect);
    }
    response
}

/// A row of a sheet's list: `list-row`, `[selected]` on the one set, `[disabled]` on one that
/// cannot be chosen.
pub(super) fn sheet_row(ui: &Ui, rect: Rect, label: &str, on: bool, enabled: bool, focused: bool) -> Response {
    let id = Id::unique(("tablet-sheet-row", label));
    let response = widgets::button_area(ui, rect, id, label);
    let style = el::LIST_ROW
        .attribute("kind", "sheet")
        .attr(Selected, on)
        .attribute("disabled", if enabled { "" } else { "true" })
        .response(&response)
        .enter();
    let inner = style.paint(ui.painter(), rect).content;
    let ink = if enabled { style.color() } else { style.color().gamma_multiply(0.4) };
    widgets::text_in(
        ui.painter(),
        inner.shrink2(Vec2::new(14.0, 0.0)),
        Align2::LEFT_CENTER,
        label,
        tablet::font_sized(1.3),
        ink,
    );
    drop(style);
    if focused {
        focus_ring(ui, rect);
    }
    response
}

/// The keyboard's focus round `rect`: `tablet-focus`, the theme's selected outline.
pub(super) fn focus_ring(ui: &Ui, rect: Rect) {
    let style = el::TABLET_FOCUS.enter();
    style.paint(ui.painter(), rect.expand(3.0));
}

/// A fader in `area`: a rail, the level in `tint` up to `position` and a wide cap.
fn draw_fader(ui: &Ui, area: Rect, position: f64, tint: Color32, response: &Response) {
    let fader = el::FADER.attribute("kind", "tablet").color(tint).response(response).enter();
    let cap_h = (area.width() * 0.5).clamp(18.0, 34.0);
    let travel = Rect::from_min_max(
        Pos2::new(area.left(), area.top() + cap_h / 2.0),
        Pos2::new(area.right(), area.bottom() - cap_h / 2.0),
    );
    let rail =
        Rect::from_center_size(travel.center(), Vec2::new((area.width() * 0.1).clamp(4.0, 8.0), travel.height()));
    ui.painter().rect_filled(rail, 3.0, fader.background());
    let y = travel.bottom() - travel.height() * position as f32;
    ui.painter().rect_filled(Rect::from_min_max(Pos2::new(rail.left(), y), rail.max), 3.0, fader.accent());
    let cap = Rect::from_center_size(Pos2::new(area.center().x, y), Vec2::new(area.width(), cap_h));
    ui.painter().rect_filled(cap, 4.0, fader.color());
    let line = Rect::from_center_size(cap.center(), Vec2::new(cap.width() * 0.7, 3.0));
    ui.painter().rect_filled(line, 1.0, fader.accent());
}

#[cfg(test)]
#[path = "tablet_mixer_tests.rs"]
mod tests;
