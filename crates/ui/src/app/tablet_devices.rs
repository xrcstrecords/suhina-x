// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's DEVICE page (`docs/spec/tablet-mode.md` › Pages › Device): the track's chain as
//! tiles as tall as the page, side by side. A device's tile shows eight of its parameters at a
//! time as big knobs, a page of them; a group's tile its eight macros, each with a MAP button
//! (macro learn), and its branches. A swipe inside a tile turns its pages; a swipe elsewhere, or
//! past a tile's last page, moves along the chain a tile at a time. A finger has to go some way
//! before it counts: up or down it turns the knob it went down on, sideways it swipes, so a swipe
//! never moves a knob. A long press on a knob (a right-click with the mouse) opens its menu: Map
//! to macro, Unmap, and for a plug-in's configured parameters Remove from shown and Move.

use egui::{Align2, Id, Pos2, Rect, Sense, Ui, Vec2};
use serde_json::json;
use suhina_device_sdk::ParameterControl;
use suhina_engine::model::TrackId;

use super::tablet::{fitted_font, font};
use crate::detail::detail_view::{self, Chain, DeviceAt, DeviceBox, GraphParameter, GroupBox, Picked, tiles};
use crate::detail::macro_map::{self, Learn};
use crate::kit::element::{self as el, Checked};
use crate::kit::widgets::{self, Action};

/// Parameters on one page of a tile: two rows of four.
pub(crate) const PER_PAGE: usize = 8;
const COLUMNS: usize = 4;
/// A tile's header (its switch, name and buttons) and the row of page dots at its foot.
const HEADER: f32 = 56.0;
const DOTS: f32 = 30.0;
/// Room between tiles, and the row under them that says where in the chain the page is.
const GAP: f32 = 10.0;
const FOOT: f32 = 34.0;
/// A folded device's tile.
const FOLDED: f32 = 72.0;
/// The room one group branch's button takes in a tile's header.
const BRANCH_W: f32 = 104.0;
/// How far a finger goes before it counts, in points: up or down for a knob, sideways for a
/// swipe (which must also go at least twice as far sideways as up or down).
pub(crate) const KNOB_START: f32 = 12.0;
pub(crate) const SWIPE_START: f32 = 40.0;
/// How far a finger goes for a knob's whole travel.
const KNOB_TRAVEL: f32 = 260.0;

/// What a finger that went down on the page does, once it went far enough to tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gesture {
    /// Not yet far enough: nothing moves.
    Undecided,
    /// Up or down from a knob: it turns the knob.
    Knob,
    /// Sideways: a swipe, done when the finger lifts.
    Swipe,
}

/// What a finger that moved `moved` from where it went down does: `on_knob` when it went down on
/// a knob.
pub(crate) fn decide(moved: Vec2, on_knob: bool) -> Gesture {
    let (dx, dy) = (moved.x.abs(), moved.y.abs());
    if dx >= SWIPE_START && dx >= dy * 2.0 {
        Gesture::Swipe
    } else if on_knob && dy >= KNOB_START && dy > dx {
        Gesture::Knob
    } else {
        Gesture::Undecided
    }
}

/// How many pages `count` parameters take, at least one.
pub(crate) fn pages(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

/// Where a swipe `toward` (1 left to right through the chain, -1 back) ends: the tile's next
/// page when the tile it started on has one that way, else the next tile of the chain.
/// `page` and `pages` are the tile's, `first` the chain's first tile shown and `last_first` the
/// furthest it goes. Returns the tile's page and the first tile shown.
pub(crate) fn swiped(
    toward: isize,
    tile: Option<(usize, usize)>,
    first: usize,
    last_first: usize,
) -> (Option<usize>, usize) {
    if let Some((page, pages)) = tile
        && let Some(next) = page.checked_add_signed(toward).filter(|p| *p < pages)
    {
        return (Some(next), first);
    }
    let next = first.checked_add_signed(toward).unwrap_or(0).min(last_first);
    (None, next)
}

/// A finger on the page: where it went down, on which tile and knob, and what it does.
#[derive(Debug, Clone)]
struct Finger {
    start: Pos2,
    tile: Option<usize>,
    knob: Option<usize>,
    gesture: Gesture,
    /// The knob's travel as the finger left it, so the drag is smooth while the engine catches up.
    travel: f64,
}

fn finger_id(track: TrackId) -> Id {
    Id::unique(("tablet-tiles-finger", track.0))
}

fn first_id(track: TrackId) -> Id {
    Id::unique(("tablet-tiles-first", track.0))
}

fn shown_id(track: TrackId) -> Id {
    Id::unique(("tablet-tiles-selected", track.0))
}

fn page_id(track: TrackId, at: &DeviceAt) -> Id {
    Id::unique(("tablet-tile-page", track.0, at))
}

/// The page of the tile of the device at `at`, from 0.
pub(crate) fn tile_page(ctx: &egui::Context, track: TrackId, at: &DeviceAt) -> usize {
    ctx.data(|d| d.get_temp::<usize>(page_id(track, at))).unwrap_or(0)
}

/// The first tile the page shows for `track`'s chain, from 0.
pub(crate) fn first_tile(ctx: &egui::Context, track: TrackId) -> usize {
    ctx.data(|d| d.get_temp::<usize>(first_id(track))).unwrap_or(0)
}

/// A parameter's place on its knob's travel, 0 to 1: a logarithmic one along its logarithm.
pub(crate) fn travel_of(p: &GraphParameter, value: f64) -> f64 {
    if p.max <= p.min {
        return 0.0;
    }
    let t = if is_log(p) { (value / p.min).ln() / (p.max / p.min).ln() } else { (value - p.min) / (p.max - p.min) };
    if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 }
}

/// The value at `travel` on a parameter's knob, in its steps.
pub(crate) fn value_at(p: &GraphParameter, travel: f64) -> f64 {
    let t = travel.clamp(0.0, 1.0);
    let mut value = if is_log(p) { p.min * (p.max / p.min).powf(t) } else { p.min + (p.max - p.min) * t };
    if p.ui.step > 0.0 {
        value = p.min + ((value - p.min) / p.ui.step).round() * p.ui.step;
    } else if matches!(p.control, ParameterControl::Integer | ParameterControl::Choice | ParameterControl::Radio) {
        value = value.round();
    }
    value.clamp(p.min, p.max)
}

fn is_log(p: &GraphParameter) -> bool {
    matches!(p.control, ParameterControl::LogSlider | ParameterControl::LogKnob) && p.min > 0.0
}

fn switch_like(p: &GraphParameter) -> bool {
    matches!(p.control, ParameterControl::Toggle | ParameterControl::Button)
}

/// The parameters a device's tile pages through: those its panel lists, no live readouts.
pub(crate) fn tile_parameters(device: &DeviceBox) -> Vec<&GraphParameter> {
    device
        .graph
        .as_ref()
        .map_or_else(Vec::new, |g| g.parameters.iter().filter(|p| !p.is_readout() && p.min < p.max).collect())
}

/// One tile's place on the page.
struct Tile<'a> {
    device: &'a DeviceBox,
    rect: Rect,
    folded: bool,
}

/// How wide a tile is on a page `width` wide: three side by side, never narrower than four
/// knobs a finger can turn.
fn tile_width(width: f32) -> f32 {
    ((width - GAP * 4.0) / 3.0).clamp(380.0, 720.0)
}

/// The chain's tiles from `first`, `area` wide, and the first tile from which the rest all fit.
fn lay_out<'a>(ui: &Ui, chain: &Chain, entries: &[&'a DeviceBox], first: usize, area: Rect) -> (Vec<Tile<'a>>, usize) {
    let width = tile_width(area.width());
    let height = area.height() - FOOT;
    let folded =
        |d: &DeviceBox| chain.collapsed.contains(&d.id) || detail_view::device_folded(ui.ctx(), chain.track, &d.at);
    let widths: Vec<f32> = entries.iter().map(|d| if folded(d) { FOLDED } else { width }).collect();
    // The furthest first tile: the last tiles that fit side by side.
    let mut last_first = entries.len().saturating_sub(1);
    let mut room = area.width() - GAP;
    for (index, w) in widths.iter().enumerate().rev() {
        if *w + GAP > room {
            break;
        }
        room -= *w + GAP;
        last_first = index;
    }
    let mut x = area.left() + GAP;
    let tiles = entries
        .iter()
        .zip(&widths)
        .skip(first)
        .map(|(device, w)| {
            let rect = Rect::from_min_size(Pos2::new(x, area.top()), Vec2::new(*w, height));
            x += w + GAP;
            Tile { device, rect, folded: folded(device) }
        })
        .collect();
    (tiles, last_first)
}

/// The knob cells of a tile's body: two rows of four.
fn cells(body: Rect) -> Vec<Rect> {
    let w = body.width() / COLUMNS as f32;
    let h = body.height() / 2.0;
    (0..PER_PAGE)
        .map(|i| {
            let (row, column) = (i / COLUMNS, i % COLUMNS);
            Rect::from_min_size(
                Pos2::new(body.left() + w * column as f32, body.top() + h * row as f32),
                Vec2::new(w, h),
            )
        })
        .collect()
}

/// A tile's body (its knobs) inside `rect`: under its header, over its dots; a group's leaves
/// room for its branches at its foot.
fn body_of(rect: Rect, group: bool) -> Rect {
    let foot = if group { DOTS + 56.0 } else { DOTS };
    Rect::from_min_max(
        Pos2::new(rect.left() + 6.0, rect.top() + HEADER),
        Pos2::new(rect.right() - 6.0, rect.bottom() - foot),
    )
}

/// Draws the chain of the selected track as tiles over `area`; returns the device a tap picked.
pub(super) fn show(
    ui: &mut Ui,
    area: Rect,
    chain: &Chain,
    selected: &[(TrackId, DeviceAt)],
    actions: &mut Vec<Action>,
) -> Picked {
    let mut picked = Picked::default();
    let ctx = ui.ctx().clone();
    let track = chain.track;
    let mut entries = Vec::new();
    tiles::flattened(ui, track, &chain.devices, &chain.collapsed, &mut entries);
    if entries.is_empty() {
        widgets::text_in(
            ui.painter(),
            area,
            Align2::CENTER_CENTER,
            "No devices: + DEVICE adds one",
            font(),
            detail_view::hint_ink(),
        );
        return picked;
    }
    let learn = macro_map::learn(&ctx);
    let mut first = first_tile(&ctx, track).min(entries.len() - 1);
    let (_, last_first) = lay_out(ui, chain, &entries, 0, area);
    first = first.min(last_first);
    // A device picked some other way (< DEVICE, DEVICE >, the mixer) is brought into view.
    let picked_now = selected.iter().find(|(t, _)| *t == track).map(|(_, at)| at.clone());
    let was = ctx.data(|d| d.get_temp::<Option<DeviceAt>>(shown_id(track))).flatten();
    if picked_now != was {
        if let Some(at) = &picked_now
            && let Some(index) = entries.iter().position(|d| d.at == *at)
        {
            let (tiles, _) = lay_out(ui, chain, &entries, first, area);
            let seen = index >= first && tiles.get(index - first).is_some_and(|t| t.rect.right() <= area.right());
            if !seen {
                first = index.min(last_first);
            }
        }
        ctx.data_mut(|d| d.insert_temp(shown_id(track), picked_now.clone()));
    }
    let (tiles, _) = lay_out(ui, chain, &entries, first, area);

    // The finger: where it went down, and what it does once it went far enough.
    let (pressed, down, released, pos, delta) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.pointer.interact_pos(),
            i.pointer.delta(),
        )
    });
    let layer = pos.and_then(|p| ctx.layer_id_at(p));
    let ours = layer.is_none_or(|l| l == ui.layer_id());
    let mut finger = ctx.data(|d| d.get_temp::<Option<Finger>>(finger_id(track))).flatten();
    if pressed && let Some(at) = pos.filter(|p| area.contains(*p) && ours) {
        let tile = tiles.iter().position(|t| t.rect.contains(at));
        let knob = tile.and_then(|i| {
            let t = &tiles[i];
            if t.folded {
                return None;
            }
            let group = t.device.group.as_ref();
            let count = group.map_or_else(|| tile_parameters(t.device).len(), |g| g.macros.len());
            let page = if group.is_some() { 0 } else { tile_page(&ctx, track, &t.device.at) };
            cells(body_of(t.rect, group.is_some())).iter().enumerate().position(|(slot, c)| {
                // A macro's knob is its cell over its MAP button.
                let c =
                    if group.is_some() { Rect::from_min_max(c.min, Pos2::new(c.max.x, c.max.y - 52.0)) } else { *c };
                c.contains(at) && page * PER_PAGE + slot < count
            })
        });
        let travel = knob_travel(&ctx, &tiles, tile, knob, track);
        finger = Some(Finger { start: at, tile: tile.map(|i| i + first), knob, gesture: Gesture::Undecided, travel });
    }
    if let (Some(f), Some(at)) = (finger.as_mut(), pos)
        && (down || released)
        && f.gesture == Gesture::Undecided
    {
        f.gesture = decide(at - f.start, f.knob.is_some());
    }
    // A knob turned by the finger.
    if let Some(f) = finger.as_mut()
        && f.gesture == Gesture::Knob
        && down
        && let (Some(tile), Some(slot)) = (f.tile, f.knob)
        && let Some(t) = tiles.get(tile.wrapping_sub(first))
    {
        let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
        let next = (f.travel - f64::from(delta.y / KNOB_TRAVEL) * fine).clamp(0.0, 1.0);
        if next != f.travel {
            f.travel = next;
            turn(&ctx, track, t.device, slot, next, actions);
        }
    }
    // A swipe, done when the finger lifts.
    if released && let Some(f) = finger.take() {
        if f.gesture == Gesture::Swipe
            && let Some(at) = pos
        {
            let toward = if at.x < f.start.x { 1 } else { -1 };
            let tile = f.tile.and_then(|i| entries.get(i)).filter(|d| d.group.is_none());
            let paging = tile.map(|d| (tile_page(&ctx, track, &d.at), pages(tile_parameters(d).len())));
            let (page, next) = swiped(toward, paging, first, last_first);
            match (page, tile) {
                (Some(page), Some(device)) => {
                    ctx.data_mut(|d| d.insert_temp(page_id(track, &device.at), page));
                }
                _ => first = next,
            }
        } else if f.gesture == Gesture::Undecided
            && let Some(device) = f.tile.and_then(|i| entries.get(i))
        {
            // A tap on a tile picks its device.
            picked.clicked = Some((track, device.at.clone()));
        }
    }
    if pressed
        && let Some(f) = &finger
        && let Some(device) = f.tile.and_then(|i| entries.get(i))
    {
        picked.pressed = Some((track, device.at.clone()));
    }
    ctx.data_mut(|d| {
        d.insert_temp(finger_id(track), finger.clone());
        d.insert_temp(first_id(track), first);
    });

    let painter = ui.painter_at(area);
    for tile in &tiles {
        if tile.rect.left() >= area.right() {
            break;
        }
        let lit = selected.iter().any(|(t, at)| *t == track && *at == tile.device.at);
        if tile.folded {
            if tiles::folded_bar(ui, &painter, tile.rect, track, tile.device, lit) {
                picked.clicked = Some((track, tile.device.at.clone()));
            }
            continue;
        }
        let turning =
            finger.as_ref().filter(|f| f.gesture == Gesture::Knob && f.tile == Some(index_of(&entries, tile.device)));
        draw_tile(ui, &painter, tile, track, lit, &learn, turning.and_then(|f| f.knob.map(|k| (k, f.travel))), actions);
        tiles::inside_group_mark(&painter, tile.rect, &tile.device.at);
    }
    // Where in the chain the page is: a dot for each tile, lit for those shown, and the count.
    let shown = tiles.iter().filter(|t| t.rect.right() <= area.right() + 0.5).count().max(1);
    let foot = Rect::from_min_max(Pos2::new(area.left(), area.bottom() - FOOT), area.max);
    let words = format!("DEVICES {}-{} / {}", first + 1, (first + shown).min(entries.len()), entries.len());
    dots(&painter, foot, entries.len(), first..first + shown, &words);
    let place = ui.interact(foot, Id::unique(("tablet-tiles-foot", track.0)), Sense::hover());
    place.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
    picked
}

fn index_of(entries: &[&DeviceBox], device: &DeviceBox) -> usize {
    entries.iter().position(|d| d.at == device.at).unwrap_or(usize::MAX)
}

/// The travel of the knob a finger went down on, where it is now.
fn knob_travel(
    ctx: &egui::Context,
    tiles: &[Tile<'_>],
    tile: Option<usize>,
    knob: Option<usize>,
    track: TrackId,
) -> f64 {
    let (Some(tile), Some(slot)) = (tile, knob) else { return 0.0 };
    let Some(t) = tiles.get(tile) else { return 0.0 };
    if let Some(group) = &t.device.group {
        return group.macros.get(slot).map_or(0.0, |m| m.value);
    }
    let page = tile_page(ctx, track, &t.device.at);
    tile_parameters(t.device).get(page * PER_PAGE + slot).map_or(0.0, |p| travel_of(p, p.value))
}

/// Sends knob `slot` of the device's tile to `travel`: a macro of a group, or a parameter of the
/// tile's page. A parameter a macro maps follows its macro and sends nothing.
fn turn(ctx: &egui::Context, track: TrackId, device: &DeviceBox, slot: usize, travel: f64, actions: &mut Vec<Action>) {
    let at = device.at.value();
    let (param, value) = if device.group.is_some() {
        (format!("macro.{}", slot + 1), travel)
    } else {
        let page = tile_page(ctx, track, &device.at);
        let Some(p) = tile_parameters(device).get(page * PER_PAGE + slot).copied() else { return };
        if device.macros.mapping(&p.id).is_some() {
            return;
        }
        (p.id.clone(), value_at(p, travel))
    };
    let gesture = crate::interaction::commands::gesture(format_args!("tile:{}:{at}:{param}", track.0));
    actions.push(Action::new(
        "device.setParam",
        json!({ "track": track.0, "device": at, "param": param, "value": value, "gesture": gesture }),
    ));
}

/// A button on a tile: `label`, named `name` for readers and tests, its id salted by `salt`.
fn tile_button(
    ui: &Ui,
    rect: Rect,
    label: &str,
    name: &str,
    salt: impl std::hash::Hash + std::fmt::Debug,
    on: bool,
) -> egui::Response {
    let id = Id::unique(("tablet-tile-button", name, salt));
    let response = widgets::button_area(ui, rect, id, name);
    let style = el::BUTTON.attribute("kind", "tablet").attr(Checked, on).response(&response).enter();
    let ink = widgets::hover_face(ui, ui.painter(), rect, &style, &response, on, 4.0);
    let words = rect.shrink2(Vec2::new(6.0, 0.0));
    widgets::text_in(ui.painter(), words, Align2::CENTER_CENTER, label, fitted_font(ui, label, words.width()), ink);
    response
}

/// A row of `count` dots in `rect`, those in `lit` filled, with `words` after them.
fn dots(painter: &egui::Painter, rect: Rect, count: usize, lit: std::ops::Range<usize>, words: &str) {
    let ink = el::LABEL.enter().color();
    let dim = detail_view::hint_ink();
    let step = 16.0_f32;
    let text_width = 9.0 * words.len() as f32;
    // More pages than fit the row: the words alone ("3/37") say where it is.
    let room = ((rect.width() - text_width - 8.0) / step).floor().max(0.0) as usize;
    let shown = if count > room { 0 } else { count };
    let width = step * shown as f32 + text_width;
    let mut x = rect.center().x - width / 2.0 + step / 2.0;
    for i in 0..shown {
        let center = Pos2::new(x, rect.center().y);
        if lit.contains(&i) {
            painter.circle_filled(center, 5.0, ink);
        } else {
            painter.circle_stroke(center, 4.5, egui::Stroke::new(1.5, dim));
        }
        x += step;
    }
    let text = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(rect.right(), rect.bottom()));
    widgets::text_in(painter, text, Align2::LEFT_CENTER, words, font(), ink);
}

/// One device's (or group's) tile.
#[allow(clippy::too_many_arguments)]
fn draw_tile(
    ui: &mut Ui,
    painter: &egui::Painter,
    tile: &Tile<'_>,
    track: TrackId,
    lit: bool,
    learn: &Learn,
    turning: Option<(usize, f64)>,
    actions: &mut Vec<Action>,
) {
    let device = tile.device;
    let rect = tile.rect;
    let frame = el::DEVICE
        .id(&format!("device-{}", device.theme_id))
        .attribute("kind", "tile")
        .attr(el::Selected, lit)
        .attr(el::Muted, !device.enabled)
        .enter();
    let content = frame.paint(painter, rect).content;
    let ink = frame.color();
    let name_tag = device.at.value().to_string();
    // The header: the on switch, the name, and for a plug-in CONFIGURE and EDITOR.
    let header = Rect::from_min_size(content.min, Vec2::new(content.width(), HEADER - 8.0));
    let power = Rect::from_min_size(header.min + Vec2::new(2.0, 4.0), Vec2::splat(header.height() - 8.0));
    let switch = ui.interact(power, Id::unique(("tile-power", track.0, &device.at)), Sense::click());
    switch
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Turn {} on or off", device.name)));
    detail_view::device_switch(painter, power, &switch, device.enabled, (ink, detail_view::hint_ink()));
    if switch.clicked() {
        actions.push(Action::new(
            "device.setEnabled",
            json!({ "track": track.0, "device": device.at.value(), "enabled": !device.enabled }),
        ));
    }
    let mut right = header.right();
    // A group's branches go to the right of its header when they fit there, so its macros get
    // the tile's whole height; else they take a row at its foot.
    let branches_up = device.group.as_ref().is_some_and(|g| {
        let want = BRANCH_W * g.branches.len().max(1) as f32;
        want <= header.width() * 0.6
    });
    if let (Some(group), true) = (device.group.as_ref(), branches_up) {
        let want = BRANCH_W * group.branches.len().max(1) as f32;
        let row =
            Rect::from_min_max(Pos2::new(right - want, header.top() + 4.0), Pos2::new(right, header.bottom() - 4.0));
        branch_buttons(ui, row, track, device, group);
        right = row.left() - 6.0;
    }
    if device.plugin.is_some() {
        let configuring = learn.configures(track, &device.at.0);
        for (word, on) in [("EDITOR", false), ("CONFIGURE", configuring)] {
            let w = super::tablet::width_for(ui, word);
            let r =
                Rect::from_min_max(Pos2::new(right - w, header.top() + 4.0), Pos2::new(right, header.bottom() - 4.0));
            right = r.left() - 6.0;
            let name = format!("{} {}", if word == "EDITOR" { "Editor" } else { "Configure" }, device.name);
            if tile_button(ui, r, word, &name, &name_tag, on).clicked() {
                let (id, params) = if word == "EDITOR" {
                    ("device.openEditor", json!({ "track": track.0, "device": device.at.value() }))
                } else {
                    ("device.configure", json!({ "track": track.0, "device": device.at.value() }))
                };
                actions.push(Action::new(id, params));
            }
        }
    }
    let name_rect = Rect::from_min_max(Pos2::new(power.right() + 8.0, header.top()), Pos2::new(right, header.bottom()));
    widgets::text_in(painter, name_rect, Align2::LEFT_CENTER, &device.name.to_uppercase(), font(), ink);
    // A long press (or a right click) on the name: the device's menu, as the device panel has it
    // (group, fold, remove, presets, and for a plug-in Configure).
    let named = ui.interact(name_rect, Id::unique(("tile-name", track.0, &device.at)), Sense::click());
    named.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Device {}", device.name)));
    egui::Popup::context_menu(&named).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        crate::interaction::menus::device_menu(
            ui,
            track,
            &device.at,
            device.group.as_ref().map(|g| g.branches.len()),
            device.is_builtin,
            &device.name,
            device.sidechain.as_ref(),
            actions,
        );
        if device.plugin.is_some() {
            let shown = device.macros.shown.as_ref().is_some_and(|s| !s.is_empty());
            crate::kit::menu::separator(ui);
            if crate::kit::menu::entry(ui, "Show every parameter", None, shown).clicked() {
                actions.push(Action::new(
                    "device.setShownParams",
                    json!({ "track": track.0, "device": device.at.value(), "ids": [] }),
                ));
                ui.close();
            }
        }
    });

    let group = device.group.as_ref();
    let body = body_of(rect, group.is_some() && !branches_up);
    let dots_rect = Rect::from_min_max(
        Pos2::new(content.left(), rect.bottom() - DOTS),
        Pos2::new(content.right(), rect.bottom() - 2.0),
    );
    match group {
        Some(group) => {
            group_body(ui, painter, body, track, device, group, learn, turning, actions);
            if !branches_up {
                let row = Rect::from_min_max(
                    Pos2::new(rect.left() + 10.0, body.bottom() + 6.0),
                    Pos2::new(rect.right() - 10.0, rect.bottom() - DOTS - 4.0),
                );
                branch_buttons(ui, row, track, device, group);
            }
            dots(painter, dots_rect, 1, 0..1, "MACROS");
        }
        None => {
            let parameters = tile_parameters(device);
            let count = pages(parameters.len());
            let page = tile_page(ui.ctx(), track, &device.at).min(count - 1);
            if parameters.is_empty() {
                let line = device.plugin.as_ref().map_or("No parameters", |p| p.line.as_str());
                let line = if device.plugin.is_some() && device.graph.is_none() {
                    format!("{line}: its parameters show while it runs")
                } else {
                    line.to_owned()
                };
                widgets::text_in(painter, body, Align2::CENTER_CENTER, &line, font(), detail_view::hint_ink());
            }
            for (slot, cell) in cells(body).into_iter().enumerate() {
                let Some(p) = parameters.get(page * PER_PAGE + slot) else { break };
                let shown = match turning {
                    Some((knob, travel)) if knob == slot => travel,
                    _ => travel_of(p, p.value),
                };
                parameter_knob(ui, painter, cell, track, device, p, shown, actions);
            }
            dots(painter, dots_rect, count, page..page + 1, &format!("{}/{}", page + 1, count));
        }
    }
}

/// A parameter's knob in `cell`: its name over it and its value under it; a switch is a button.
/// A long press (a right-click) opens its menu.
#[allow(clippy::too_many_arguments)]
fn parameter_knob(
    ui: &Ui,
    painter: &egui::Painter,
    cell: Rect,
    track: TrackId,
    device: &DeviceBox,
    p: &GraphParameter,
    travel: f64,
    actions: &mut Vec<Action>,
) {
    let id = Id::unique(("tile-knob", track.0, &device.at, &p.id));
    let response = ui.interact(cell.shrink(4.0), id, Sense::click());
    let value = value_at(p, travel);
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &p.name);
        info.value = Some(travel);
        info
    });
    let label = el::LABEL.enter();
    let name_rect = Rect::from_min_size(cell.min + Vec2::new(4.0, 2.0), Vec2::new(cell.width() - 8.0, 26.0));
    let value_rect = Rect::from_min_max(
        Pos2::new(cell.left() + 4.0, cell.bottom() - 28.0),
        Pos2::new(cell.right() - 4.0, cell.bottom() - 2.0),
    );
    widgets::text_in(painter, name_rect, Align2::CENTER_CENTER, &p.name.to_uppercase(), font(), label.color());
    let room =
        Rect::from_min_max(Pos2::new(cell.left(), name_rect.bottom()), Pos2::new(cell.right(), value_rect.top()));
    let size = (room.height() - 4.0).min(cell.width() - 16.0).max(24.0);
    if switch_like(p) {
        let on = p.value > p.min;
        let r = Rect::from_center_size(room.center(), Vec2::new(cell.width() - 24.0, (size * 0.5).max(44.0)));
        let style = el::BUTTON.attribute("kind", "tablet").attr(Checked, on).response(&response).enter();
        widgets::hover_face(ui, painter, r, &style, &response, on, 4.0);
        if response.clicked() && device.macros.mapping(&p.id).is_none() {
            actions.push(Action::new(
                "device.setParam",
                json!({ "track": track.0, "device": device.at.value(), "param": p.id, "value": if on { p.min } else { p.max } }),
            ));
        }
    } else {
        let _knob = el::KNOB.attribute("kind", "deck").enter();
        widgets::knob(painter, room.center(), size, travel as f32, egui::Color32::WHITE, Some(&response));
    }
    widgets::text_in(painter, value_rect, Align2::CENTER_CENTER, &tiles::value_text(p, value), font(), label.color());
    if device.macros.mapping(&p.id).is_some() {
        let mark = Rect::from_center_size(room.center(), Vec2::splat(size));
        macro_map::mark(painter, mark.expand(6.0), crate::detail::device_canvas::colors().accent);
    }
    // Its menu: on a long press of a finger, or a right-click.
    response.context_menu(|ui| {
        if device.macros.any() {
            macro_map::menu_items(ui, track, &device.at, &device.macros, &p.id, actions);
        } else {
            ui.label("Put the device in a group to map it to a macro");
        }
    });
}

/// A group's tile body: its eight macros, each a knob as tall as its cell with a MAP button in
/// the open foot of its ring.
#[allow(clippy::too_many_arguments)]
fn group_body(
    ui: &Ui,
    painter: &egui::Painter,
    body: Rect,
    track: TrackId,
    device: &DeviceBox,
    group: &GroupBox,
    learn: &Learn,
    turning: Option<(usize, f64)>,
    actions: &mut Vec<Action>,
) {
    let label = el::LABEL.enter();
    for (slot, cell) in cells(body).into_iter().enumerate() {
        let Some(m) = group.macros.get(slot) else { break };
        let number = slot + 1;
        let travel = match turning {
            Some((knob, travel)) if knob == slot => travel,
            _ => m.value,
        };
        // The knob takes the cell's whole height under one line of words (its name left, its
        // value right); MAP sits in the gap at the foot of the knob's ring, so even the short cells
        // of a page with the deck and its rows (as on eitr-x) get a big knob.
        let name_h = if cell.height() < 190.0 { 24.0 } else { 28.0 };
        let id = Id::unique(("tile-macro", track.0, &device.at, slot));
        let response = ui.interact(cell.shrink(4.0), id, Sense::click());
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::Slider, true, &m.name);
            info.value = Some(travel);
            info
        });
        // Its value, and how many parameters it maps once it maps some.
        let value = match m.mappings {
            0 => format!("{:.0}%", travel * 100.0),
            n => format!("{:.0}% · {n}", travel * 100.0),
        };
        let name = m.name.to_uppercase();
        let wide = |text: &str| painter.layout_no_wrap(text.to_owned(), font(), label.color()).size().x;
        let line = Rect::from_min_size(cell.min + Vec2::new(8.0, 2.0), Vec2::new(cell.width() - 16.0, name_h));
        // Name left and value right on one line where both fit (a narrow cell, as on eitr-x, gives
        // each a line of its own, centered, so the name is never cut).
        let words = if wide(&name) + wide(&value) + 12.0 <= line.width() {
            widgets::text_in(painter, line, Align2::LEFT_CENTER, &name, font(), label.color());
            widgets::text_in(painter, line, Align2::RIGHT_CENTER, &value, font(), label.color());
            line
        } else {
            let below = line.translate(Vec2::new(0.0, name_h));
            widgets::text_in(painter, line, Align2::CENTER_CENTER, &name, font(), label.color());
            widgets::text_in(painter, below, Align2::CENTER_CENTER, &value, font(), label.color());
            line.union(below)
        };
        let room =
            Rect::from_min_max(Pos2::new(cell.left(), words.bottom()), Pos2::new(cell.right(), cell.bottom() - 4.0));
        let size = room.height().min(cell.width() - 8.0).max(16.0);
        let center = Pos2::new(room.center().x, room.bottom() - size * 0.5);
        let _knob = el::KNOB.attribute("kind", "deck").enter();
        let ink = if m.mappings > 0 { egui::Color32::WHITE } else { detail_view::hint_ink() };
        widgets::knob(painter, center, size, travel as f32, ink, Some(&response));
        drop(_knob);
        // MAP: in the ring's open foot (the ring spans 270 degrees), wide enough for a finger.
        let learning = learn.learns(track, &device.at.0, number);
        let map_w = (size * 0.62).clamp(64.0, cell.width() - 16.0);
        let map_h = (size * 0.24).clamp(30.0, 44.0);
        let map_rect =
            Rect::from_center_size(Pos2::new(center.x, room.bottom() - map_h * 0.5), Vec2::new(map_w, map_h));
        let name = format!("MAP Macro {number} of {}", device.name);
        if tile_button(ui, map_rect, "MAP", &name, (&device.at, track.0), learning).clicked() {
            actions.push(Action::new(
                "macro.learn",
                json!({ "track": track.0, "device": device.at.value(), "macro": number }),
            ));
        }
    }
}

/// A group's branches as buttons along `row`: a tap shows one's devices after the group.
fn branch_buttons(ui: &Ui, row: Rect, track: TrackId, device: &DeviceBox, group: &GroupBox) {
    let shown = tiles::shown_branch(ui, track, &device.at, group.branches.len());
    let count = group.branches.len().max(1);
    let w = (row.width() / count as f32).min(200.0);
    for (index, branch) in group.branches.iter().enumerate() {
        let r =
            Rect::from_min_size(Pos2::new(row.left() + w * index as f32, row.top()), Vec2::new(w - 6.0, row.height()));
        let name = format!("Branch {} of {}", branch.name, device.name);
        if tile_button(ui, r, &branch.name.to_uppercase(), &name, (&device.at, track.0, index), index == shown)
            .clicked()
        {
            ui.data_mut(|d| d.insert_temp(Id::unique(("group-branch", track.0, &device.at)), index));
        }
    }
}

#[cfg(test)]
#[path = "tablet_devices_tests.rs"]
mod tests;
