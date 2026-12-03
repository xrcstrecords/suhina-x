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
/// The room between buttons.
const GAP: f32 = 6.0;
/// The least room the project display keeps in the top bar.
const LCD_LEAST: f32 = 200.0;
/// How much bigger tablet mode draws the dialogs than the mouse interface.
pub(super) const DIALOG_ZOOM: f32 = crate::kit::dialog::TABLET_ZOOM;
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
    /// A page of Settings, opened from its icon on the menu page.
    Settings(crate::settings::settings_view::Page),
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
    /// The clip page's properties column is folded to the edge.
    pub clip_folded: bool,
    /// The notes the pads, keys and chords hold down: the control, its keys and where they sound.
    pub held: Vec<super::tablet_deck::HeldNotes>,
    /// The fingers on the screen (`tablet_touch`).
    pub touches: super::tablet_touch::Touches,
    /// `device.fold` asked to fold or unfold the selected device.
    pub fold_asked: bool,
    /// The room between the top bar and the middle bar, as the last frame drew them: where the
    /// browser goes, over the page's whole width.
    pub browser_room: Rect,
    /// The places of the items the keys reach on the sheet drawn now, and on the one drawn last.
    pub nav_rects: Vec<Rect>,
    pub sheet_rects: Vec<Rect>,
    /// The track the Launcher and the mixer were last brought to: a new selection (`< TRACK`,
    /// `TRACK >`, the keys) is brought into view by banks of eight.
    pub followed: Option<TrackId>,
    /// The room the page had in the last frame: where the sheets go.
    pub page_rect: Rect,
    /// A deck knob or fader being dragged: its value as the drag left it, so the drag is smooth
    /// while the engine catches up.
    pub dragging: Option<(Id, f64)>,
    /// The layers of the menus and lists opened from a zoomed part (the browser, the settings
    /// sheet), zoomed with it ([`App::tablet_zoomed`]).
    pub zoomed_layers: std::collections::HashMap<egui::LayerId, egui::emath::TSTransform>,
    /// The context menus and lists opened from a page drawn at its own size (a track's, a
    /// clip's, a device's menu), zoomed by [`App::tablet_zoom_menus`]: they keep their zoom,
    /// not the page's.
    pub menu_layers: std::collections::HashSet<egui::LayerId>,
    /// The keyboard on the screen, while a text field has the keys.
    pub keyboard: super::tablet_keyboard::KeyboardState,
    /// What the top of the mixer's strips shows.
    pub mixer_mode: super::tablet_mixer::MixerMode,
    /// The mixer's bank of eight strips, from 0.
    pub bank: usize,
    /// The list a pill of the mixer opened: the track and which pill.
    pub io_sheet: Option<(TrackId, super::tablet_mixer::IoKind)>,
    /// The peaks the mixer's readouts hold, by track id (the main one by `u64::MAX`), linear.
    pub peaks: std::collections::HashMap<u64, f32>,
    /// The arrow keys are in use: the item they are on shows its outline.
    pub nav_shown: bool,
    /// The item of the selected strip the arrow keys are on.
    pub mixer_focus: usize,
    /// The row of the sheet over the page the arrow keys are on, and how many it has.
    pub sheet_focus: usize,
    pub sheet_items: usize,
    /// Where SHIFT was drawn: a finger held on it holds SHIFT down.
    pub shift_rect: Rect,
    /// How many items the keys can reach on the sheet drawn this frame, so far.
    pub nav_count: usize,
    /// Enter was pressed in this frame (its number): the item the keys are on acts.
    pub nav_enter: Option<u64>,
    /// This frame's number.
    pub frame: u64,
    /// How many items a row of the sheet over the page has: what Up and Down step by.
    pub sheet_columns: usize,
    /// How many items the selected strip of the mixer has for the keys.
    pub mixer_items: usize,
    /// The list of the deck's modes is open under (or over) the one deck-mode button a narrow
    /// middle bar has.
    pub deck_menu: bool,
    /// The layer the page of Settings on the settings sheet was drawn on last.
    pub settings_layer: Option<egui::LayerId>,
    /// The control of that page the keys were on last.
    pub settings_focus: Option<Id>,
    /// The arrow pressed on the settings sheet this frame, for the page's controls.
    pub settings_move: Option<super::tablet_nav::NavKey>,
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
            clip_folded: false,
            held: Vec::new(),
            touches: super::tablet_touch::Touches::default(),
            fold_asked: false,
            browser_room: Rect::NOTHING,
            nav_rects: Vec::new(),
            sheet_rects: Vec::new(),
            followed: None,
            page_rect: Rect::NOTHING,
            dragging: None,
            zoomed_layers: std::collections::HashMap::new(),
            menu_layers: std::collections::HashSet::new(),
            keyboard: super::tablet_keyboard::KeyboardState::default(),
            mixer_mode: super::tablet_mixer::MixerMode::Mix,
            bank: 0,
            io_sheet: None,
            peaks: std::collections::HashMap::new(),
            nav_shown: false,
            mixer_focus: 0,
            sheet_focus: 0,
            sheet_items: 0,
            shift_rect: Rect::NOTHING,
            nav_count: 0,
            nav_enter: None,
            settings_layer: None,
            settings_focus: None,
            settings_move: None,
            frame: 0,
            sheet_columns: 1,
            mixer_items: 0,
            deck_menu: false,
        }
    }
}

/// A row of buttons laid out from the left and from the right of a bar. A bar's row
/// ([`Row::flow`]) never lays one button over another: what its buttons asked for in the last
/// frame tells it whether they fit. When they do not, the buttons and the gaps narrow, down to
/// [`LEAST_SQUEEZE`] of their width; when that is not enough, the right group follows the left one
/// and the row scrolls sideways under a finger.
pub(super) struct Row {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    /// How much of their width the buttons and gaps get, 1 where they fit.
    squeeze: f32,
    /// How far the row is scrolled sideways while it is wider than the bar.
    offset: f32,
    /// What the buttons, gaps and the room kept free asked for this frame, at their full width.
    asked: f32,
    /// Where a bar's row keeps what it asked for, for the next frame.
    keep: Option<(egui::Context, Id)>,
}

/// The narrowest a row's buttons get, against their own width, before the row scrolls.
pub(super) const LEAST_SQUEEZE: f32 = 0.7;

/// How far the middle bar narrows its seven deck-mode buttons before it shows one instead.
const DECK_MODES_SQUEEZE: f32 = 0.8;

impl Row {
    pub(super) fn new(rect: Rect) -> Self {
        let inner = rect.shrink2(Vec2::new(INSET, INSET * 0.75));
        Self {
            left: inner.left(),
            right: inner.right(),
            top: inner.top(),
            bottom: inner.bottom(),
            squeeze: 1.0,
            offset: 0.0,
            asked: 0.0,
            keep: None,
        }
    }

    /// A bar's row named `name` in `rect`: as [`Row::new`], laid out so its buttons never overlap
    /// (see [`Row`]).
    pub(super) fn flow(ui: &Ui, rect: Rect, name: &str) -> Self {
        let mut row = Self::new(rect);
        let id = Id::unique(("tablet-row", name));
        let room = row.right - row.left;
        let asked = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
        let (squeeze, wide) = fit(asked, room);
        row.squeeze = squeeze;
        if let Some(wide) = wide {
            // Too wide even narrowed: the right group goes after the left one, and a drag
            // sideways on the bar scrolls it.
            let reach = (wide - room).max(0.0);
            let scroll = ui.interact(rect, id.with("scroll"), Sense::drag());
            let mut offset = ui.ctx().data(|d| d.get_temp::<f32>(id.with("offset"))).unwrap_or(0.0);
            offset = (offset - scroll.drag_delta().x).clamp(0.0, reach);
            ui.ctx().data_mut(|d| d.insert_temp(id.with("offset"), offset));
            row.offset = offset;
            row.left -= offset;
            row.right = row.left + wide;
        }
        row.keep = Some((ui.ctx().clone(), id));
        row
    }

    /// The next `width` from the left.
    pub(super) fn take(&mut self, width: f32) -> Rect {
        self.asked += width + GAP;
        let (width, gap) = (width * self.squeeze, GAP * self.squeeze);
        let rect = Rect::from_min_max(Pos2::new(self.left, self.top), Pos2::new(self.left + width, self.bottom));
        self.left += width + gap;
        rect
    }

    /// The next `width` from the right.
    pub(super) fn take_right(&mut self, width: f32) -> Rect {
        self.asked += width + GAP;
        let (width, gap) = (width * self.squeeze, GAP * self.squeeze);
        let rect = Rect::from_min_max(Pos2::new(self.right - width, self.top), Pos2::new(self.right, self.bottom));
        self.right -= width + gap;
        rect
    }

    /// What is left between the two sides.
    pub(super) fn rest(&self) -> Rect {
        Rect::from_min_max(Pos2::new(self.left, self.top), Pos2::new(self.right.max(self.left), self.bottom))
    }

    /// Keeps at least `width` free between the two sides (the project display's room).
    pub(super) fn keep_free(&mut self, width: f32) {
        self.asked += width;
    }

    /// A gap wider than the buttons' own, between groups.
    pub(super) fn space(&mut self, width: f32) {
        self.asked += width;
        self.left += width * self.squeeze;
    }
}

impl Drop for Row {
    fn drop(&mut self) {
        if let Some((ctx, id)) = self.keep.take() {
            let asked = self.asked;
            let changed = ctx.data(|d| d.get_temp::<f32>(id)).is_none_or(|last| (last - asked).abs() > 0.5);
            ctx.data_mut(|d| d.insert_temp(id, asked));
            // Laid out again at once with what it asked for, not a frame late.
            if changed {
                ctx.request_repaint();
            }
        }
    }
}

/// How a row that asks for `asked` points fits in `room`: the share of their width its buttons
/// get, and, when even the narrowest is too wide, the width the row runs to (it scrolls).
pub(super) fn fit(asked: f32, room: f32) -> (f32, Option<f32>) {
    if asked <= room || asked <= 0.0 {
        return (1.0, None);
    }
    let squeeze = room / asked;
    if squeeze >= LEAST_SQUEEZE { (squeeze, None) } else { (LEAST_SQUEEZE, Some(asked * LEAST_SQUEEZE)) }
}

/// The font of tablet mode's words: the theme's `font-family` and `font-size` where it sets them.
pub(super) fn font() -> egui::FontId {
    theme::ui_font(TEXT)
}

/// Tablet mode's font, `times` its size: a sheet's rows and titles.
pub(super) fn font_sized(times: f32) -> egui::FontId {
    let mut font = font();
    font.size *= times;
    font
}

/// A button's width for `label`: its words and room on each side.
pub(super) fn width_for(ui: &Ui, label: &str) -> f32 {
    (widgets::text_width(ui, label, font()) + 22.0).max(56.0)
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
    let words = rect.shrink2(Vec2::new(6.0, 0.0));
    widgets::text_in(ui.painter(), words, Align2::CENTER_CENTER, label, fitted_font(ui, label, words.width()), ink);
    response
}

/// Tablet mode's font, smaller where `label` is wider than `room` (a row narrowed to fit), down
/// to [`LEAST_SQUEEZE`] of its size.
pub(super) fn fitted_font(ui: &Ui, label: &str, room: f32) -> egui::FontId {
    let mut font = font();
    let width = widgets::text_width(ui, label, font.clone());
    if width > room && width > 0.0 {
        font.size *= (room / width).clamp(LEAST_SQUEEZE, 1.0);
    }
    font
}

/// A button with an icon before its word: the clip page's tools. Its width for `label`.
pub(super) fn icon_width(ui: &Ui, label: &str) -> f32 {
    width_for(ui, label) + ICON + 2.0
}

/// The side of a button's icon.
const ICON: f32 = 22.0;

/// A tablet button, `button[kind="tool"]`, with `icon` before `label`: lit while `on`.
pub(super) fn icon_button(
    ui: &Ui,
    rect: Rect,
    icon: crate::interaction::toolbar::IconButton,
    label: &str,
    on: bool,
) -> Response {
    let id = Id::unique(("tablet-button", "tool", label));
    let response = widgets::button_area(ui, rect, id, label);
    let style = el::BUTTON.attribute("kind", "tool").attr(Checked, on).response(&response).enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, on, 4.0);
    let font = fitted_font(ui, label, rect.width() - ICON - 18.0);
    let word = widgets::text_width(ui, label, font.clone());
    let left = (rect.center().x - (ICON + 6.0 + word) / 2.0).max(rect.left() + 4.0);
    let icon_rect = Rect::from_min_size(Pos2::new(left, rect.center().y - ICON / 2.0), Vec2::splat(ICON));
    icon.draw(ui.painter(), icon_rect, ink, ICON / 14.0);
    let text =
        Rect::from_min_max(Pos2::new(icon_rect.right() + 6.0, rect.top()), Pos2::new(rect.right(), rect.bottom()));
    widgets::text_in(ui.painter(), text, Align2::LEFT_CENTER, label, font, ink);
    response
}

/// A tablet button that opens a list under it: `button[kind="menu"]`, its word and a chevron,
/// lit while its list is open.
pub(super) fn menu_button(ui: &Ui, rect: Rect, label: &str, name: &str, on: bool) -> Response {
    let id = Id::unique(("tablet-button", "menu", name));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON.attribute("kind", "menu").attr(Checked, on).response(&response).enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, on, 4.0);
    let text = Rect::from_min_max(rect.min, Pos2::new(rect.right() - 18.0, rect.bottom()));
    widgets::text_in(ui.painter(), text, Align2::CENTER_CENTER, label, fitted_font(ui, label, text.width() - 8.0), ink);
    let c = Pos2::new(rect.right() - 16.0, rect.center().y);
    let points = vec![c + Vec2::new(-5.0, -3.0), c + Vec2::new(5.0, -3.0), c + Vec2::new(0.0, 3.0)];
    ui.painter().add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
    response
}

/// The value's box between a pair of step buttons.
const VALUE_BOX: f32 = 52.0;

/// The one deck-mode button of a narrow middle bar: wide enough for any mode's word and its
/// chevron.
fn deck_mode_width(ui: &Ui) -> f32 {
    DeckMode::ALL.iter().map(|m| width_for(ui, m.label())).fold(0.0, f32::max) + 18.0
}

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

/// A track's name with its number before it, as a pad or a strip shows it: `name` as it is where
/// it already starts with that number (a name such as `# MIDI` is shown numbered, `10-JD-800`
/// carries its own), else the number, a space and the name.
pub(super) fn numbered(number: usize, name: &str) -> String {
    let digits = number.to_string();
    let own = name.strip_prefix(digits.as_str()).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()));
    if own { name.to_owned() } else { format!("{digits} {name}") }
}

/// A place counted from 1, or "-" for none (0).
fn number(n: usize) -> String {
    if n == 0 { "-".to_owned() } else { n.to_string() }
}

/// The widest text a field of the project display shows in use, its room kept whatever it
/// shows now: the CPU up to 100 %, the tempo up to 999.9, the position up to bar 999, the time up
/// to 99:59. `None` for the key, which changes only when it is set.
pub(super) fn lcd_reserve(text: &str) -> Option<&'static str> {
    if text.starts_with("CPU") {
        Some("CPU 100%")
    } else if text.contains(':') {
        Some("00:00")
    } else if text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.matches('.').count() == 2 {
        Some("000.0.0")
    } else if text.chars().all(|c| c.is_ascii_digit() || c == '.') && text.matches('.').count() == 1 {
        Some("000.0")
    } else {
        None
    }
}

/// Which fields the project display shows on its fields row, given whether a set of fields fits
/// on one row beside the name (`fits`), and whether the CPU goes on the name's row instead: all
/// five where they fit, else the CPU, the tempo, the key and the position; where even those leave
/// no room for the name, the name goes on a row of its own above the tempo, the key and the
/// position, with the CPU at that row's right end. The CPU shows in every case.
pub(super) fn lcd_fields(
    cpu: String,
    tempo: String,
    key: String,
    position: String,
    time: String,
    fits: impl Fn(&[String]) -> bool,
) -> (Vec<String>, Option<String>) {
    let all = vec![cpu.clone(), tempo.clone(), key.clone(), position.clone(), time];
    if fits(&all) {
        return (all, None);
    }
    let few = vec![cpu.clone(), tempo.clone(), key.clone(), position.clone()];
    if fits(&few) {
        return (few, None);
    }
    (vec![tempo, key, position], Some(cpu))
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

/// A scale's mode as the project display shows it: MAJ, MIN, DOR and the like.
pub(super) fn short_mode(mode: suhina_engine::model::ScaleMode) -> &'static str {
    use suhina_engine::model::ScaleMode;
    match mode {
        ScaleMode::Major => "MAJ",
        ScaleMode::Minor => "MIN",
        ScaleMode::HarmonicMinor => "HMIN",
        ScaleMode::MelodicMinor => "MMIN",
        ScaleMode::Dorian => "DOR",
        ScaleMode::Phrygian => "PHR",
        ScaleMode::Lydian => "LYD",
        ScaleMode::Mixolydian => "MIX",
        ScaleMode::Locrian => "LOC",
        ScaleMode::MajorPentatonic => "MPENT",
        ScaleMode::MinorPentatonic => "mPENT",
        ScaleMode::Blues => "BLUES",
    }
}

impl App {
    /// Whether the window shows tablet mode this frame: the setting on and a project open.
    pub(super) fn tablet_shows(&self) -> bool {
        self.settings.view.tablet.on && !self.projects.is_empty() && !self.start_panel_open()
    }

    /// Whether the window is drawn at tablet mode's size: while it shows, and at the start
    /// screen (no project open) while it is on, so the start panel and the dialogs over it are
    /// big enough for fingers.
    pub(super) fn tablet_zooms(&self) -> bool {
        self.tablet_shows() || (self.settings.view.tablet.on && self.start_panel_open())
    }

    /// The page tablet mode shows, when it shows.
    pub(super) fn tablet_page(&self) -> Option<Page> {
        self.tablet_shows().then_some(self.tablet.page)
    }

    /// Whether the page shows the detail area over the whole page (the clip editor, the devices).
    pub(super) fn tablet_detail_page(&self) -> bool {
        matches!(self.tablet_page(), Some(Page::Clip | Page::Device))
    }

    /// Draws `draw` on a layer of its own named `name`, `zoom` times its size, over `rect`: what
    /// `draw` is given is `rect` in the layer's own points. The menus and lists it opens come up
    /// zoomed as well, next to what opened them.
    pub(super) fn tablet_zoomed(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        rect: Rect,
        zoom: f32,
        draw: impl FnOnce(&mut App, &mut Ui, Rect),
    ) -> egui::LayerId {
        let origin = rect.min;
        let logical = Rect::from_min_size(origin, rect.size() / zoom);
        let layer = egui::LayerId::new(egui::Order::Middle, Id::unique(("tablet-zoomed", name)));
        let transform = egui::emath::TSTransform::new(origin.to_vec2() * (1.0 - zoom), zoom);
        ctx.set_transform_layer(layer, transform);
        let before = ctx.memory(|m| m.areas().visible_layer_ids());
        crate::kit::floating::area(ctx, layer.id, crate::kit::floating::Kind::Own)
            .order(egui::Order::Middle)
            .fixed_pos(origin)
            .default_size(logical.size())
            .constrain(false)
            .show(ctx, |ui| {
                // As big as the room, whatever size the area had before (an area is egui's
                // default size the first time it shows).
                ui.set_min_size(logical.size());
                ui.set_max_size(logical.size());
                ui.set_clip_rect(logical);
                draw(self, ui, logical);
            });
        ctx.move_to_top(layer);
        // A menu or list opened from it this frame: zoomed round the same point.
        let after = ctx.memory(|m| m.areas().visible_layer_ids());
        for opened in after.difference(&before) {
            if *opened != layer && opened.order != egui::Order::Background {
                let transform = opened_transform(ctx, *opened, zoom, transform);
                ctx.set_transform_layer(*opened, transform);
                self.tablet.zoomed_layers.insert(*opened, transform);
            }
        }
        self.follow_popups(ctx);
        layer
    }

    /// egui's lists and menus open over zoomed layers move while they show (a list is placed
    /// before its size is known, then again): each frame, their zoom follows where they hang from.
    fn follow_popups(&mut self, ctx: &egui::Context) {
        for (layer, transform) in &mut self.tablet.zoomed_layers {
            // A menu zoomed over a page at its own size keeps its zoom ([`App::tablet_zoom_menus`]):
            // the page under it, its opener, is drawn at 1.
            let menu = self.tablet.menu_layers.contains(layer);
            if egui::Popup::is_id_open(ctx, layer.id) {
                let follows = match egui::AreaState::load(ctx, layer.id).filter(|_| menu) {
                    Some(state) => state.pivot_pos.map_or(*transform, |pivot| {
                        let zoom = menu_zoom(transform.scaling, state.rect(), ctx.content_rect());
                        popup_transform(state.rect(), pivot, zoom, ctx.content_rect())
                    }),
                    None => opened_transform(ctx, *layer, transform.scaling, *transform),
                };
                if follows != *transform {
                    *transform = follows;
                    ctx.set_transform_layer(*layer, follows);
                }
            }
        }
    }

    /// At the end of a frame, while tablet mode shows: every egui menu or list open over a page
    /// drawn at its own size (a context menu on a track, a clip, a device, a browser row, a
    /// drop-down) zoomed [`DIALOG_ZOOM`] times round the point it hangs from, so its rows are as
    /// big for fingers as those of the menus opened from a zoomed part. A submenu takes the zoom
    /// of the menu it opens from. Menus opened from a zoomed part are left to it (already in
    /// `zoomed_layers`), so none is zoomed twice; [`App::tablet_refit`] keeps them on the screen.
    pub(super) fn tablet_zoom_menus(&mut self, ctx: &egui::Context) {
        if !self.tablet_shows() {
            return;
        }
        let declared = crate::kit::floating::declared(ctx);
        let open = ctx.memory(|m| m.areas().visible_layer_ids());
        for layer in open {
            if layer.order == egui::Order::Background
                || self.tablet.zoomed_layers.contains_key(&layer)
                || declared.contains_key(&layer.id)
            {
                continue;
            }
            let Some(state) = egui::AreaState::load(ctx, layer.id) else { continue };
            let Some(pivot) = state.pivot_pos else { continue };
            // Hanging from a zoomed menu (a submenu): that menu's zoom; else tablet mode's. egui
            // keeps a submenu open in its menu's state, not as an open popup, so a submenu is
            // known by the zoomed menu it hangs from, beside its corner (egui puts it at the
            // right of its entry, or at the left where it would not fit). The menu's zoom is the one this app gave
            // it: in the middle of a frame egui has none for it yet.
            let opened = [Vec2::new(-2.0, 0.0), Vec2::new(2.0, 0.0)]
                .into_iter()
                .filter_map(|side| ctx.layer_id_at(pivot + side).filter(|menu| *menu != layer))
                .find_map(|menu| self.tablet.zoomed_layers.get(&menu))
                .map(|transform| transform.scaling)
                .filter(|zoom| *zoom > 1.0);
            if opened.is_none() && !egui::Popup::is_id_open(ctx, layer.id) {
                continue;
            }
            let zoom =
                opened.or_else(|| opener_zoom(ctx, layer, &state).filter(|zoom| *zoom > 1.0)).unwrap_or(DIALOG_ZOOM);
            let zoom = menu_zoom(zoom, state.rect(), ctx.content_rect());
            let transform = popup_transform(state.rect(), pivot, zoom, ctx.content_rect());
            ctx.set_transform_layer(layer, transform);
            self.tablet.zoomed_layers.insert(layer, transform);
            self.tablet.menu_layers.insert(layer);
        }
    }

    /// The dialogs over the window, `draw` drawing them over the room it is given: in tablet
    /// mode that room is the window's [`DIALOG_ZOOM`] times smaller, and what they draw is zoomed
    /// back to the window, so a dialog's words, fields and buttons are big enough for fingers.
    pub(super) fn tablet_dialogs(&mut self, ctx: &egui::Context, window: Rect, draw: impl FnOnce(&mut App, Rect)) {
        if !self.tablet_zooms() {
            draw(self, window);
            return;
        }
        let zoom = DIALOG_ZOOM;
        let logical = Rect::from_min_size(window.min, window.size() / zoom);
        let transform = egui::emath::TSTransform::new(window.min.to_vec2() * (1.0 - zoom), zoom);
        let before = ctx.memory(|m| m.areas().visible_layer_ids());
        draw(self, logical);
        let after = ctx.memory(|m| m.areas().visible_layer_ids());
        for opened in after.difference(&before) {
            if opened.order != egui::Order::Background && !self.tablet.zoomed_layers.contains_key(opened) {
                let transform = opened_transform(ctx, *opened, zoom, transform);
                ctx.set_transform_layer(*opened, transform);
                self.tablet.zoomed_layers.insert(*opened, transform);
            }
        }
        self.follow_popups(ctx);
    }

    /// At the end of a frame: the menus, lists and dialogs zoomed with a part of tablet mode put
    /// where they can be seen whole. A drop-down's list, a menu, a tooltip or a list of the app's
    /// own (quick add) is placed by egui on the window's own points, next to what opened it or in
    /// the window's middle: zoomed round the part's corner as well it would land far from there,
    /// past the screen's right and bottom edges. Those are zoomed round their own place instead,
    /// kept on the screen and, while the keyboard on the screen is up, above it. A dialog drawn in
    /// the part's own points keeps the part's zoom, moved up above the keyboard while it is up.
    pub(super) fn tablet_refit(&mut self, ctx: &egui::Context) {
        if self.tablet.zoomed_layers.is_empty() {
            return;
        }
        let declared = crate::kit::floating::declared(ctx);
        let screen = ctx.content_rect();
        let keys = &self.tablet.keyboard;
        let keyboard_up = self.tablet_shows() && keys.target.is_some() && keys.hidden_for != keys.target;
        let room = if keyboard_up {
            Rect::from_min_max(
                screen.min,
                Pos2::new(screen.right(), screen.bottom() - super::tablet_keyboard::KEYBOARD),
            )
        } else {
            screen
        };
        for (layer, base) in &self.tablet.zoomed_layers {
            let Some(rect) = ctx.memory(|m| m.area_rect(layer.id)) else { continue };
            let kind = declared.get(&layer.id).copied();
            let transform = match kind {
                Some(crate::kit::floating::Kind::Own) => {
                    // A dialog's box, not its veil over the whole window, decides how far up.
                    let shown = crate::kit::dialog::box_on(ctx, *layer).unwrap_or(rect);
                    above_keyboard(*base, shown, room)
                }
                // A list of the app's own (quick add) zoomed only as far as it fits above the
                // keyboard, whole: smaller words beat rows hidden under the keys.
                Some(crate::kit::floating::Kind::Popup) => {
                    let zoom = base.scaling.min(room.height() / rect.height().max(1.0)).max(1.0);
                    fit_zoomed(rect, zoom, screen, room, true)
                }
                // egui's own lists, menus and tooltips: zoomed round the point they hang from.
                _ => match egui::AreaState::load(ctx, layer.id).filter(|state| state.pivot_pos.is_some()) {
                    Some(state) => {
                        // A menu zoomed over a page at its own size keeps its zoom: its opener
                        // is drawn at 1.
                        let zoom = if self.tablet.menu_layers.contains(layer) {
                            menu_zoom(base.scaling, rect, room)
                        } else {
                            opener_zoom(ctx, *layer, &state).unwrap_or(base.scaling)
                        };
                        popup_transform(rect, state.pivot_pos.unwrap_or(rect.min), zoom, room)
                    }
                    None => fit_zoomed(rect, base.scaling, screen, room, false),
                },
            };
            ctx.set_transform_layer(*layer, transform);
        }
    }

    /// Out of tablet mode, the menus and lists once zoomed with a part of it are drawn as they
    /// are again.
    pub(super) fn tablet_unzoom(&mut self, ctx: &egui::Context) {
        self.tablet.menu_layers.clear();
        for (layer, _) in self.tablet.zoomed_layers.drain() {
            ctx.set_transform_layer(layer, egui::emath::TSTransform::IDENTITY);
        }
    }

    /// `device.fold`: fold the selected device to a bar in the chain, or unfold it.
    pub(super) fn toggle_device_fold(&mut self) {
        self.tablet.fold_asked = true;
    }

    /// A newly selected track comes into view: the mixer's (and the deck's MIX) bank of eight
    /// that holds it, and on the Launcher the columns from its bank's first once it is out of
    /// view. Only a change of selection moves them, so `< BANK` and `BANK >` stay where they were
    /// put while the selection does not change.
    fn tablet_follow_track(&mut self) {
        let track = self.tablet_track();
        if !self.tablet_shows() || track == self.tablet.followed {
            return;
        }
        self.tablet.followed = track;
        let Some(track) = track else { return };
        let Some(session) = self.session() else { return };
        let grid = TrackGrid::build(session.project(), None);
        let strips = super::tablet_mixer::strip_tracks(&grid);
        if let Some(index) = strips.iter().position(|c| c.track == track) {
            self.tablet.bank = index / super::tablet_mixer::BANK;
        }
        let columns: Vec<TrackId> = grid
            .columns
            .iter()
            .filter(|c| c.kind != crate::interaction::grid::ColumnKind::Return)
            .map(|c| c.track)
            .collect();
        if let Some(index) = columns.iter().position(|t| *t == track) {
            let first = columns[index / super::tablet_mixer::BANK * super::tablet_mixer::BANK];
            self.view.reveal_bank = Some((track, first));
        }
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
            // A clip selected without its track (drawn or opened on the lane) still names it.
            View::Arrangement => self
                .arrangement
                .selected_tracks
                .first()
                .copied()
                .or_else(|| self.arrangement.selected_clip().map(|(track, _)| track)),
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
        self.tablet_follow_track();
        // The arrows, Enter and Escape of the keyboard on the screen and the clip page, before
        // what the keyboard typed goes to its field.
        self.tablet.frame = ctx.cumulative_pass_nr();
        if self.tablet_shows() {
            self.tablet_nav_keys(ctx);
        }
        // What the keyboard on the screen typed goes to its field.
        self.tablet_keyboard_input(ctx);
        // A tap on the folded clip column's strip unfolds it.
        if detail_view::take_column_unfold(ctx) {
            self.tablet.clip_folded = false;
        }
        let shows = self.tablet_shows();
        self.tablet.touches.update(ctx);
        // The dialogs take tablet mode's looks and size while it shows, and at its start screen.
        crate::kit::dialog::set_tablet(ctx, self.tablet_zooms());
        detail_view::set_tablet(ctx, shows);
        self.piano_roll.strip.on = shows && self.tablet.page == Page::Clip;
        detail_view::set_clip_column_folded(ctx, shows && self.tablet.clip_folded);
        if !shows {
            self.view.tablet = None;
            if !self.tablet_zooms() && !self.tablet.zoomed_layers.is_empty() {
                self.tablet_unzoom(ctx);
            }
            return;
        }
        // A double click on a clip opens it on the clip page.
        if (self.view.clip_opened || self.arrangement.clip_opened) && self.tablet.page != Page::Clip {
            self.tablet_go(Page::Clip, actions);
        }
        // Escape leaves a sheet, then the clip page for the page it was opened from. A page of
        // Settings and a menu's items go back to the menu page's icons, one level at a time; a
        // list open over a page of Settings closes first, by itself.
        if !ctx.egui_wants_keyboard_input()
            && !egui::Popup::is_any_open(ctx)
            && ctx.input(|i| i.key_pressed(Key::Escape))
        {
            if self.tablet.deck_menu {
                self.tablet.deck_menu = false;
            } else if self.tablet.io_sheet.is_some() {
                self.tablet.io_sheet = None;
            } else if matches!(self.tablet.sheet, Sheet::Settings(_)) && self.plugins.manager.open {
                // The plug-in manager goes back to its page of Settings.
                self.plugins.manager.open = false;
            } else if matches!(self.tablet.sheet, Sheet::Settings(_) | Sheet::Menu(Some(_))) {
                self.tablet.sheet = Sheet::Menu(None);
            } else if self.tablet.sheet != Sheet::None {
                self.tablet.sheet = Sheet::None;
            } else if self.tablet.page == Page::Clip
                && let Some(from) = self.tablet.clip_from.take()
            {
                self.tablet_go(from, actions);
            }
        }
        // Every page but the mixer's (its own strips) lays the Launcher view out alike.
        self.view.tablet = Some(crate::session::session_view::TabletLayout::Launcher);
        // The Launcher page with the deck folded shows eight tracks by eight scenes, scaled to fit.
        self.view.tablet_fit =
            self.tablet.page == Page::Launcher && self.settings.view.tablet.is_folded(Page::Launcher);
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
                self.tablet.browser_room.min.y = ui.max_rect().bottom();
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
                self.tablet.browser_room.max.y = ui.max_rect().top();
                let rect = bar.paint(ui.painter(), ui.max_rect()).content;
                self.tablet_middle_bar(ui, rect, actions);
            });
        if matches!(page, Page::Clip | Page::Device) {
            // The clip page's strip is two rows of bar-sized buttons.
            let height = if page == Page::Clip { MIDDLE_BAR * 2.0 } else { MIDDLE_BAR };
            egui::Panel::top("tablet-page-row")
                .exact_size(height)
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
        let mut row = Row::flow(ui, rect, "top");
        let running = grid.running;
        let recording = self.session().is_some_and(|s| s.records_arrangement());
        let square = row.bottom - row.top;
        let wide = square;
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
                // BROWSE closes the menu or the project sheet: one sheet at a time.
                if action == "view.browser" && !on {
                    self.tablet.sheet = Sheet::None;
                }
                self.do_action(action, actions);
            }
        }
        row.space(GAP);
        // From the right: the menu, Back to arrangement, the pages.
        let menu_on = matches!(self.tablet.sheet, Sheet::Menu(_) | Sheet::Settings(_));
        if button(ui, row.take_right(width_for(ui, "MENU")), "MENU", "tablet", menu_on).clicked() {
            self.tablet.sheet = if menu_on { Sheet::None } else { Sheet::Menu(None) };
            // One sheet at a time: the menu closes the browser, which would lie over it.
            if !menu_on && self.settings.browser_open {
                self.do_action("view.browser", actions);
            }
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
            Page::ALL.iter().rev().map(|page| row.take_right(width_for(ui, page.label()).max(72.0))).collect();
        for (page, rect) in Page::ALL.iter().rev().zip(pages) {
            if button(ui, rect, page.label(), "page", self.tablet.page == *page).clicked() {
                self.tablet_go(*page, actions);
            }
        }
        // The project display in what is left, at least this wide.
        row.keep_free(LCD_LEAST);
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
        // The project's key; a tap on the display opens the project sheet, where it is set.
        let key = self
            .project_key()
            .map_or_else(|| "NO KEY".to_owned(), |k| format!("{} {}", k.root_name(), short_mode(k.mode)));
        let painter = ui.painter();
        let title = el::LABEL.attribute("kind", "title").enter();
        let label = el::LABEL.enter();
        // The fields keep their whole words, packed from the right, the name in what is left
        // (`lcd_fields`); the CPU always shows, at the name's row's right end where the name has a
        // row of its own.
        let gap = 14.0;
        let mono = theme::mono_font(TEXT + 2.0);
        // Each field as wide as the widest text it shows in use (`LCD_RESERVE`), so the name and
        // the fields stay where they are while the position, the time and the CPU count on.
        let field_width = |text: &str, font: &egui::FontId| {
            let reserve = lcd_reserve(text).map_or(0.0, |r| widgets::text_width(ui, r, font.clone()));
            widgets::text_width(ui, text, font.clone()).max(reserve)
        };
        let width_of = |fields: &[String], font: &egui::FontId| {
            fields.iter().map(|f| field_width(f, font)).sum::<f32>() + gap * fields.len().saturating_sub(1) as f32
        };
        const NAME_LEAST: f32 = 120.0;
        let (fields, name_row_cpu) =
            lcd_fields(cpu, tempo, key, position, time, |f| width_of(f, &mono) + NAME_LEAST <= inner.width());
        let two_rows = name_row_cpu.is_some();
        let (name_rect, fields_rect, font, name_font) = if two_rows {
            let middle = inner.center().y;
            (
                Rect::from_min_max(inner.min, Pos2::new(inner.right(), middle)),
                Rect::from_min_max(Pos2::new(inner.left(), middle), inner.max),
                theme::mono_font(TEXT),
                theme::ui_font(TEXT),
            )
        } else {
            let right = inner.right() - width_of(&fields, &mono) - gap;
            (
                Rect::from_min_max(inner.min, Pos2::new(right, inner.bottom())),
                Rect::from_min_max(Pos2::new(right + gap, inner.top()), inner.max),
                mono,
                theme::ui_font(TEXT + 4.0),
            )
        };
        // Two rows: the CPU at the right end of the name's row, as wide as "CPU 100%" so the name
        // keeps its room while the number changes.
        let name_rect = match &name_row_cpu {
            Some(cpu) => {
                let width = field_width(cpu, &font);
                let cell = Rect::from_min_max(Pos2::new(name_rect.right() - width, name_rect.top()), name_rect.max);
                widgets::text_in(painter, cell, Align2::RIGHT_CENTER, cpu, font.clone(), label.color());
                Rect::from_min_max(name_rect.min, Pos2::new(cell.left() - gap, name_rect.bottom()))
            }
            None => name_rect,
        };
        widgets::text_in(painter, name_rect, Align2::LEFT_CENTER, &name, name_font, title.color());
        drop(title);
        // From the right: the last field ends at the display's edge.
        let mut right = fields_rect.right();
        for text in fields.iter().rev() {
            let width = field_width(text, &font);
            let cell =
                Rect::from_min_max(Pos2::new(right - width, fields_rect.top()), Pos2::new(right, fields_rect.bottom()));
            widgets::text_in(painter, cell, Align2::RIGHT_CENTER, text, font.clone(), label.color());
            right -= width + gap;
        }
        if response.clicked() {
            self.tablet.sheet = if self.tablet.sheet == Sheet::Project { Sheet::None } else { Sheet::Project };
            if self.tablet.sheet == Sheet::Project && self.settings.browser_open {
                self.toggle_browser();
            }
        }
    }

    fn tablet_middle_bar(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut row = Row::flow(ui, rect, "middle");
        let page = self.tablet.page;
        let shift_rect = row.take(width_for(ui, "SHIFT"));
        self.tablet.shift_rect = shift_rect;
        let held = self.tablet.touches.active && self.tablet.touches.down_in(shift_rect);
        if button(ui, shift_rect, "SHIFT", "tablet", self.tablet.shift || held).clicked() && !self.tablet.touches.active
        {
            self.tablet.shift = !self.tablet.shift;
        } else if self.tablet.touches.active && self.tablet.touches.taps_in(shift_rect) > 0 {
            // A tap latches SHIFT; a finger held on it holds it only while it stays.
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
        let mode = self.settings.view.tablet.deck(page);
        // The mixer's middle bar has no device pair and one deck-mode button (mixer-rework.html);
        // any page's has one deck-mode button where the seven would not fit without scrolling.
        let mixer = page == Page::Mixer;
        let room = rect.width() - 2.0 * INSET;
        let one_mode = mixer || self.middle_bar_width(ui, page, mode) * DECK_MODES_SQUEEZE > room;
        if !mixer {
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
        }
        row.space(GAP * 2.0);
        if one_mode {
            let rect = row.take(deck_mode_width(ui));
            if menu_button(ui, rect, mode.label(), "Deck mode", self.tablet.deck_menu).clicked() {
                self.tablet.deck_menu = !self.tablet.deck_menu;
            }
            if self.tablet.deck_menu {
                self.deck_mode_list(ui, rect, page, mode);
            }
        } else {
            self.tablet.deck_menu = false;
            for each in DeckMode::ALL {
                let rect = row.take(width_for(ui, each.label()).clamp(72.0, 84.0));
                if button(ui, rect, each.label(), "deck-mode", mode == each).clicked() {
                    self.settings.view.tablet.set_deck(page, each);
                    self.settings.view.tablet.set_folded(page, false);
                    self.settings_changed = true;
                }
            }
        }
        // From the right: FOLD or OPEN, then the page's own.
        let folded = self.settings.view.tablet.is_folded(page);
        let fold = if folded { "OPEN" } else { "FOLD" };
        // Named apart from the clip page's FOLD (its column): one id each, or the one drawn last
        // took the other's clicks.
        let rect = row.take_right(width_for(ui, "FOLD").max(width_for(ui, "OPEN")));
        let name = if folded { "Open the deck" } else { "Fold the deck" };
        if button_named(ui, rect, fold, name, "tablet", folded).clicked() {
            self.settings.view.tablet.set_folded(page, !folded);
            self.settings_changed = true;
        }
        match page {
            Page::Mixer => {
                // BANK < [1-8] BANK >, then MIX, I/O and DEVICES.
                let count = self.session().map_or(0, |s| s.project().tracks.iter().filter(|t| !t.folder).count());
                let banks = count.div_ceil(super::tablet_mixer::BANK).max(1);
                let first = self.tablet.bank * super::tablet_mixer::BANK + 1;
                let shown = format!("{first}-{}", (first + super::tablet_mixer::BANK - 1).min(count.max(first)));
                match stepper_right(ui, &mut row, "BANK", (&shown, None), "") {
                    -1 => self.tablet.bank = self.tablet.bank.saturating_sub(1),
                    1 => self.tablet.bank = (self.tablet.bank + 1).min(banks - 1),
                    _ => {}
                }
                row.space(GAP * 2.0);
                for mode in super::tablet_mixer::MixerMode::ALL.iter().rev() {
                    let label = mode.label();
                    let rect = row.take_right(width_for(ui, label).max(84.0));
                    let name = format!("Mixer {label}");
                    if button_named(ui, rect, label, &name, "page-mode", self.tablet.mixer_mode == *mode).clicked() {
                        self.tablet.mixer_mode = *mode;
                        self.tablet.mixer_focus = 0;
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
                // The bar of the steps (< BAR, BAR >), or the octave of the pads, keys and chords
                // (< OCT, OCT >). The other modes keep the pair's room free, so the bar's buttons
                // stay where they are, under the finger, whichever mode is picked.
                if matches!(mode, DeckMode::Steps | DeckMode::Pads | DeckMode::Keys | DeckMode::Chords) {
                    let (word, shown) = match mode {
                        DeckMode::Steps => ("BAR", number(self.tablet.bar + 1)),
                        _ => ("OCT", self.tablet.octave.to_string()),
                    };
                    match (stepper_right(ui, &mut row, word, (&shown, self.track_tint(self.tablet_track())), ""), mode)
                    {
                        (-1, DeckMode::Steps) => self.tablet.bar = self.tablet.bar.saturating_sub(1),
                        (1, DeckMode::Steps) => self.tablet.bar = (self.tablet.bar + 1).min(999),
                        (-1, _) => self.tablet.octave = (self.tablet.octave - 1).max(-3),
                        (1, _) => self.tablet.octave = (self.tablet.octave + 1).min(4),
                        _ => {}
                    }
                } else {
                    let _ = row.take_right(width_for(ui, "BAR >"));
                    let _ = row.take_right(VALUE_BOX);
                    let _ = row.take_right(width_for(ui, "< BAR"));
                }
            }
        }
    }

    /// The width the middle bar asks for on `page` with the deck in `mode` and all seven
    /// deck-mode buttons: what decides whether it shows them or the one deck-mode button.
    fn middle_bar_width(&self, ui: &Ui, page: Page, mode: DeckMode) -> f32 {
        let pair = |word: &str| {
            width_for(ui, &format!("< {word}")) + VALUE_BOX + width_for(ui, &format!("{word} >")) + 3.0 * GAP
        };
        let mut width = width_for(ui, "SHIFT") + GAP * 4.0 + pair("TRACK") + pair("DEVICE");
        width += DeckMode::ALL.iter().map(|m| width_for(ui, m.label()).clamp(72.0, 84.0) + GAP).sum::<f32>();
        width += width_for(ui, "FOLD").max(width_for(ui, "OPEN")) + GAP;
        if page == Page::Arranger {
            width += width_for(ui, "FOLLOW") + GAP;
        }
        // The pair < BAR / BAR > (or < OCT / OCT >), or its room kept free: every mode asks the same.
        let _ = mode;
        width += pair("BAR");
        width
    }

    /// The deck's modes as a list of big buttons, four to a row, under the deck-mode button `at`
    /// (over the deck) or, with the deck folded, above it. A tap picks one and closes the list,
    /// as a tap anywhere else does.
    fn deck_mode_list(&mut self, ui: &Ui, at: Rect, page: Page, mode: DeckMode) {
        let ctx = ui.ctx().clone();
        let cell = Vec2::new(deck_mode_width(ui).max(96.0), MIDDLE_BAR - 8.0);
        let size = Vec2::new(cell.x * 4.0 + GAP * 5.0, cell.y * 2.0 + GAP * 3.0);
        let screen = ctx.content_rect();
        let below = screen.bottom() - at.bottom() > size.y + GAP * 2.0;
        let top = if below { at.bottom() + GAP * 2.0 } else { at.top() - GAP * 2.0 - size.y };
        let left = at.left().min(screen.right() - size.x - GAP).max(screen.left() + GAP);
        let list = Rect::from_min_size(Pos2::new(left, top), size);
        let id = Id::unique("tablet-deck-modes");
        let mut picked = None;
        egui::Area::new(id).order(egui::Order::Foreground).fixed_pos(list.min).show(&ctx, |ui| {
            ui.set_min_size(size);
            let _tablet = el::TABLET.attribute("kind", page.id()).enter();
            let sheet = el::TABLET_SHEET.enter();
            sheet.paint(ui.painter(), list);
            for (index, each) in DeckMode::ALL.iter().enumerate() {
                let (column, line) = (index % 4, index / 4);
                let rect = Rect::from_min_size(
                    list.min + Vec2::new(GAP + column as f32 * (cell.x + GAP), GAP + line as f32 * (cell.y + GAP)),
                    cell,
                );
                if button(ui, rect, each.label(), "deck-mode", mode == *each).clicked() {
                    picked = Some(*each);
                }
            }
        });
        if let Some(each) = picked {
            self.settings.view.tablet.set_deck(page, each);
            self.settings.view.tablet.set_folded(page, false);
            self.settings_changed = true;
            self.tablet.deck_menu = false;
        } else if ctx.input(|i| i.pointer.any_pressed())
            && ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| !list.contains(p) && !at.contains(p))
        {
            self.tablet.deck_menu = false;
        }
    }

    /// The clip page's strip, two rows in place of the piano roll's toolbar: fold the column,
    /// move to the clip above or below and to the track beside, the tools, the clipboard, the
    /// Rows toggles, quantize, the ghost, workflow and grid menus, twice or half the length, and
    /// BACK. Every button has its icon and its word.
    fn tablet_clip_row(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        use crate::detail::piano_roll::{StripMenu, StripState};
        use crate::interaction::toolbar::IconButton;
        let half = rect.height() / 2.0;
        let top = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + half));
        let bottom = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + half), rect.max);
        let mut row = Row::flow(ui, top, "clip-1");
        let folded = self.tablet.clip_folded;
        let fold = if folded { "UNFOLD" } else { "FOLD" };
        let name = if folded { "Unfold the clip column" } else { "Fold the clip column" };
        if button_named(ui, row.take(width_for(ui, "UNFOLD")), fold, name, "tablet", folded).clicked() {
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
        // The tools, lit while chosen.
        let tool = self.piano_roll.tool;
        for (index, (icon, label)) in [
            (IconButton::Select, "SELECT"),
            (IconButton::Draw, "DRAW"),
            (IconButton::Paint, "PAINT"),
            (IconButton::Erase, "ERASE"),
            (IconButton::Slice, "SLICE"),
            (IconButton::Mute, "MUTE"),
        ]
        .into_iter()
        .enumerate()
        {
            let on = crate::detail::piano_roll::Tool::ALL.get(index).is_some_and(|(t, _)| *t == tool);
            if icon_button(ui, row.take(icon_width(ui, label)), icon, label, on).clicked() {
                self.piano_roll.strip.pressed.push(icon);
            }
        }
        if let Some(from) = self.tablet.clip_from
            && button(ui, row.take_right(width_for(ui, "BACK")), "BACK", "tablet", false).clicked()
        {
            self.tablet.clip_from = None;
            self.tablet_go(from, actions);
        }
        if let Some(piano) = self.piano_clip(self.shown_clip()) {
            for (label, factor) in [("DOUBLE", 2.0), ("HALF", 0.5)] {
                if button(ui, row.take_right(width_for(ui, label)), label, "tablet", false).clicked() {
                    let mut params = piano.address.clone();
                    params["length"] = json!((piano.length * factor).clamp(1.0 / 64.0, 120_000.0));
                    actions.push(Action::new("clip.setLength", params));
                }
            }
        }
        // The second row: the clipboard, quantize, the Rows toggles, the menus and the grid.
        let mut row = Row::flow(ui, bottom, "clip-2");
        for (icon, label) in [
            (IconButton::Cut, "CUT"),
            (IconButton::Copy, "COPY"),
            (IconButton::Paste, "PASTE"),
            (IconButton::Duplicate, "DUPLICATE"),
        ] {
            if icon_button(ui, row.take(icon_width(ui, label)), icon, label, false).clicked() {
                self.piano_roll.strip.pressed.push(icon);
            }
        }
        row.space(GAP);
        if icon_button(ui, row.take(icon_width(ui, "QUANTIZE")), IconButton::Quantise, "QUANTIZE", false).clicked() {
            self.do_action("pianoRoll.quantize", actions);
        }
        row.space(GAP);
        let fold = self.piano_roll.fold;
        for (icon, label, on) in [
            (IconButton::Fold, "FOLD ROWS", fold == crate::detail::piano_roll_scale::Fold::Notes),
            (IconButton::Scale, "SCALE", fold == crate::detail::piano_roll_scale::Fold::Scale),
            (IconButton::Highlight, "HIGHLIGHT", self.piano_roll.highlight_scale),
        ] {
            if icon_button(ui, row.take(icon_width(ui, label)), icon, label, on).clicked() {
                self.piano_roll.strip.pressed.push(icon);
            }
        }
        row.space(GAP);
        // The menus open their lists under their buttons; the piano roll shows them. With no
        // MIDI clip open there is no piano roll to show them: the menus and the grid are greyed
        // (the clip area says "No clip selected"), and a list left open closes.
        let ctx = ui.ctx().clone();
        let has_clip = self.piano_clip(self.shown_clip()).is_some();
        if !has_clip {
            for menu in [StripMenu::Ghosts, StripMenu::Workflow, StripMenu::Grid] {
                if StripState::menu_open(&ctx, menu) {
                    StripState::toggle_menu(&ctx, menu);
                }
            }
        }
        let strip = &self.piano_roll.strip;
        let words = [
            (StripMenu::Ghosts, "GHOSTS".to_owned(), strip.ghosts),
            (StripMenu::Workflow, strip.workflow.to_uppercase(), false),
        ];
        let mut anchors = Vec::new();
        for (menu, label, lit) in words {
            let label = if label.is_empty() { "WORKFLOW".to_owned() } else { label };
            let rect = row.take(width_for(ui, &label) + 12.0);
            let open = StripState::menu_open(&ctx, menu);
            let name = match menu {
                StripMenu::Ghosts => "Ghost notes",
                _ => "Workflow",
            };
            if ui.add_enabled_ui(has_clip, |ui| menu_button(ui, rect, &label, name, open || lit)).inner.clicked() {
                StripState::toggle_menu(&ctx, menu);
            }
            anchors.push((menu, rect));
        }
        // The grid: finer and wider, and its value between them, which opens the grid menu.
        let grid = if has_clip { self.piano_roll.strip.grid.clone() } else { "-".to_owned() };
        let wider = row.take_right(width_for(ui, "GRID >"));
        let value_rect = row.take_right(width_for(ui, &grid).max(VALUE_BOX + 24.0));
        let finer = row.take_right(width_for(ui, "< GRID"));
        let step = |ui: &mut Ui, rect: Rect, label: &str, name: &str| {
            ui.add_enabled_ui(has_clip, |ui| button_named(ui, rect, label, name, "step", false)).inner.clicked()
        };
        if step(ui, finer, "< GRID", "Grid finer") {
            self.do_action("pianoRoll.gridNarrow", actions);
        }
        let open = StripState::menu_open(&ctx, StripMenu::Grid);
        if ui.add_enabled_ui(has_clip, |ui| menu_button(ui, value_rect, &grid, "Grid value", open)).inner.clicked() {
            StripState::toggle_menu(&ctx, StripMenu::Grid);
        }
        anchors.push((StripMenu::Grid, value_rect));
        if step(ui, wider, "GRID >", "Grid wider") {
            self.do_action("pianoRoll.gridWiden", actions);
        }
        self.piano_roll.strip.anchors = anchors;
    }

    /// The device page's row: fold the selected device, open its editor (the plug-in page), and
    /// add a device.
    fn tablet_device_row(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let mut row = Row::flow(ui, rect, "device");
        let folded =
            self.selected_device.as_ref().is_some_and(|(track, at)| detail_view::device_folded(ui.ctx(), *track, at));
        let fold = if folded { "UNFOLD DEVICE" } else { "FOLD DEVICE" };
        if button(ui, row.take(width_for(ui, "UNFOLD DEVICE")), fold, "tablet", folded).clicked() {
            self.do_action("device.fold", actions);
        }
        if button(ui, row.take(width_for(ui, "EDITOR")), "EDITOR", "tablet", false).clicked() {
            self.do_action("view.plugin", actions);
        }
        // The browser, as the mixer's + DEVICE opens it; one already open stays open.
        if button(ui, row.take_right(width_for(ui, "+ DEVICE")), "+ DEVICE", "tablet", false).clicked()
            && !self.settings.browser_open
        {
            self.do_action("view.browser", actions);
        }
        // While a macro learns, what it waits for, between the buttons.
        if let Some(hint) = self.learn.hint() {
            let room =
                Rect::from_min_max(Pos2::new(row.left + 12.0, rect.top()), Pos2::new(row.right - 12.0, rect.bottom()));
            let style = el::LABEL.attribute("kind", "hint").enter();
            widgets::text_in(ui.painter(), room, Align2::CENTER_CENTER, &hint.to_uppercase(), font(), style.accent());
            let said = ui.interact(room, Id::unique("tablet-learn-hint"), egui::Sense::hover());
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, hint.to_uppercase()));
        }
    }
}

/// Forgets the zoom of every layer, as the window's first frame starts. egui keeps the zoom given
/// to a layer in its memory, and the app saves that memory with the window's: a list that last
/// showed zoomed (Settings › Audio › Device on a page of tablet mode's menu) came back the next
/// run with that zoom, while nothing in tablet mode looked after it any more. On the start
/// screen the Audio settings dialog shows at its own size, and its Device list then opened twice
/// as big, far to the bottom right of its field and partly off the screen. Every zoom tablet
/// mode gives is given again each frame, so none is lost.
pub(super) fn forget_restored_zoom(ctx: &egui::Context) {
    ctx.memory_mut(|m| m.to_global.clear());
}

/// How a layer opened from a zoomed one (`transform`, `zoom` times) is drawn. egui places its own
/// drop-down lists and menus in the window's points already, next to the zoomed field that opened
/// them, so zooming them round the zoomed layer's corner as well drew them far to the bottom right,
/// mostly off the screen (Settings › Audio › Device showed no devices on a tablet). They are zoomed
/// round the point they hang from instead, and moved back onto the window when that makes them
/// stick out. Lists a zoomed layer places itself, in its own points, take its transform.
fn opened_transform(
    ctx: &egui::Context,
    opened: egui::LayerId,
    zoom: f32,
    transform: egui::emath::TSTransform,
) -> egui::emath::TSTransform {
    if !egui::Popup::is_id_open(ctx, opened.id) {
        return transform;
    }
    let Some(state) = egui::AreaState::load(ctx, opened.id) else { return transform };
    let Some(pivot) = state.pivot_pos else { return transform };
    let zoom = opener_zoom(ctx, opened, &state).unwrap_or(zoom);
    popup_transform(state.rect(), pivot, zoom, ctx.content_rect())
}

/// The zoom of the layer an egui list or menu hangs from: the one just past its pivot, on the
/// side away from the list. A list opened from a dialog drawn at its own size while a zoomed part
/// of tablet mode draws (the start screen's Audio settings) takes the dialog's size, not the
/// part's: zoomed with the part it opened far off to the bottom right of its field, in big
/// letters. `None` when no other layer is there.
fn opener_zoom(ctx: &egui::Context, popup: egui::LayerId, state: &egui::AreaState) -> Option<f32> {
    let pivot = state.pivot_pos?;
    let away = |align: egui::Align| match align {
        egui::Align::Min => -2.0,
        egui::Align::Max => 2.0,
        egui::Align::Center => 0.0,
    };
    let (dx, dy) = (away(state.pivot.x()), away(state.pivot.y()));
    let probe = if dy == 0.0 { pivot + Vec2::new(dx, 0.0) } else { pivot + Vec2::new(0.0, dy) };
    let opener = ctx.layer_id_at(probe).filter(|layer| *layer != popup)?;
    Some(ctx.layer_transform_to_global(opener).map_or(1.0, |t| t.scaling))
}

/// The zoom of a menu `menu` big (in the window's points) zoomed by [`App::tablet_zoom_menus`]: at
/// most `zoom`, and no more than lets it fit `room`'s height whole, so a long menu (a track's) is
/// never cut at the screen's foot; never under 1.
fn menu_zoom(zoom: f32, menu: Rect, room: Rect) -> f32 {
    zoom.min(room.height() / menu.height().max(1.0)).max(1.0)
}

/// The transform that zooms `popup` (in the window's points) `zoom` times round `pivot`, moved so
/// it stays inside `window` where it fits.
fn popup_transform(popup: Rect, pivot: Pos2, zoom: f32, window: Rect) -> egui::emath::TSTransform {
    let zoomed = egui::emath::TSTransform::new(pivot.to_vec2() * (1.0 - zoom), zoom);
    let shown = zoomed * popup;
    let shift = |low: f32, high: f32, min: f32, max: f32| {
        if high > max {
            (max - high).max(min - low)
        } else if low < min {
            min - low
        } else {
            0.0
        }
    };
    let delta = Vec2::new(
        shift(shown.left(), shown.right(), window.left(), window.right()),
        shift(shown.top(), shown.bottom(), window.top(), window.bottom()),
    );
    egui::emath::TSTransform::new(zoomed.translation + delta, zoom)
}

/// The transform that draws `rect` (a list placed on the window's own points) `zoom` times its
/// size inside `room` (the screen above the keyboard on the screen), on the `screen` when it is
/// taller than `room`: zoomed round its top left corner, where it hangs from what opened it,
/// or, `centered`, round the point that keeps it as far into the screen as it is (a list in the
/// window's middle stays there); then moved in so none of it is past an edge.
pub(super) fn fit_zoomed(rect: Rect, zoom: f32, screen: Rect, room: Rect, centered: bool) -> egui::emath::TSTransform {
    let size = rect.size() * zoom;
    let room = if size.y > room.height() {
        Rect::from_min_max(room.min, Pos2::new(room.right(), screen.bottom()))
    } else {
        room
    };
    let place = |at: f32, len: f32, lo: f32, hi: f32, zoomed: f32| -> f32 {
        let start = if centered && hi - lo > len {
            let share = ((at - lo) / (hi - lo - len)).clamp(0.0, 1.0);
            at - (zoomed - len) * share
        } else {
            at
        };
        start.min(hi - zoomed).max(lo)
    };
    let x = place(rect.left(), rect.width(), room.left(), room.right(), size.x);
    let y = place(rect.top(), rect.height(), room.top(), room.bottom(), size.y);
    egui::emath::TSTransform::new(Vec2::new(x, y) - rect.min.to_vec2() * zoom, zoom)
}

/// `base` (a dialog drawn in a zoomed part's own points) moved up so the dialog `rect` ends above
/// the bottom of `room` (the keyboard on the screen's top), as far as the screen's top allows.
pub(super) fn above_keyboard(base: egui::emath::TSTransform, rect: Rect, room: Rect) -> egui::emath::TSTransform {
    let shown = base * rect;
    let up = (shown.bottom() - room.bottom()).max(0.0).min((shown.top() - room.top()).max(0.0));
    egui::emath::TSTransform { translation: base.translation - Vec2::new(0.0, up), ..base }
}

#[cfg(test)]
#[path = "tablet_tests.rs"]
mod tests;
