// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode (`docs/spec/tablet-mode.md`): a touch frame around Suhina's own views. A top bar
//! that is always there (the transport, the browser, undo and redo, the project display, the
//! pages, Back to arrangement and the menu), a middle bar (shift, the track and the device, the
//! deck's modes and the page's own buttons) and a deck of pads, knobs, mutes, a small mixer,
//! steps or keys along the bottom. The page in the middle is one of the views Suhina has: the
//! Launcher, the Arrangement, the mixer, the clip editor or the device chain.
//!
//! Every button runs a command Suhina already has, through [`App::do_action`] and
//! [`App::run_menu_item`] as its keys and menus do; the looks are the theme's (`tablet`,
//! `tablet-bar`, `lcd`, `deck`, `deck-pad`, `menu-grid`, `menu-tile`, `project-sheet`).

use super::*;
use crate::kit::element::{self as el, Checked, Playing, Recording};
use crate::settings::tablet_settings::{DeckMode, Page};
use egui::Response;

/// The top bar's height.
pub(super) const TOP_BAR: f32 = 64.0;
/// The middle bar's height.
pub(super) const MIDDLE_BAR: f32 = 56.0;
/// The deck's height while it is open.
pub(super) const DECK: f32 = 176.0;
/// A page's own row of buttons (the clip editor's, the device page's).
pub(super) const PAGE_ROW: f32 = 48.0;
/// The room between buttons.
const GAP: f32 = 6.0;
/// The room round a bar's contents.
const INSET: f32 = 8.0;
/// The words on the buttons, where the theme sets no `font-size`.
const TEXT: f32 = 14.0;

/// What a sheet over the page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Sheet {
    #[default]
    None,
    /// The menu grid, with the menu whose items show (by its place in the menu bar).
    Menu(Option<usize>),
    /// The project sheet, opened from the project display.
    Project,
}

/// What tablet mode keeps between frames.
#[derive(Debug)]
pub(super) struct TabletUi {
    pub page: Page,
    /// The page the clip editor was opened from: Escape and BACK go back there.
    pub clip_from: Option<Page>,
    pub sheet: Sheet,
    /// SHIFT is held down (latched by a tap): finer drags on the deck.
    pub shift: bool,
    /// The octave the pads and keys play, from -3 to 4 (0 plays from C1 on the pads, C3 on the
    /// keys).
    pub octave: i32,
    /// The bar the steps show, from 0.
    pub bar: usize,
    /// The Arrangement keeps the play position in view.
    pub follow: bool,
    /// The mixer page shows the strips' device lists and sends.
    pub mixer_devices: bool,
    pub mixer_sends: bool,
    /// The clip page's properties column is folded to the edge.
    pub clip_folded: bool,
    /// The notes the pads and keys hold down: the control and its key.
    pub held: Vec<(Id, u8)>,
    /// `device.fold` asked to fold or unfold the selected device.
    pub fold_asked: bool,
    /// The room the page had in the last frame: where the sheets go.
    pub page_rect: Rect,
    /// A deck knob or fader being dragged: its value as the drag left it, so the drag is smooth
    /// while the engine catches up.
    pub dragging: Option<(Id, f64)>,
}

impl Default for TabletUi {
    fn default() -> Self {
        Self {
            page: Page::Launcher,
            clip_from: None,
            sheet: Sheet::None,
            shift: false,
            octave: 0,
            bar: 0,
            follow: true,
            mixer_devices: true,
            mixer_sends: true,
            clip_folded: false,
            held: Vec::new(),
            fold_asked: false,
            page_rect: Rect::NOTHING,
            dragging: None,
        }
    }
}

/// A row of buttons laid out from the left and from the right of a bar.
pub(super) struct Row {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

impl Row {
    pub(super) fn new(rect: Rect) -> Self {
        let inner = rect.shrink2(Vec2::new(INSET, INSET * 0.75));
        Self { left: inner.left(), right: inner.right(), top: inner.top(), bottom: inner.bottom() }
    }

    /// The next `width` from the left.
    pub(super) fn take(&mut self, width: f32) -> Rect {
        let rect = Rect::from_min_max(Pos2::new(self.left, self.top), Pos2::new(self.left + width, self.bottom));
        self.left += width + GAP;
        rect
    }

    /// The next `width` from the right.
    pub(super) fn take_right(&mut self, width: f32) -> Rect {
        let rect = Rect::from_min_max(Pos2::new(self.right - width, self.top), Pos2::new(self.right, self.bottom));
        self.right -= width + GAP;
        rect
    }

    /// What is left between the two sides.
    pub(super) fn rest(&self) -> Rect {
        Rect::from_min_max(Pos2::new(self.left, self.top), Pos2::new(self.right.max(self.left), self.bottom))
    }

    /// A gap wider than the buttons' own, between groups.
    pub(super) fn space(&mut self, width: f32) {
        self.left += width;
    }
}

/// The font of tablet mode's words: the theme's `font-family` and `font-size` where it sets them.
pub(super) fn font() -> egui::FontId {
    theme::ui_font(TEXT)
}

/// A button's width for `label`: its words and room on each side.
pub(super) fn width_for(ui: &Ui, label: &str) -> f32 {
    (widgets::text_width(ui, label, font()) + 28.0).max(64.0)
}

/// A button of tablet mode: `label` on a `button[kind]`, `[checked]` while `on`. Named `label`
/// for readers and tests unless `name` says otherwise.
pub(super) fn button(ui: &Ui, rect: Rect, label: &str, kind: &str, on: bool) -> Response {
    button_named(ui, rect, label, label, kind, on)
}

pub(super) fn button_named(ui: &Ui, rect: Rect, label: &str, name: &str, kind: &str, on: bool) -> Response {
    let id = Id::unique(("tablet-button", kind, name));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON.attribute("kind", kind).attr(Checked, on).response(&response).enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, on, 4.0);
    widgets::text_in(ui.painter(), rect.shrink2(Vec2::new(6.0, 0.0)), Align2::CENTER_CENTER, label, font(), ink);
    response
}

/// The value's box between a pair of step buttons.
const VALUE_BOX: f32 = 52.0;

/// The current number in its box between a pair of step buttons: `label[kind="value"]`, its box
/// drawn as the sheet gives it, with the selected track's color as its `color` attribute (a sheet
/// draws the number in it with `color: attr(color type(<color>))`).
pub(super) fn value(ui: &Ui, rect: Rect, text: &str, tint: Option<egui::Color32>) {
    let builder = el::LABEL.attribute("kind", "value");
    let style = match tint {
        Some(tint) => builder.color(tint).enter(),
        None => builder.enter(),
    };
    let inner = style.paint(ui.painter(), rect).content;
    widgets::text_in(ui.painter(), inner, Align2::CENTER_CENTER, text, font(), style.color());
}

/// `[< WORD] [value] [WORD >]` from the left of `row`: two buttons that step back and on
/// (`< TRACK`, `TRACK >`) with the current number in a small box between them, named so for
/// readers and tests, with `scope` before the name where two rows have the same word. Which was
/// pressed: -1, 1 or 0.
pub(super) fn stepper(ui: &Ui, row: &mut Row, word: &str, shown: (&str, Option<egui::Color32>), scope: &str) -> i32 {
    let (back, on) = (format!("< {word}"), format!("{word} >"));
    let rects = [row.take(width_for(ui, &back)), row.take(VALUE_BOX), row.take(width_for(ui, &on))];
    stepper_in(ui, rects, (&back, &on), shown, scope)
}

/// [`stepper`] from the right of `row`.
pub(super) fn stepper_right(
    ui: &Ui,
    row: &mut Row,
    word: &str,
    shown: (&str, Option<egui::Color32>),
    scope: &str,
) -> i32 {
    let (back, on) = (format!("< {word}"), format!("{word} >"));
    let on_rect = row.take_right(width_for(ui, &on));
    let value_rect = row.take_right(VALUE_BOX);
    let back_rect = row.take_right(width_for(ui, &back));
    stepper_in(ui, [back_rect, value_rect, on_rect], (&back, &on), shown, scope)
}

fn stepper_in(
    ui: &Ui,
    [back_rect, value_rect, on_rect]: [Rect; 3],
    (back, on): (&str, &str),
    (shown, tint): (&str, Option<egui::Color32>),
    scope: &str,
) -> i32 {
    let name = |label: &str| if scope.is_empty() { label.to_owned() } else { format!("{scope} {label}") };
    let mut step = 0;
    if button_named(ui, back_rect, back, &name(back), "step", false).clicked() {
        step = -1;
    }
    value(ui, value_rect, shown, tint);
    if button_named(ui, on_rect, on, &name(on), "step", false).clicked() {
        step = 1;
    }
    step
}

/// One of the transport's buttons, its symbol drawn rather than typed.
fn transport_button(ui: &Ui, rect: Rect, name: &str, symbol: Symbol, lit: (bool, bool)) -> Response {
    let id = Id::unique(("tablet-transport", name));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON
        .attribute("kind", "transport")
        .attr(Checked, lit.0 || lit.1)
        .attr(Playing, lit.0)
        .attr(Recording, lit.1)
        .response(&response)
        .enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, lit.0 || lit.1, 4.0);
    let side = rect.height().min(rect.width()) * 0.34;
    let center = rect.center();
    let painter = ui.painter();
    match symbol {
        Symbol::Stop => {
            painter.rect_filled(Rect::from_center_size(center, Vec2::splat(side)), 1.0, ink);
        }
        Symbol::Play => {
            let h = side * 0.6;
            let points = vec![
                center + Vec2::new(-h * 0.8, -h),
                center + Vec2::new(h * 1.0, 0.0),
                center + Vec2::new(-h * 0.8, h),
            ];
            painter.add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
        }
        Symbol::Record => {
            painter.circle_filled(center, side * 0.55, ink);
        }
    }
    response
}

#[derive(Clone, Copy)]
enum Symbol {
    Stop,
    Play,
    Record,
}

/// A place counted from 1, or "-" for none (0).
fn number(n: usize) -> String {
    if n == 0 { "-".to_owned() } else { n.to_string() }
}

/// "1.2.3" and "0:41" for `beat`: the bar, the beat and the sixteenth, and the time.
pub(super) fn position_text(beat: f64, tempo: f64, numerator: u32, denominator: u32) -> (String, String) {
    let beat = if beat.is_finite() { beat.max(0.0) } else { 0.0 };
    let per_bar = f64::from(numerator.max(1)) * 4.0 / f64::from(denominator.max(1));
    let bar = (beat / per_bar).floor();
    let in_bar = beat - bar * per_bar;
    let beat_unit = 4.0 / f64::from(denominator.max(1));
    let beat_in_bar = (in_bar / beat_unit).floor();
    let sixteenth = ((in_bar - beat_in_bar * beat_unit) / 0.25).floor();
    let position = format!("{}.{}.{}", bar as u64 + 1, beat_in_bar as u64 + 1, sixteenth as u64 + 1);
    let seconds = if tempo > 0.0 { beat * 60.0 / tempo } else { 0.0 };
    let whole = seconds.floor() as u64;
    (position, format!("{}:{:02}", whole / 60, whole % 60))
}

impl App {
    /// Whether the window shows tablet mode this frame: the setting on and a project open.
    pub(super) fn tablet_shows(&self) -> bool {
        self.settings.view.tablet.on && !self.projects.is_empty() && !self.start_panel_open()
    }

    /// The page tablet mode shows, when it shows.
    pub(super) fn tablet_page(&self) -> Option<Page> {
        self.tablet_shows().then_some(self.tablet.page)
    }

    /// Whether the page shows the detail area over the whole page (the clip editor, the devices).
    pub(super) fn tablet_detail_page(&self) -> bool {
        matches!(self.tablet_page(), Some(Page::Clip | Page::Device))
    }

    /// `device.fold`: fold the selected device to a bar in the chain, or unfold it.
    pub(super) fn toggle_device_fold(&mut self) {
        self.tablet.fold_asked = true;
    }

    /// `track`'s place in the project's tracks, from 1; 0 for one that is not there.
    fn track_number(&self, track: TrackId) -> usize {
        self.session().and_then(|s| s.project().tracks.iter().position(|t| t.id == track)).map_or(0, |i| i + 1)
    }

    /// `track`'s own color (Suhina's, or the one a project brought), for the numbers between the
    /// step buttons.
    fn track_tint(&self, track: Option<TrackId>) -> Option<egui::Color32> {
        let track = track?;
        let project = self.session()?.project();
        let (index, found) = project.tracks.iter().enumerate().find(|(_, t)| t.id == track)?;
        let rgb = crate::interaction::grid::track_color(found, index);
        Some(egui::Color32::from_rgb(rgb.0, rgb.1, rgb.2))
    }

    /// The track the frame's selectors and the deck act on.
    pub(super) fn tablet_track(&self) -> Option<TrackId> {
        match self.shown {
            View::Session => self.view.selected,
            View::Arrangement => self.arrangement.selected_tracks.first().copied(),
        }
    }

    /// Goes to `page`, through the commands the mouse interface's view switches run.
    pub(super) fn tablet_go(&mut self, page: Page, actions: &mut Vec<Action>) {
        match page {
            Page::Launcher | Page::Mixer => self.do_action("view.session", actions),
            Page::Arranger => self.do_action("view.arrangement", actions),
            Page::Clip => {
                if self.tablet.page != Page::Clip {
                    self.tablet.clip_from = Some(self.tablet.page);
                }
                self.detail_showing = detail_view::Showing::Clip;
                self.track_devices = false;
                self.show_editor();
            }
            Page::Device => {
                self.detail_showing = detail_view::Showing::Devices;
                self.track_devices = true;
                self.show_editor();
            }
        }
        self.tablet.page = page;
        self.tablet.sheet = Sheet::None;
    }

    /// Before the frame is drawn: what a double click or a key asked of tablet mode, and the
    /// layouts its pages give the views.
    pub(super) fn tablet_before(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if std::mem::take(&mut self.tablet.fold_asked)
            && let Some((track, at)) = self.selected_device.clone()
        {
            let folded = detail_view::device_folded(ctx, track, &at);
            detail_view::set_device_folded(ctx, track, &at, !folded);
        }
        let shows = self.tablet_shows();
        detail_view::set_tablet(ctx, shows);
        detail_view::set_clip_column_folded(ctx, shows && self.tablet.clip_folded);
        if !shows {
            self.view.tablet = None;
            return;
        }
        // A double click on a clip opens it on the clip page.
        if (self.view.clip_opened || self.arrangement.clip_opened) && self.tablet.page != Page::Clip {
            self.tablet_go(Page::Clip, actions);
        }
        // Escape leaves a sheet, then the clip page for the page it was opened from.
        if !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.tablet.sheet != Sheet::None {
                self.tablet.sheet = Sheet::None;
            } else if self.tablet.page == Page::Clip
                && let Some(from) = self.tablet.clip_from.take()
            {
                self.tablet_go(from, actions);
            }
        }
        self.view.tablet = match self.tablet.page {
            Page::Mixer => Some(crate::session::session_view::TabletLayout::Mixer {
                devices: self.tablet.mixer_devices,
                sends: self.tablet.mixer_sends,
            }),
            _ => Some(crate::session::session_view::TabletLayout::Launcher),
        };
        // The Launcher and the mixer are the Launcher view; the Arrangement its own.
        match self.tablet.page {
            Page::Launcher | Page::Mixer if self.shown != View::Session => self.shown = View::Session,
            Page::Arranger if self.shown != View::Arrangement => self.shown = View::Arrangement,
            _ => {}
        }
        // FOLLOW keeps the play position in the Arrangement's view.
        if self.tablet.follow
            && self.tablet.page == Page::Arranger
            && let Some(session) = self.session()
            && let Some(player) = session.player()
        {
            let monitor = player.monitor();
            if monitor.running() {
                let x = monitor.beat() as f32 * self.arrangement.beat_width;
                let width = (self.tablet.page_rect.width() - 260.0).max(200.0);
                let scroll = self.arrangement.scroll.x;
                if x < scroll || x > scroll + width * 0.9 {
                    self.arrangement.scroll.x = (x - width * 0.1).max(0.0);
                }
            }
        }
    }

    /// The frame's bars, drawn before the window's grid takes the room left: the top bar, then
    /// the deck and the middle bar along the bottom.
    pub(super) fn tablet_frame(&mut self, ui: &mut Ui, grid: &TrackGrid, cpu: Option<u32>, actions: &mut Vec<Action>) {
        let page = self.tablet.page;
        egui::Panel::top("tablet-top-bar")
            .exact_size(TOP_BAR)
            .show_separator_line(false)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let _tablet = el::TABLET.attribute("kind", page.id()).enter();
                let bar = el::TABLET_BAR.attribute("kind", "top").enter();
                let rect = bar.paint(ui.painter(), ui.max_rect()).content;
                self.tablet_top_bar(ui, rect, grid, cpu, actions);
            });
        let folded = self.settings.view.tablet.is_folded(page);
        if !folded {
            egui::Panel::bottom("tablet-deck")
                .exact_size(DECK)
                .show_separator_line(false)
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    let _tablet = el::TABLET.attribute("kind", page.id()).enter();
                    let mode = self.settings.view.tablet.deck(page);
                    let deck = el::DECK.attribute("kind", mode.id()).enter();
                    let rect = deck.paint(ui.painter(), ui.max_rect()).content;
                    self.tablet_deck(ui, rect, grid, mode, actions);
                });
        }
        egui::Panel::bottom("tablet-middle-bar")
            .exact_size(MIDDLE_BAR)
            .show_separator_line(false)
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let _tablet = el::TABLET.attribute("kind", page.id()).enter();
                let bar = el::TABLET_BAR.attribute("kind", "middle").enter();
                let rect = bar.paint(ui.painter(), ui.max_rect()).content;
                self.tablet_middle_bar(ui, rect, actions);
            });
        if matches!(page, Page::Clip | Page::Device) {
            egui::Panel::top("tablet-page-row")
                .exact_size(PAGE_ROW)
                .show_separator_line(false)
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    let _tablet = el::TABLET.attribute("kind", page.id()).enter();
                    let bar = el::TABLET_BAR.attribute("kind", "page").enter();
                    let rect = bar.paint(ui.painter(), ui.max_rect()).content;
                    match page {
                        Page::Clip => self.tablet_clip_row(ui, rect, actions),
                        _ => self.tablet_device_row(ui, rect, actions),
                    }
                });
        }
        self.tablet.page_rect = ui.available_rect_before_wrap();
    }

    fn tablet_top_bar(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        grid: &TrackGrid,
        cpu: Option<u32>,
        actions: &mut Vec<Action>,
    ) {
        let mut row = Row::new(rect);
        let running = grid.running;
        let recording = self.session().is_some_and(|s| s.records_arrangement());
        let square = row.bottom - row.top;
        let wide = square * 1.15;
        if transport_button(ui, row.take(wide), "Stop", Symbol::Stop, (false, false)).clicked() {
            self.do_action("transport.stop", actions);
        }
        if transport_button(ui, row.take(wide), "Play", Symbol::Play, (running, false)).clicked() {
            // SHIFT and play goes on from where it stopped: the play command's own toggle.
            if self.tablet.shift {
                self.do_action("transport.toggle", actions);
            } else {
                self.do_action("transport.play", actions);
            }
        }
        if transport_button(ui, row.take(wide), "Record", Symbol::Record, (false, recording)).clicked() {
            self.do_action("transport.toggleRecord", actions);
        }
        row.space(GAP);
        for (label, action, on) in [
            ("BROWSE", "view.browser", self.settings.browser_open),
            ("UNDO", "edit.undo", false),
            ("REDO", "edit.redo", false),
        ] {
            if button(ui, row.take(width_for(ui, label)), label, "tablet", on).clicked() {
                self.do_action(action, actions);
            }
        }
        row.space(GAP);
        // From the right: the menu, Back to arrangement, the pages.
        let menu_on = matches!(self.tablet.sheet, Sheet::Menu(_));
        if button(ui, row.take_right(width_for(ui, "MENU")), "MENU", "tablet", menu_on).clicked() {
            self.tablet.sheet = if menu_on { Sheet::None } else { Sheet::Menu(None) };
        }
        let overrides = self.session().and_then(|s| s.player()).is_some_and(|player| {
            let monitor = player.monitor();
            grid.columns
                .iter()
                .filter_map(|column| column.launcher)
                .any(|column| monitor.column(column).is_some_and(|state| state.overrides_arrangement))
        });
        if button_named(ui, row.take_right(width_for(ui, "< ARR")), "< ARR", "Back to arrangement", "tablet", overrides)
            .clicked()
        {
            self.do_action("launcher.backToArrangement", actions);
        }
        row.space(0.0);
        let pages: Vec<Rect> =
            Page::ALL.iter().rev().map(|page| row.take_right(width_for(ui, page.label()).max(96.0))).collect();
        for (page, rect) in Page::ALL.iter().rev().zip(pages) {
            if button(ui, rect, page.label(), "page", self.tablet.page == *page).clicked() {
                self.tablet_go(*page, actions);
            }
        }
        // The project display in what is left.
        let lcd = row.rest();
        if lcd.width() > 40.0 {
            self.tablet_lcd(ui, lcd, grid, cpu);
        }
    }

    /// The project display: the project's name, the CPU, the tempo, the position and the time. A
    /// tap opens the project sheet.
    fn tablet_lcd(&mut self, ui: &mut Ui, rect: Rect, grid: &TrackGrid, cpu: Option<u32>) {
        let response = widgets::button_area(ui, rect, Id::unique("tablet-lcd"), "Project");
        let style = el::LCD.response(&response).enter();
        let inner = style.paint(ui.painter(), rect).content.shrink2(Vec2::new(10.0, 0.0));
        let name = self
            .projects
            .active()
            .map(|id| {
                let name = self.projects.name(id).unwrap_or("Untitled");
                let dirty = self.projects.get(id).is_some_and(Session::has_unsaved_changes);
                format!("{name}{}", if dirty { "*" } else { "" })
            })
            .unwrap_or_default();
        let (numerator, denominator) = self
            .session()
            .map(|s| {
                let signature = &s.project().transport.time_signature;
                (u32::from(signature.numerator), u32::from(signature.denominator))
            })
            .unwrap_or((4, 4));
        let (position, time) = position_text(grid.beat, grid.tempo_bpm, numerator, denominator);
        let cpu = cpu.map_or_else(|| "CPU -".to_owned(), |milli| format!("CPU {}%", milli / 10));
        let tempo = format!("{:.1}", grid.tempo_bpm);
        let painter = ui.painter();
        let title = el::LABEL.attribute("kind", "title").enter();
        let half = inner.width() * 0.42;
        let name_rect = Rect::from_min_max(inner.min, Pos2::new(inner.left() + half, inner.bottom()));
        widgets::text_in(painter, name_rect, Align2::LEFT_CENTER, &name, theme::ui_font(TEXT + 4.0), title.color());
        drop(title);
        let label = el::LABEL.enter();
        let fields = [cpu, tempo, position, time];
        let room = Rect::from_min_max(Pos2::new(name_rect.right(), inner.top()), inner.max);
        let each = room.width() / fields.len() as f32;
        for (index, text) in fields.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(room.left() + each * index as f32, room.top()),
                Vec2::new(each, room.height()),
            );
            widgets::text_in(painter, cell, Align2::RIGHT_CENTER, text, theme::mono_font(TEXT + 2.0), label.color());
        }
        if response.clicked() {
            self.tablet.sheet = if self.tablet.sheet == Sheet::Project { Sheet::None } else { Sheet::Project };
        }
    }

    fn tablet_middle_bar(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut row = Row::new(rect);
        let page = self.tablet.page;
        if button(ui, row.take(width_for(ui, "SHIFT")), "SHIFT", "tablet", self.tablet.shift).clicked() {
            self.tablet.shift = !self.tablet.shift;
        }
        row.space(GAP);
        // The track and the device: back and on through the project's tracks and the chain, the
        // number of the one selected between.
        let track = self.tablet_track();
        let track_number = track.map_or_else(|| "-".to_owned(), |t| number(self.track_number(t)));
        let tint = self.track_tint(track);
        match stepper(ui, &mut row, "TRACK", (&track_number, tint), "") {
            -1 => self.do_action("track.selectPrevious", actions),
            1 => self.do_action("track.selectNext", actions),
            _ => {}
        }
        row.space(GAP);
        let device_number = self
            .selected_device
            .as_ref()
            .filter(|(t, _)| Some(*t) == track)
            .map_or_else(|| "-".to_owned(), |(_, at)| number(at.0.first().copied().unwrap_or(0) + 1));
        match stepper(ui, &mut row, "DEVICE", (&device_number, tint), "") {
            -1 => self.do_action("device.selectPrevious", actions),
            1 => self.do_action("device.selectNext", actions),
            _ => {}
        }
        row.space(GAP * 2.0);
        let mode = self.settings.view.tablet.deck(page);
        for each in DeckMode::ALL {
            let rect = row.take(width_for(ui, each.label()).clamp(72.0, 84.0));
            if button(ui, rect, each.label(), "deck-mode", mode == each).clicked() {
                self.settings.view.tablet.set_deck(page, each);
                self.settings.view.tablet.set_folded(page, false);
                self.settings_changed = true;
            }
        }
        // From the right: FOLD or OPEN, then the page's own.
        let folded = self.settings.view.tablet.is_folded(page);
        let fold = if folded { "OPEN" } else { "FOLD" };
        if button(ui, row.take_right(width_for(ui, "FOLD").max(width_for(ui, "OPEN"))), fold, "tablet", folded)
            .clicked()
        {
            self.settings.view.tablet.set_folded(page, !folded);
            self.settings_changed = true;
        }
        match page {
            Page::Mixer => {
                for (label, on) in [
                    ("SENDS", self.tablet.mixer_sends),
                    ("DEVICES", self.tablet.mixer_devices),
                    ("I/O", self.settings.view.mixer_io),
                ] {
                    if button(ui, row.take_right(width_for(ui, label)), label, "tablet", on).clicked() {
                        match label {
                            "SENDS" => self.tablet.mixer_sends = !on,
                            "DEVICES" => self.tablet.mixer_devices = !on,
                            _ => {
                                self.settings.view.mixer_io = !on;
                                self.view.show_io = !on;
                                self.settings_changed = true;
                            }
                        }
                    }
                }
            }
            _ => {
                if matches!(page, Page::Arranger)
                    && button(ui, row.take_right(width_for(ui, "FOLLOW")), "FOLLOW", "tablet", self.tablet.follow)
                        .clicked()
                {
                    self.tablet.follow = !self.tablet.follow;
                }
                // The bar of the steps, or the octave of the pads and keys.
                // < BAR and BAR > choose the bar in STEPS and the octave in PADS and KEYS.
                if matches!(mode, DeckMode::Steps | DeckMode::Pads | DeckMode::Keys) {
                    let shown = match mode {
                        DeckMode::Steps => number(self.tablet.bar + 1),
                        _ => self.tablet.octave.to_string(),
                    };
                    match (stepper_right(ui, &mut row, "BAR", (&shown, self.track_tint(self.tablet_track())), ""), mode)
                    {
                        (-1, DeckMode::Steps) => self.tablet.bar = self.tablet.bar.saturating_sub(1),
                        (1, DeckMode::Steps) => self.tablet.bar = (self.tablet.bar + 1).min(999),
                        (-1, _) => self.tablet.octave = (self.tablet.octave - 1).max(-3),
                        (1, _) => self.tablet.octave = (self.tablet.octave + 1).min(4),
                        _ => {}
                    }
                }
            }
        }
    }

    /// The clip page's row: fold the properties, move to the clip above or below and to the
    /// track beside, the piano roll's tools, grid and quantize, and twice or half the length.
    fn tablet_clip_row(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut row = Row::new(rect);
        let folded = self.tablet.clip_folded;
        let fold = if folded { "UNFOLD" } else { "FOLD" };
        if button(ui, row.take(width_for(ui, "UNFOLD")), fold, "tablet", folded).clicked() {
            self.tablet.clip_folded = !folded;
        }
        row.space(GAP);
        // The clip above or below on its track (its scene, or its place on the lane), and the
        // same scene on the track beside.
        let (clip_number, track_number) = match self.shown_clip() {
            Some(detail_view::ClipRef::Slot(track, scene)) => (number(scene + 1), number(self.track_number(track))),
            // An arrangement clip has no number of its own on its lane.
            Some(detail_view::ClipRef::Arrangement(track, _)) => ("-".to_owned(), number(self.track_number(track))),
            None => ("-".to_owned(), "-".to_owned()),
        };
        let tint = self.track_tint(self.shown_clip().map(detail_view::ClipRef::track));
        match stepper(ui, &mut row, "CLIP", (&clip_number, tint), "Clip page") {
            -1 => self.do_action("selection.up", actions),
            1 => self.do_action("selection.down", actions),
            _ => {}
        }
        row.space(GAP);
        match stepper(ui, &mut row, "TRACK", (&track_number, tint), "Clip page") {
            -1 => self.do_action("selection.left", actions),
            1 => self.do_action("selection.right", actions),
            _ => {}
        }
        row.space(GAP * 2.0);
        let tool = self.piano_roll.tool;
        for (label, action, index) in
            [("SELECT", "pianoRoll.tool1", 0), ("DRAW", "pianoRoll.tool2", 1), ("ERASE", "pianoRoll.tool4", 3)]
        {
            let on = crate::detail::piano_roll::Tool::ALL.get(index).is_some_and(|(t, _)| *t == tool);
            if button(ui, row.take(width_for(ui, label)), label, "tablet", on).clicked() {
                self.do_action(action, actions);
            }
        }
        row.space(GAP * 2.0);
        for (label, action) in [
            ("GRID FINER", "pianoRoll.gridNarrow"),
            ("GRID WIDER", "pianoRoll.gridWiden"),
            ("QUANT", "pianoRoll.quantize"),
        ] {
            if button(ui, row.take(width_for(ui, label)), label, "tablet", false).clicked() {
                self.do_action(action, actions);
            }
        }
        if let Some(piano) = self.piano_clip(self.shown_clip()) {
            for (label, factor) in [("HALF", 0.5), ("DOUBLE", 2.0)] {
                if button(ui, row.take_right(width_for(ui, label)), label, "tablet", false).clicked() {
                    let mut params = piano.address.clone();
                    params["length"] = json!((piano.length * factor).clamp(1.0 / 64.0, 120_000.0));
                    actions.push(Action::new("clip.setLength", params));
                }
            }
        }
        if let Some(from) = self.tablet.clip_from
            && button(ui, row.take_right(width_for(ui, "BACK")), "BACK", "tablet", false).clicked()
        {
            self.tablet.clip_from = None;
            self.tablet_go(from, actions);
        }
    }

    /// The device page's row: fold the selected device, open its editor (the plug-in page), and
    /// add a device.
    fn tablet_device_row(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut row = Row::new(rect);
        let folded =
            self.selected_device.as_ref().is_some_and(|(track, at)| detail_view::device_folded(ui.ctx(), *track, at));
        let fold = if folded { "UNFOLD DEVICE" } else { "FOLD DEVICE" };
        if button(ui, row.take(width_for(ui, "UNFOLD DEVICE")), fold, "tablet", folded).clicked() {
            self.do_action("device.fold", actions);
        }
        if button(ui, row.take(width_for(ui, "EDITOR")), "EDITOR", "tablet", false).clicked() {
            self.do_action("view.plugin", actions);
        }
        if button(ui, row.take_right(width_for(ui, "+ DEVICE")), "+ DEVICE", "tablet", false).clicked() {
            self.do_action("view.quickAdd", actions);
        }
    }
}

#[cfg(test)]
#[path = "tablet_tests.rs"]
mod tests;
