// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's sheets over the page (`docs/spec/tablet-mode.md` › Menus): the menu grid, a
//! tile for each menu of the menu bar and the items of the one that is open, and the project
//! sheet, the File menu's items and the open projects. Each item runs through
//! [`App::run_menu_item`], as the menu bar's do.

use super::menus::{Entry, Menu};
use super::tablet::{Row, Sheet, button, button_named, font, width_for};
use super::*;
use crate::kit::element::{self as el, Checked, Selected};

/// A tile's size in the menu grid.
const TILE: Vec2 = Vec2::new(220.0, 96.0);
/// A row of a menu's items.
const ITEM: f32 = 44.0;

/// A row of a menu's items: the item's id (none for a submenu's name), its words, whether it can
/// be run, and how far it is indented.
pub(super) type ItemRow = (Option<String>, String, bool, usize);

/// The items of `entries` as rows to show: an item's id, its words and whether it can be run, a
/// submenu's items after its name, indented by one.
pub(super) fn item_rows(entries: &[Entry], depth: usize, rows: &mut Vec<ItemRow>) {
    for entry in entries {
        match entry {
            Entry::Item(item) => rows.push((Some(item.id.clone()), item.label.clone(), item.enabled, depth)),
            Entry::Separator => {}
            Entry::Submenu { label, enabled, entries } => {
                rows.push((None, label.clone(), *enabled, depth));
                if depth < 3 {
                    item_rows(entries, depth + 1, rows);
                }
            }
        }
    }
}

/// A button's words for a menu item: its label in capitals, without the dots that say a dialog
/// follows.
pub(super) fn button_words(label: &str) -> String {
    label.trim_end_matches('…').trim_end_matches("...").trim().to_uppercase()
}

impl App {
    /// The sheet that is open, over the page.
    pub(super) fn tablet_sheets(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        if !self.tablet_shows() || self.tablet.sheet == Sheet::None || !self.tablet.page_rect.is_positive() {
            return;
        }
        let rect = self.tablet.page_rect;
        let ctx = ui.ctx().clone();
        let id = Id::unique("tablet-sheet");
        let sheet = self.tablet.sheet;
        crate::kit::floating::area(&ctx, id, crate::kit::floating::Kind::Own)
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(&ctx, |ui| {
                ui.set_min_size(rect.size());
                ui.set_max_size(rect.size());
                // The sheet takes every touch over the page, so nothing under it is pressed.
                let _ = ui.interact(rect, id.with("under"), Sense::click_and_drag());
                let _tablet = el::TABLET.attribute("kind", self.tablet.page.id()).enter();
                match sheet {
                    Sheet::Menu(open) => self.menu_grid(ui, rect, open, actions),
                    Sheet::Project => self.project_sheet(ui, rect, actions),
                    Sheet::None => {}
                }
            });
    }

    fn menu_grid(&mut self, ui: &mut Ui, rect: Rect, open: Option<usize>, actions: &mut Vec<Action>) {
        let grid = el::MENU_GRID.enter();
        let inner = grid.paint(ui.painter(), rect).content.shrink(16.0);
        let menus: Vec<Menu> = self.menus();
        let mut row = Row::new(Rect::from_min_size(inner.min, Vec2::new(inner.width(), 44.0)));
        let title = el::LABEL.attribute("kind", "title").enter();
        widgets::text_in(ui.painter(), row.take(200.0), Align2::LEFT_CENTER, "MENU", font(), title.color());
        drop(title);
        if button(ui, row.take_right(width_for(ui, "CLOSE")), "CLOSE", "tablet", false).clicked() {
            self.tablet.sheet = Sheet::None;
        }
        if button(ui, row.take_right(width_for(ui, "TABLET MODE OFF")), "TABLET MODE OFF", "tablet", false).clicked() {
            self.settings.view.tablet.on = false;
            self.settings_changed = true;
            self.tablet.sheet = Sheet::None;
        }
        if button(ui, row.take_right(width_for(ui, "SETTINGS")), "SETTINGS", "tablet", false).clicked() {
            self.do_action("settings.open", actions);
            self.tablet.sheet = Sheet::None;
        }
        // The tiles: one for each menu of the menu bar.
        let tiles = Rect::from_min_max(Pos2::new(inner.left(), inner.top() + 56.0), inner.max);
        let per_row = ((tiles.width() + 12.0) / (TILE.x + 12.0)).floor().max(1.0) as usize;
        let rows = menus.len().div_ceil(per_row).max(1);
        for (index, menu) in menus.iter().enumerate() {
            let at = Pos2::new(
                tiles.left() + (index % per_row) as f32 * (TILE.x + 12.0),
                tiles.top() + (index / per_row) as f32 * (TILE.y + 12.0),
            );
            let tile = Rect::from_min_size(at, TILE);
            let name = format!("Menu {}", menu.title);
            let response = widgets::button_area(ui, tile, Id::unique(("menu-tile", index)), &name);
            let style = el::MENU_TILE.attr(Checked, open == Some(index)).response(&response).enter();
            let ink = widgets::hover_face(ui, ui.painter(), tile, &style, &response, open == Some(index), 8.0);
            widgets::text_in(
                ui.painter(),
                tile,
                Align2::CENTER_CENTER,
                &menu.title.to_uppercase(),
                theme::ui_font(18.0),
                ink,
            );
            if response.clicked() {
                self.tablet.sheet = Sheet::Menu(if open == Some(index) { None } else { Some(index) });
            }
        }
        // The open menu's items, under the tiles.
        let Some(menu) = open.and_then(|index| menus.get(index)) else { return };
        let mut items = Vec::new();
        item_rows(&menu.entries, 0, &mut items);
        let list_top = tiles.top() + rows as f32 * (TILE.y + 12.0) + 8.0;
        let columns = ((inner.width() + 12.0) / 420.0).floor().max(1.0) as usize;
        let per_column = ((inner.bottom() - list_top) / ITEM).floor().max(1.0) as usize;
        let width = (inner.width() - 12.0 * (columns as f32 - 1.0)) / columns as f32;
        for (index, (id, label, enabled, depth)) in items.iter().enumerate().take(columns * per_column) {
            let at = Pos2::new(
                inner.left() + (index / per_column) as f32 * (width + 12.0),
                list_top + (index % per_column) as f32 * ITEM,
            );
            let line = Rect::from_min_size(at, Vec2::new(width, ITEM - 4.0));
            let words = line.shrink2(Vec2::new(12.0 + 20.0 * *depth as f32, 0.0));
            match id {
                Some(id) => {
                    let response = ui
                        .add_enabled_ui(*enabled, |ui| {
                            widgets::button_area(ui, line, Id::unique(("menu-item", id.as_str())), label)
                        })
                        .inner;
                    let style = el::LIST_ROW.response(&response).enter();
                    let ink = widgets::hover_face(ui, ui.painter(), line, &style, &response, false, 4.0);
                    widgets::text_in(ui.painter(), words, Align2::LEFT_CENTER, label, font(), ink);
                    if response.clicked() {
                        let id = id.clone();
                        self.tablet.sheet = Sheet::None;
                        self.run_menu_item(&id, ui.ctx(), actions);
                    }
                }
                None => {
                    let style = el::LABEL.attribute("kind", "caption").enter();
                    widgets::text_in(
                        ui.painter(),
                        words,
                        Align2::LEFT_CENTER,
                        &label.to_uppercase(),
                        font(),
                        style.color(),
                    );
                }
            }
        }
    }

    fn project_sheet(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let sheet = el::PROJECT_SHEET.enter();
        let inner = sheet.paint(ui.painter(), rect).content.shrink(16.0);
        let menus = self.menus();
        let file = menus.iter().find(|m| m.title == "File");
        // Along the bottom: the File menu's items that run at once (new, open, save, export …).
        let buttons_rect = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - 56.0), inner.max);
        let mut row = Row::new(buttons_rect);
        let mut lists: Vec<(String, Vec<ItemRow>)> = Vec::new();
        if let Some(file) = file {
            for entry in &file.entries {
                match entry {
                    Entry::Item(item) => {
                        let words = button_words(&item.label);
                        let width = width_for(ui, &words);
                        if row.rest().width() < width {
                            continue;
                        }
                        let response = ui
                            .add_enabled_ui(item.enabled, |ui| {
                                button_named(
                                    ui,
                                    row.take(width),
                                    &words,
                                    &format!("Project {}", item.label),
                                    "tablet",
                                    false,
                                )
                            })
                            .inner;
                        if response.clicked() {
                            let id = item.id.clone();
                            self.tablet.sheet = Sheet::None;
                            self.run_menu_item(&id, ui.ctx(), actions);
                        }
                    }
                    Entry::Submenu { label, entries, .. } => {
                        let mut items = Vec::new();
                        item_rows(entries, 0, &mut items);
                        lists.push((label.clone(), items));
                    }
                    Entry::Separator => {}
                }
            }
        }
        if button(ui, row.take_right(width_for(ui, "CLOSE")), "CLOSE", "tablet", false).clicked() {
            self.tablet.sheet = Sheet::None;
        }
        // Above them, in columns: the open projects, the File menu's lists (the recent projects,
        // the templates) and the project's settings.
        let body = Rect::from_min_max(inner.min, Pos2::new(inner.right(), buttons_rect.top() - 12.0));
        let open: Vec<(String, bool, Option<ProjectId>)> = self
            .projects
            .ids()
            .into_iter()
            .map(|id| {
                (self.projects.name(id).unwrap_or("Untitled").to_owned(), self.projects.active() == Some(id), Some(id))
            })
            .collect();
        let columns = 2 + lists.len().min(2);
        let width = (body.width() - 16.0 * (columns as f32 - 1.0)) / columns as f32;
        let column = |n: usize| {
            Rect::from_min_size(
                Pos2::new(body.left() + n as f32 * (width + 16.0), body.top()),
                Vec2::new(width, body.height()),
            )
        };
        let heading = |ui: &Ui, rect: Rect, text: &str| {
            let style = el::LABEL.attribute("kind", "caption").enter();
            widgets::text_in(
                ui.painter(),
                Rect::from_min_size(rect.min, Vec2::new(rect.width(), 32.0)),
                Align2::LEFT_CENTER,
                text,
                font(),
                style.color(),
            );
        };
        // The open projects: a tap makes one the active project.
        let projects = column(0);
        heading(ui, projects, "PROJECTS");
        for (index, (name, active, id)) in open.iter().enumerate() {
            let line = Rect::from_min_size(
                Pos2::new(projects.left(), projects.top() + 36.0 + index as f32 * ITEM),
                Vec2::new(width, ITEM - 4.0),
            );
            if line.bottom() > projects.bottom() {
                break;
            }
            let response = widgets::button_area(ui, line, Id::unique(("sheet-project", index)), name);
            let style = el::LIST_ROW.attr(Selected, *active).response(&response).enter();
            let ink = widgets::hover_face(ui, ui.painter(), line, &style, &response, *active, 4.0);
            widgets::text_in(ui.painter(), line.shrink2(Vec2::new(12.0, 0.0)), Align2::LEFT_CENTER, name, font(), ink);
            if response.clicked()
                && let Some(id) = id
            {
                actions.push(Action::new("project.switch", json!({ "project": id.0 })));
            }
        }
        for (n, (label, items)) in lists.iter().take(2).enumerate() {
            let list = column(n + 1);
            heading(ui, list, &label.to_uppercase());
            for (index, (id, text, enabled, depth)) in items.iter().enumerate() {
                let line = Rect::from_min_size(
                    Pos2::new(list.left(), list.top() + 36.0 + index as f32 * ITEM),
                    Vec2::new(width, ITEM - 4.0),
                );
                if line.bottom() > list.bottom() {
                    break;
                }
                let words = line.shrink2(Vec2::new(12.0 + 16.0 * *depth as f32, 0.0));
                let Some(id) = id else {
                    let style = el::LABEL.attribute("kind", "caption").enter();
                    widgets::text_in(ui.painter(), words, Align2::LEFT_CENTER, text, font(), style.color());
                    continue;
                };
                let response = ui
                    .add_enabled_ui(*enabled, |ui| {
                        widgets::button_area(ui, line, Id::unique(("sheet-item", id.as_str())), text)
                    })
                    .inner;
                let style = el::LIST_ROW.response(&response).enter();
                let ink = widgets::hover_face(ui, ui.painter(), line, &style, &response, false, 4.0);
                widgets::text_in(ui.painter(), words, Align2::LEFT_CENTER, text, font(), ink);
                if response.clicked() {
                    let id = id.clone();
                    self.tablet.sheet = Sheet::None;
                    self.run_menu_item(&id, ui.ctx(), actions);
                }
            }
        }
        // The project's settings, as the project has them.
        let settings = column(columns - 1);
        heading(ui, settings, "PROJECT SETTINGS");
        if let Some(session) = self.session() {
            let transport = &session.project().transport;
            let lines = [
                ("Tempo", format!("{:.1}", transport.tempo_bpm)),
                ("Measure", format!("{}/{}", transport.time_signature.numerator, transport.time_signature.denominator)),
                ("Tracks", session.project().tracks.len().to_string()),
            ];
            let label = el::LABEL.enter();
            let value = el::LABEL.attribute("kind", "value").enter();
            for (index, (name, text)) in lines.iter().enumerate() {
                let line = Rect::from_min_size(
                    Pos2::new(settings.left(), settings.top() + 36.0 + index as f32 * ITEM),
                    Vec2::new(width, ITEM - 4.0),
                );
                widgets::text_in(ui.painter(), line, Align2::LEFT_CENTER, &name.to_uppercase(), font(), label.color());
                widgets::text_in(ui.painter(), line, Align2::RIGHT_CENTER, text, theme::mono_font(16.0), value.color());
            }
        }
    }
}

#[cfg(test)]
#[path = "tablet_sheets_tests.rs"]
mod tests;
