// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A dialog: one `dialog` element for all of them, told apart by its `name` attribute
//! (`dialog[name="export"]`, `dialog[name="color-picker"]`), so a theme styles every dialog with
//! one rule and one dialog with one more. Its box is the sheet's: the background, border, corners,
//! shadow and blur, and its `padding`, which is the room between its edge and what it holds. Its
//! title row (`dialog-title`) runs along its top inside the border, outside the padding; its
//! buttons stand in a `dialog-actions` row along the bottom of what it holds, laid out by the
//! sheet (`justify-content`, `gap`).

use egui::{Align2, Key, Painter, Pos2, Rect, Ui, Vec2};

use super::element::{DIALOG, DIALOG_ACTIONS, DIALOG_TITLE, Entered};
use super::native_css::row::{self, Bar, Item};
use super::{theme, widgets};

/// How tall a dialog's title row is.
pub const TITLE: f32 = theme::ROW;
/// How tall a dialog's buttons are.
pub const BUTTON_HEIGHT: f32 = 18.0;
/// How wide a dialog's button is unless its words need more.
pub const BUTTON_WIDTH: f32 = 96.0;

/// Enter the dialog called `name`: `dialog[name="…"]`.
fn tablet_id() -> egui::Id {
    egui::Id::unique("dialog-tablet")
}

/// Whether the dialogs are drawn for tablet mode: their last button, the one that answers, is
/// lit (`button[kind="dialog"][checked]`), and every button is `button[kind="dialog"]`.
pub fn set_tablet(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(tablet_id(), on));
}

fn tablet(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(tablet_id())).unwrap_or(false)
}

/// How much bigger tablet mode draws the dialogs than the mouse interface.
pub const TABLET_ZOOM: f32 = 2.2;

/// In tablet mode, the zoom of a dialog drawn on a layer of its own ([`zoom_layer`]); `None` in
/// the mouse interface.
pub fn tablet_zoom(ctx: &egui::Context) -> Option<f32> {
    tablet(ctx).then_some(TABLET_ZOOM)
}

/// The window's room as a dialog on a layer of its own lays itself out in it: the whole window,
/// or in tablet mode the part of it that [`zoom_layer`] blows up to the whole window.
pub fn room(ctx: &egui::Context) -> egui::Rect {
    let window = ctx.content_rect();
    match tablet_zoom(ctx) {
        Some(zoom) => egui::Rect::from_min_size(window.min, window.size() / zoom),
        None => window,
    }
}

/// In tablet mode, draws the dialog on `layer` [`TABLET_ZOOM`] times its size over the window
/// (it was laid out in [`room`]); in the mouse interface as it is.
pub fn zoom_layer(ctx: &egui::Context, layer: egui::LayerId) {
    let window = ctx.content_rect();
    let transform = match tablet_zoom(ctx) {
        Some(zoom) => egui::emath::TSTransform::new(window.min.to_vec2() * (1.0 - zoom), zoom),
        None => egui::emath::TSTransform::IDENTITY,
    };
    ctx.set_transform_layer(layer, transform);
}

fn boxes_id() -> egui::Id {
    egui::Id::unique("dialog-boxes")
}

/// Keeps where the dialog on `layer` painted its box (in the layer's own points), for
/// [`box_on`].
fn remember_box(ctx: &egui::Context, layer: egui::LayerId, outer: Rect) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<std::collections::HashMap<egui::LayerId, Rect>>(boxes_id()).insert(layer, outer);
    });
}

/// Where the dialog on `layer` painted its box last, in the layer's own points: tablet mode
/// moves the box, not its whole layer (the veil over the window), above the keyboard on the
/// screen.
pub fn box_on(ctx: &egui::Context, layer: egui::LayerId) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<std::collections::HashMap<egui::LayerId, Rect>>(boxes_id()))
        .and_then(|boxes| boxes.get(&layer).copied())
}

pub fn enter(name: &str) -> Entered {
    DIALOG.attribute("name", name).enter()
}

/// How big the dialog's box is for contents `content` big: its border and padding around them,
/// and its title row over them when it has one; no bigger than `area` less a margin.
pub fn size(dialog: &Entered, area: Rect, content: Vec2, titled: bool) -> Vec2 {
    let title = if titled { TITLE } else { 0.0 };
    super::floating::dialog_size(dialog, area, content + Vec2::new(0.0, title))
}

/// What a dialog's box is made of, once it is painted.
pub struct Painted {
    /// The whole box, its border included.
    pub outer: Rect,
    /// The title row, along the top inside the border: empty when the dialog has none.
    pub title: Rect,
    /// Where what the dialog holds goes: inside the border and the padding, under the title row.
    pub content: Rect,
}

/// Paints `dialog`'s box in `outer`: the window blurred under it (unless its `backdrop-filter` is
/// `none`), its background, and its border, then its title row when it has `title`.
/// The title row's element stays entered in what is returned for a Close button on it.
pub fn paint(painter: &Painter, dialog: &Entered, outer: Rect, title: Option<&str>) -> (Painted, Option<Entered>) {
    remember_box(painter.ctx(), painter.layer_id(), outer);
    let inside = super::floating::dialog(painter, dialog, outer);
    let Some(title) = title else {
        return (Painted { outer, title: Rect::from_min_size(inside.min, Vec2::ZERO), content: inside }, None);
    };
    // The row spans the box inside its border, whatever the padding.
    let [top, right, _, left] =
        dialog.style().filter(|style| style.authored.border_width).map_or([0.0; 4], |style| style.border_sides);
    let row = Rect::from_min_size(
        Pos2::new(outer.left() + left, outer.top() + top),
        Vec2::new(outer.width() - left - right, TITLE),
    );
    let entered = title_row(painter, row, title);
    let content = Rect::from_min_max(Pos2::new(inside.left(), inside.top() + TITLE), inside.max);
    (Painted { outer, title: row, content }, Some(entered))
}

/// A dialog's title row in `row`, `dialog-title`: its fill and its words, `label[kind="title"]`.
/// The element stays entered for what its caller puts on the row (a Close button).
pub fn title_row(painter: &Painter, row: Rect, title: &str) -> Entered {
    let entered = DIALOG_TITLE.enter();
    painter.rect_filled(row, 0.0, entered.background());
    widgets::text_in(
        painter,
        row.shrink2(Vec2::new(theme::PAD, 0.0)),
        Align2::LEFT_CENTER,
        title,
        theme::ui_font(theme::TEXT),
        super::element::title_ink(),
    );
    entered
}

/// How wide the Close button at the right of a dialog's title row is.
const CLOSE_WIDTH: f32 = 52.0;

/// The Close button at the right of a dialog's title row `bar` ([`Painted::title`]), a push
/// button ([`widgets::push_face`]) answering to `id`, named "Close `title`". Drawn while the title row's element from
/// [`paint`] is still entered, so the theme styles it as part of that row. A click closes.
pub fn close_button(ui: &Ui, painter: &Painter, bar: Rect, id: egui::Id, title: &str) -> egui::Response {
    let rect =
        Rect::from_min_size(Pos2::new(bar.right() - CLOSE_WIDTH, bar.top()), Vec2::new(CLOSE_WIDTH, bar.height()));
    let response = widgets::button_area(ui, rect, id, format!("Close {title}"));
    widgets::push_face(ui, painter, rect, &response, ("Close", widgets::Push::Plain), None);
    response
}

/// One button of a dialog's [`actions`].
#[derive(Clone, Copy, Debug)]
pub struct Action<'a> {
    /// The words on it.
    pub text: &'a str,
    /// What it is named for readers and tests, and says when the pointer rests on it.
    pub label: &'a str,
    /// How wide it is: [`BUTTON_WIDTH`] unless [`Action::wide`] gave it another.
    pub width: f32,
    /// A `flexible-space` instead of a button: the room the buttons leave, which puts the ones
    /// after it at the other end of the row.
    pub space: bool,
}

impl<'a> Action<'a> {
    /// A button with `text` on it, named `label`, [`BUTTON_WIDTH`] wide.
    pub fn new(text: &'a str, label: &'a str) -> Self {
        Self { text, label, width: BUTTON_WIDTH, space: false }
    }

    /// The room the buttons leave, between those before it and those after it.
    pub fn space() -> Self {
        Self { text: "", label: "", width: 0.0, space: true }
    }

    /// The button `width` wide.
    pub fn wide(self, width: f32) -> Self {
        Self { width, ..self }
    }
}

/// The dialog's buttons in a `dialog-actions` row along the bottom of `content`, the dialog's
/// content box, in the order given: the sheet places them (`justify-content`, `gap`; the
/// user-agent sheet's put them at the right, 8 points apart). The index of the one clicked; a
/// [`Action::space`] is never clicked. Where the sheet cannot lay the row out (a box with no room,
/// a sheet that fails), the buttons stand at its right, [`FALLBACK_GAP`] apart, so a dialog never
/// loses the only buttons that answer it; a sheet that hides the row (`display: none`) is obeyed.
pub fn actions(ui: &Ui, painter: &Painter, content: Rect, actions: &[Action<'_>]) -> Option<usize> {
    let height = BUTTON_HEIGHT;
    let bar = Rect::from_min_max(Pos2::new(content.left(), content.bottom() - height), content.max);
    let element = DIALOG_ACTIONS.enter();
    let items: Vec<Item> = actions
        .iter()
        .map(|action| {
            if action.space {
                Item::new("flexible-space")
            } else {
                Item::new("button").width(action.width).height(height)
            }
        })
        .collect();
    let laid = row::row(&Bar::of(&element, bar.size()), &items);
    let fallback = if laid.is_none() { at_the_end(bar, actions) } else { Vec::new() };
    let mut clicked = None;
    // In tablet mode the D-pad (the arrows) moves the lit button and Enter (A) presses it.
    let keyed = if tablet(ui.ctx()) { key_focus(ui, actions) } else { None };
    if let Some((focus, true)) = keyed {
        clicked = Some(focus);
    }
    for (index, action) in actions.iter().enumerate() {
        let place = match &laid {
            Some(laid) => laid.at(index, bar.min),
            None => fallback.get(index).copied().flatten(),
        };
        let Some(rect) = place.filter(|_| !action.space) else { continue };
        let pressed = if tablet(ui.ctx()) {
            // In tablet mode the button that answers (the last) is the lit one.
            let lit = keyed.map_or_else(|| actions.iter().rposition(|a| !a.space) == Some(index), |(f, _)| f == index);
            tablet_button(ui, painter, rect, action, lit)
        } else {
            widgets::button(ui, painter, rect, action.text, action.label)
        };
        if pressed && clicked.is_none() {
            clicked = Some(index);
        }
    }
    clicked
}

/// In tablet mode, the button of a dialog's row the keys are on, and whether Enter pressed it
/// this frame. It starts on the last (the one that answers); Left and Right move it along the
/// buttons. Enter on the last is left to the dialog, which answers Enter itself; on another it
/// is taken here, so the dialog does not answer it as well.
fn key_focus(ui: &Ui, actions: &[Action<'_>]) -> Option<(usize, bool)> {
    let buttons: Vec<usize> = actions.iter().enumerate().filter(|(_, a)| !a.space).map(|(i, _)| i).collect();
    let last = *buttons.last()?;
    let labels: Vec<&str> = actions.iter().map(|a| a.label).collect();
    let id = egui::Id::unique(("dialog-key-focus", labels.join("|")));
    let frame = ui.ctx().cumulative_pass_nr();
    // A dialog shown again starts on its last button.
    let kept = ui.ctx().data(|d| d.get_temp::<(usize, u64)>(id)).filter(|(_, seen)| *seen + 1 >= frame);
    let mut focus = kept.map_or(last, |(f, _)| f);
    let (left, right) = ui.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight)));
    let at = buttons.iter().position(|b| *b == focus).unwrap_or(buttons.len() - 1);
    if left {
        focus = buttons[at.saturating_sub(1)];
    } else if right {
        focus = buttons[(at + 1).min(buttons.len() - 1)];
    }
    let mut pressed = false;
    if focus != last {
        ui.ctx().input_mut(|i| {
            let before = i.events.len();
            i.events.retain(|e| !matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, .. }));
            pressed = i.events.len() != before;
        });
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, (focus, frame)));
    Some((focus, pressed))
}

/// How far apart [`actions`] puts the buttons where the sheet lays out none: the user-agent
/// sheet's `gap`.
const FALLBACK_GAP: f32 = 8.0;

/// Where [`actions`] puts the buttons without the sheet: in their order at the right of `bar`,
/// [`FALLBACK_GAP`] apart; nowhere for a space, or in a box that is not finite.
fn at_the_end(bar: Rect, actions: &[Action<'_>]) -> Vec<Option<Rect>> {
    if !bar.is_finite() {
        return vec![None; actions.len()];
    }
    let buttons = actions.iter().filter(|action| !action.space);
    let width = buttons.clone().map(|action| action.width.max(0.0)).sum::<f32>()
        + FALLBACK_GAP * buttons.count().saturating_sub(1) as f32;
    let mut x = bar.right() - width;
    actions
        .iter()
        .map(|action| {
            if action.space {
                return None;
            }
            let rect = Rect::from_min_size(Pos2::new(x, bar.top()), Vec2::new(action.width.max(0.0), bar.height()));
            x = rect.right() + FALLBACK_GAP;
            Some(rect)
        })
        .collect()
}

#[cfg(test)]
#[path = "dialog_tests.rs"]
mod tests;

/// A dialog's button in tablet mode: `button[kind="dialog"]`, `[checked]` on the one that
/// answers. Whether it was clicked.
fn tablet_button(ui: &Ui, painter: &Painter, rect: Rect, action: &Action<'_>, lit: bool) -> bool {
    let id = egui::Id::unique(("dialog-button", action.label));
    let response = widgets::button_area(ui, rect, id, action.label);
    let style = super::element::BUTTON
        .attribute("kind", "dialog")
        .attr(super::element::Checked, lit)
        .response(&response)
        .enter();
    let ink = widgets::hover_face(ui, painter, rect, &style, &response, lit, 4.0);
    widgets::text_in(painter, rect, Align2::CENTER_CENTER, action.text, theme::ui_font(theme::TEXT), ink);
    response.clicked()
}
