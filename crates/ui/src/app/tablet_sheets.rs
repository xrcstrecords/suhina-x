// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's sheets over the page (`docs/spec/tablet-mode.md` › Menus): the menu grid, a
//! tile for each menu of the menu bar and the items of the one that is open, and the project
//! sheet, the File menu's items and the open projects. Each item runs through
//! [`App::run_menu_item`], as the menu bar's do.

use super::menus::{Entry, Menu};
use super::tablet::{Row, Sheet, button, button_named, font, width_for};
use super::tablet_icons::{self, Icon};
use super::*;
use crate::kit::element::{self as el, Checked, Selected};
use crate::settings::settings_view;

/// An icon tile's size on the menu page, at most: the icon with its name under it.
const ICON_TILE: Vec2 = Vec2::new(132.0, 132.0);
/// The room between two tiles.
const TILE_GAP: f32 = 10.0;
/// An icon's side in its tile.
const ICON_SIDE: f32 = 56.0;
/// A row of the project sheet's lists.
const ITEM: f32 = 44.0;
/// A row of a menu's items on the menu page: as tall as a row of the pages of Settings, which are
/// drawn [`SETTINGS_ZOOM`] times their size.
const MENU_ITEM: f32 = 58.0;
/// The least width of a column of a menu's items.
const MENU_COLUMN: f32 = 640.0;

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

/// What a button of the project sheet needs to be enabled.
#[derive(Clone, Copy)]
enum Needs {
    Nothing,
    Project,
    /// The project's own `.suhina` file.
    File,
}

/// The project sheet's buttons for the project's file, first along its bottom: their words, their
/// name for screen readers and tests, what enables them, and the menu item they run (`rename`
/// and `delete` ask first, `project.rename`, `project.delete`).
const PROJECT_BUTTONS: [(&str, &str, Needs, &str); 6] = [
    ("OPEN", "Project Open", Needs::Nothing, "file.open"),
    ("NEW", "Project New", Needs::Nothing, "file.new"),
    ("SAVE", "Project Save", Needs::Project, "file.save"),
    ("SAVE AS", "Project Save as", Needs::Project, "file.saveAs"),
    ("RENAME", "Project Rename", Needs::File, "rename"),
    ("DELETE", "Project Delete", Needs::File, "delete"),
];

impl App {
    /// The sheet that is open, over the page.
    pub(super) fn tablet_sheets(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        if !self.tablet_shows() || self.tablet.sheet == Sheet::None || !self.tablet.page_rect.is_positive() {
            return;
        }
        // Full height: over the page, the middle bar and the deck, down to the window's foot.
        // From under the top bar (over the clip and device pages' own rows too).
        let screen = ui.ctx().content_rect();
        let rect = Rect::from_min_max(
            Pos2::new(self.tablet.page_rect.left(), screen.top() + super::tablet::TOP_BAR),
            Pos2::new(self.tablet.page_rect.right(), screen.bottom()),
        );
        let ctx = ui.ctx().clone();
        let id = Id::unique("tablet-sheet");
        let sheet = self.tablet.sheet;
        crate::kit::floating::area(&ctx, id, crate::kit::floating::Kind::Own)
            .order(egui::Order::Middle)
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
                    Sheet::Settings(page) => self.settings_sheet(ui, rect, page),
                    Sheet::None => {}
                }
            });
        self.tablet.sheet_items = self.tablet.nav_count;
        self.tablet.sheet_rects = std::mem::take(&mut self.tablet.nav_rects);
        // The sheet over the page and the browser, under the menus its controls open.
        ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
        if let Sheet::Settings(_) = sheet {
            self.settings_body(&ctx);
        }
    }

    fn menu_grid(&mut self, ui: &mut Ui, rect: Rect, open: Option<usize>, actions: &mut Vec<Action>) {
        let grid = el::MENU_GRID.enter();
        let inner = grid.paint(ui.painter(), rect).content.shrink(16.0);
        let menus: Vec<Menu> = self.menus().into_iter().filter(|m| m.title != "Options").collect();
        let mut row = Row::flow(ui, Rect::from_min_size(inner.min, Vec2::new(inner.width(), 52.0)), "menu");
        let title = el::LABEL.attribute("kind", "title").enter();
        widgets::text_in(
            ui.painter(),
            row.take(200.0),
            Align2::LEFT_CENTER,
            "MENU",
            theme::ui_font(22.0),
            title.color(),
        );
        drop(title);
        let close = row.take_right(width_for(ui, "CLOSE"));
        let close_entered = self.nav_item(ui, close);
        if button(ui, close, "CLOSE", "tablet", false).clicked() || close_entered {
            self.tablet.sheet = Sheet::None;
        }
        if button(ui, row.take_right(width_for(ui, "TABLET MODE OFF")), "TABLET MODE OFF", "tablet", false).clicked() {
            self.settings.view.tablet.on = false;
            self.settings_changed = true;
            self.tablet.sheet = Sheet::None;
        }
        // The pages of Settings, an icon each with its name under it; while a menu is open its
        // items take their place, so the tiles and the items fit the screen's height.
        let mut top = inner.top() + 64.0;
        let pages = settings_view::Page::ALL;
        // The system's own settings, after Suhina's pages, where there is a program for them
        // (`interaction::system_settings`).
        let tiles = pages.len() + usize::from(self.system_settings);
        let tile_width = ((inner.width() + TILE_GAP) / tiles as f32 - TILE_GAP).clamp(96.0, ICON_TILE.x);
        let per_row = ((inner.width() + TILE_GAP) / (tile_width + TILE_GAP)).floor().max(1.0) as usize;
        self.tablet.sheet_columns = per_row;
        let settings_rows = if open.is_some() { 0 } else { tiles.div_ceil(per_row) };
        let rows_total = settings_rows + 1;
        let captions = 28.0 + if settings_rows > 0 { 36.0 } else { 0.0 };
        let items_room = if open.is_some() { 4.0 * MENU_ITEM + 8.0 } else { 0.0 };
        let room = inner.bottom() - top - captions - items_room;
        let tile_height = ((room - TILE_GAP * rows_total as f32) / rows_total as f32).clamp(72.0, ICON_TILE.y);
        if settings_rows > 0 {
            caption(ui, Rect::from_min_size(Pos2::new(inner.left(), top), Vec2::new(inner.width(), 22.0)), "SETTINGS");
            top += 28.0;
        }
        for (index, (page, _)) in pages.iter().enumerate().filter(|_| settings_rows > 0) {
            let at = Pos2::new(
                inner.left() + (index % per_row) as f32 * (tile_width + TILE_GAP),
                top + (index / per_row) as f32 * (tile_height + TILE_GAP),
            );
            let tile = Rect::from_min_size(at, Vec2::new(tile_width, tile_height));
            let (icon, word) = page_icon(*page);
            let entered = self.nav_item(ui, tile);
            if icon_tile(ui, tile, icon, word, &format!("Settings {word}"), false).clicked() || entered {
                self.tablet.sheet = Sheet::Settings(*page);
            }
        }
        if self.system_settings && settings_rows > 0 {
            let index = pages.len();
            let at = Pos2::new(
                inner.left() + (index % per_row) as f32 * (tile_width + TILE_GAP),
                top + (index / per_row) as f32 * (tile_height + TILE_GAP),
            );
            let tile = Rect::from_min_size(at, Vec2::new(tile_width, tile_height));
            let entered = self.nav_item(ui, tile);
            if icon_tile(ui, tile, Icon::Gear, "SYSTEM", "System settings", false).clicked() || entered {
                self.tablet.sheet = Sheet::None;
                self.run_menu_item("menu.systemSettings", ui.ctx(), actions);
            }
        }
        if settings_rows > 0 {
            top += settings_rows as f32 * (tile_height + TILE_GAP) + 8.0;
        }
        // The menus of the menu bar, an icon each; the open one's items under them.
        caption(ui, Rect::from_min_size(Pos2::new(inner.left(), top), Vec2::new(inner.width(), 22.0)), "MENUS");
        top += 28.0;
        for (index, menu) in menus.iter().enumerate() {
            let at = Pos2::new(inner.left() + index as f32 * (tile_width + TILE_GAP), top);
            let tile = Rect::from_min_size(at, Vec2::new(tile_width, tile_height));
            let lit = open == Some(index);
            let entered = self.nav_item(ui, tile);
            if entered
                || icon_tile(
                    ui,
                    tile,
                    menu_icon(menu.title),
                    &menu.title.to_uppercase(),
                    &format!("Menu {}", menu.title),
                    lit,
                )
                .clicked()
            {
                self.tablet.sheet = Sheet::Menu(if lit { None } else { Some(index) });
            }
        }
        let tiles = Rect::from_min_max(Pos2::new(inner.left(), top), inner.max);
        let rows = 1;
        // The open menu's items, under the tiles.
        let Some(menu) = open.and_then(|index| menus.get(index)) else { return };
        let mut items = Vec::new();
        item_rows(&menu.entries, 0, &mut items);
        let list_top = tiles.top() + rows as f32 * (tile_height + TILE_GAP) + 8.0;
        // In big words, as the pages of Settings show theirs: wide columns, filled down first; a
        // list longer than the room scrolls.
        let list = Rect::from_min_max(Pos2::new(inner.left(), list_top), inner.max);
        let columns = ((list.width() + 12.0) / MENU_COLUMN).floor().max(1.0) as usize;
        let fit = ((list.height() / MENU_ITEM).floor().max(1.0) as usize) * columns;
        let columns = if items.len() <= fit { columns } else { columns.min(2) };
        let per_column = items.len().div_ceil(columns).max(1);
        let width = (list.width() - 12.0 * (columns as f32 - 1.0)) / columns as f32;
        // Settings' own words zoomed as its pages are (the theme's size where it sets one).
        let mut words_font = theme::ui_font(theme::TEXT);
        words_font.size *= SETTINGS_ZOOM.min(inner.width() / SETTINGS_ROOM).max(1.0);
        let mut scrolled = ui.new_child(egui::UiBuilder::new().max_rect(list));
        egui::ScrollArea::vertical().id_salt("tablet-menu-items").auto_shrink([false, false]).show(
            &mut scrolled,
            |ui| {
                let origin = ui.max_rect().min;
                ui.allocate_rect(
                    Rect::from_min_size(origin, Vec2::new(width, per_column as f32 * MENU_ITEM)),
                    Sense::hover(),
                );
                self.menu_items(ui, &items, origin, (per_column, width), &words_font, actions);
            },
        );
    }

    /// A menu's item rows from `origin`, `per_column` to a column `width` wide.
    fn menu_items(
        &mut self,
        ui: &mut Ui,
        items: &[ItemRow],
        origin: Pos2,
        (per_column, width): (usize, f32),
        words_font: &egui::FontId,
        actions: &mut Vec<Action>,
    ) {
        for (index, (id, label, enabled, depth)) in items.iter().enumerate() {
            let at = Pos2::new(
                origin.x + (index / per_column) as f32 * (width + 12.0),
                origin.y + (index % per_column) as f32 * MENU_ITEM,
            );
            let line = Rect::from_min_size(at, Vec2::new(width, MENU_ITEM - 6.0));
            let words = line.shrink2(Vec2::new(16.0 + 32.0 * *depth as f32, 0.0));
            match id {
                Some(id) => {
                    let response = ui
                        .add_enabled_ui(*enabled, |ui| {
                            widgets::button_area(ui, line, Id::unique(("menu-item", id.as_str())), label)
                        })
                        .inner;
                    let style = el::LIST_ROW.response(&response).enter();
                    let ink = widgets::hover_face(ui, ui.painter(), line, &style, &response, false, 4.0);
                    widgets::text_in(ui.painter(), words, Align2::LEFT_CENTER, label, words_font.clone(), ink);
                    drop(style);
                    let entered = *enabled && self.nav_item(ui, line);
                    if response.clicked() || entered {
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
                        words_font.clone(),
                        style.color(),
                    );
                }
            }
        }
    }

    /// A page of Settings on the menu page: BACK to the icons, the page's icon and name, CLOSE,
    /// and the page's settings under them, drawn by Settings itself, zoomed for fingers
    /// ([`Self::settings_body`]).
    fn settings_sheet(&mut self, ui: &mut Ui, rect: Rect, page: settings_view::Page) {
        let grid = el::MENU_GRID.attribute("kind", "settings").enter();
        let inner = grid.paint(ui.painter(), rect).content.shrink(16.0);
        let mut row = Row::flow(ui, Rect::from_min_size(inner.min, Vec2::new(inner.width(), 52.0)), "settings");
        if button_named(ui, row.take(width_for(ui, "< BACK")), "< BACK", "Back to the menu", "tablet", false).clicked()
        {
            // From the plug-in manager, back to its page of Settings; from a page, to the menu.
            if self.plugins.manager.open {
                self.plugins.manager.open = false;
            } else {
                self.tablet.sheet = Sheet::Menu(None);
            }
        }
        let (icon, word) = page_icon(page);
        let icon_rect = row.take(40.0).shrink(2.0);
        let title_ink = el::LABEL.attribute("kind", "title").enter().color();
        let (ink, width) = icon_look(&el::MENU_ICON.look(), title_ink);
        tablet_icons::draw(ui.painter(), icon_rect, icon, ink, width * 0.75);
        let title = el::LABEL.attribute("kind", "title").enter();
        let title_text =
            if self.plugins.manager.open { "PLUG-IN MANAGER".to_owned() } else { format!("{} SETTINGS", word) };
        widgets::text_in(
            ui.painter(),
            row.take(600.0),
            Align2::LEFT_CENTER,
            &title_text,
            theme::ui_font(22.0),
            title.color(),
        );
        drop(title);
        if button(ui, row.take_right(width_for(ui, "CLOSE")), "CLOSE", "tablet", false).clicked() {
            self.tablet.sheet = Sheet::None;
            self.plugins.manager.open = false;
        }
        let body = Rect::from_min_max(Pos2::new(inner.left(), inner.top() + 64.0), inner.max);
        ui.data_mut(|d| d.insert_temp(Id::unique("tablet-settings-body"), body));
    }

    /// The settings of the page the settings sheet shows, on a layer of their own over the sheet,
    /// up to [`SETTINGS_ZOOM`] times their size: every row, switch and field of Settings, at a size
    /// for fingers.
    fn settings_body(&mut self, ctx: &egui::Context) {
        let Sheet::Settings(page) = self.tablet.sheet else { return };
        let Some(body) = ctx.data(|d| d.get_temp::<Rect>(Id::unique("tablet-settings-body"))) else { return };
        self.page.page = page;
        self.page.window = false;
        self.page.tablet = true;
        // As big as asked, but never so big that the page is narrower than SETTINGS_ROOM points:
        // the names' column and the controls' (a drop-down's least width) side by side.
        // The plug-in manager (Manage plug-ins on the Plug-ins page) in place of the page, its
        // table given MANAGER_ROOM points at least: the same sheet, BACK or Escape back to the page.
        let manager = self.plugins.manager.open;
        let room = if manager { MANAGER_ROOM } else { SETTINGS_ROOM };
        let zoom = SETTINGS_ZOOM.min(body.width() / room).max(1.0);
        widgets::collect_key_focus();
        let layer = self.tablet_zoomed(ctx, "tablet-settings", body, zoom, |app, ui, logical| {
            if manager {
                app.settings_contents(ui, logical);
            } else {
                app.settings_page(ui);
            }
            app.tablet_settings_focus(ui);
        });
        self.tablet.settings_layer = Some(layer);
        // Always right over the sheet: both ask to be on top each frame, which keeps the order
        // they had, and after the sheet alone was on top (the icons) the settings would be under
        // it, hidden by its background.
        ctx.set_sublayer(egui::LayerId::new(egui::Order::Middle, Id::unique("tablet-sheet")), layer);
        self.page.tablet = false;
    }

    fn project_sheet(&mut self, ui: &mut Ui, rect: Rect, actions: &mut Vec<Action>) {
        let sheet = el::PROJECT_SHEET.enter();
        let inner = sheet.paint(ui.painter(), rect).content.shrink(16.0);
        let menus = self.menus();
        let file = menus.iter().find(|m| m.title == "File");
        // Along the bottom: the File menu's items that run at once (new, open, save, export …).
        let buttons_rect = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - 56.0), inner.max);
        let mut row = Row::new(buttons_rect);
        // CLOSE first, at the right: the File menu's items take what is left, never under it.
        if button(ui, row.take_right(width_for(ui, "CLOSE")), "CLOSE", "tablet", false).clicked() {
            self.tablet.sheet = Sheet::None;
        }
        // The project's own file first: OPEN, NEW, SAVE, SAVE AS, RENAME and DELETE.
        let has_project = self.session().is_some();
        let has_file = self.projects.active().and_then(|id| self.own_file(id)).is_some();
        for (words, name, enabled, what) in PROJECT_BUTTONS {
            let enabled = match enabled {
                Needs::Nothing => true,
                Needs::Project => has_project,
                Needs::File => has_file,
            };
            let width = width_for(ui, words);
            let rect = row.take(width);
            let entered = enabled && self.nav_item(ui, rect);
            let response = ui.add_enabled_ui(enabled, |ui| button_named(ui, rect, words, name, "tablet", false)).inner;
            if response.clicked() || entered {
                self.tablet.sheet = Sheet::None;
                match what {
                    "rename" => self.ask_rename_project(),
                    "delete" => self.ask_delete_project(),
                    id => self.run_menu_item(id, ui.ctx(), actions),
                }
            }
        }
        let mut lists: Vec<(String, Vec<ItemRow>)> = Vec::new();
        if let Some(file) = file {
            for entry in &file.entries {
                match entry {
                    // Those the buttons above run already.
                    Entry::Item(item) if PROJECT_BUTTONS.iter().any(|(_, _, _, id)| *id == item.id) => {}
                    Entry::Item(item) => {
                        let words = button_words(&item.label);
                        let width = width_for(ui, &words);
                        if row.rest().width() < width {
                            continue;
                        }
                        let place = row.take(width);
                        let entered = item.enabled && self.nav_item(ui, place);
                        let response = ui
                            .add_enabled_ui(item.enabled, |ui| {
                                button_named(ui, place, &words, &format!("Project {}", item.label), "tablet", false)
                            })
                            .inner;
                        if response.clicked() || entered {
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
            let entered = self.nav_item(ui, line);
            if (response.clicked() || entered)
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
                let entered = *enabled && self.nav_item(ui, line);
                if response.clicked() || entered {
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
        // The project's key: its root and its scale, each stepped; OFF clears it. The pads, keys
        // and chords play it, and the MIDI clips that follow it take it.
        let key = self.project_key();
        let top = settings.top() + 36.0 + 3.0 * ITEM + 12.0;
        heading(ui, Rect::from_min_max(Pos2::new(settings.left(), top), settings.max), "KEY");
        let root_row = Rect::from_min_size(Pos2::new(settings.left(), top + 36.0), Vec2::new(width, ITEM));
        let mode_row = Rect::from_min_size(Pos2::new(settings.left(), root_row.bottom() + 6.0), Vec2::new(width, ITEM));
        let off_row = Rect::from_min_size(Pos2::new(settings.left(), mode_row.bottom() + 6.0), Vec2::new(width, ITEM));
        let root_name = key.map_or("-", suhina_engine::model::Scale::root_name);
        let mode_name = key.map_or("-", |k| super::tablet::short_mode(k.mode));
        let mut row = super::tablet::Row::new(root_row);
        let root_step = super::tablet::stepper(ui, &mut row, "ROOT", (root_name, None), "key");
        let mut row = super::tablet::Row::new(mode_row);
        let mode_step = super::tablet::stepper(ui, &mut row, "SCALE", (mode_name, None), "key");
        if let Some(params) = key_step(key, root_step, mode_step) {
            actions.push(Action::new("project.setDefaultScale", params));
        }
        let mut row = super::tablet::Row::new(off_row);
        let off = row.take(super::tablet::width_for(ui, "NO KEY"));
        let off_entered = self.nav_item(ui, off);
        if (super::tablet::button(ui, off, "NO KEY", "tablet", key.is_none()).clicked() || off_entered) && key.is_some()
        {
            actions.push(Action::new("project.setDefaultScale", json!({ "off": true })));
        }
    }
}

/// The `project.setDefaultScale` parameters a step of the key's root (`root`, -1 or 1) or of its
/// scale (`mode`) asks for, from `key` (C major when the project has none); `None` for no step.
pub(super) fn key_step(key: Option<suhina_engine::model::Scale>, root: i32, mode: i32) -> Option<serde_json::Value> {
    use suhina_engine::model::ScaleMode;
    if root == 0 && mode == 0 {
        return None;
    }
    let (now_root, now_mode) = key.map_or((0, ScaleMode::Major), |k| (k.root(), k.mode));
    // From no key, the first step sets C major.
    let (new_root, new_mode) = if key.is_none() {
        (0, ScaleMode::Major)
    } else {
        let count = ScaleMode::ALL.len() as i32;
        let at = ScaleMode::ALL.iter().position(|m| *m == now_mode).unwrap_or(0) as i32;
        let mode = ScaleMode::ALL.get((at + mode).rem_euclid(count) as usize).copied().unwrap_or(now_mode);
        ((i32::from(now_root) + root).rem_euclid(12) as u8, mode)
    };
    Some(json!({ "root": new_root, "mode": new_mode.name() }))
}

#[cfg(test)]
#[path = "tablet_sheets_tests.rs"]
mod tests;

/// How much bigger tablet mode's settings sheet draws the settings than Settings does.
const SETTINGS_ZOOM: f32 = 2.2;
/// The least width of a page of Settings on the settings sheet, in its own points.
const SETTINGS_ROOM: f32 = 600.0;
/// The least width, in points, the plug-in manager's table is given on the settings sheet.
const MANAGER_ROOM: f32 = 760.0;

/// A caption over a group of tiles: `label[kind="caption"]`.
fn caption(ui: &Ui, rect: Rect, words: &str) {
    let style = el::LABEL.attribute("kind", "caption").enter();
    widgets::text_in(ui.painter(), rect, Align2::LEFT_CENTER, words, font(), style.color());
}

/// The color and stroke width a `menu-icon` is drawn with: its own `color` and `border-width`
/// where the theme sets them, else `ink` and 2.5 points.
fn icon_look(look: &crate::kit::element::Look, ink: egui::Color32) -> (egui::Color32, f32) {
    let color = look.themed(crate::kit::element::Paint::OwnColor).unwrap_or(ink);
    let width = look.style().map(|s| s.border_width).filter(|w| *w > 0.0).map_or(2.5, |w| w.clamp(1.0, 6.0));
    (color, width)
}

/// A tile of the menu page: `menu-tile`, its icon (`menu-icon`) over its name; lit while `on`.
fn icon_tile(ui: &Ui, tile: Rect, icon: Icon, word: &str, name: &str, on: bool) -> egui::Response {
    let response = widgets::button_area(ui, tile, Id::unique(("menu-tile", name)), name);
    let style = el::MENU_TILE.attr(Checked, on).response(&response).enter();
    let ink = widgets::hover_face(ui, ui.painter(), tile, &style, &response, on, 8.0);
    let (icon_ink, width) = icon_look(&el::MENU_ICON.attr(Checked, on).look(), ink);
    let side = ICON_SIDE.min(tile.height() * 0.5);
    let icon_rect =
        Rect::from_center_size(Pos2::new(tile.center().x, tile.top() + 14.0 + side / 2.0), Vec2::splat(side));
    tablet_icons::draw(ui.painter(), icon_rect, icon, icon_ink, width);
    let words = Rect::from_min_max(
        Pos2::new(tile.left() + 4.0, icon_rect.bottom() + 6.0),
        Pos2::new(tile.right() - 4.0, tile.bottom() - 6.0),
    );
    // A long name (CLIP EDITOR, APPEARANCE) gets smaller rather than cut.
    let fitted = super::tablet::fitted_font(ui, word, words.width());
    widgets::text_in(ui.painter(), words, Align2::CENTER_CENTER, word, fitted, ink);
    response
}

/// A page of Settings' icon and its short name on the menu page.
pub(super) fn page_icon(page: settings_view::Page) -> (Icon, &'static str) {
    use settings_view::Page;
    match page {
        Page::Projects => (Icon::Folder, "PROJECTS"),
        Page::Audio => (Icon::Speaker, "AUDIO"),
        Page::Midi => (Icon::Midi, "MIDI"),
        Page::Plugins => (Icon::Plug, "PLUG-INS"),
        Page::Devices => (Icon::Knob, "DEVICES"),
        Page::Importing => (Icon::Import, "IMPORTING"),
        Page::Arrangement => (Icon::Lanes, "ARRANGE"),
        Page::Session => (Icon::Grid, "LAUNCHER"),
        Page::ClipEditor => (Icon::Notes, "CLIP EDITOR"),
        Page::Browser => (Icon::Search, "BROWSER"),
        Page::Keys => (Icon::Keyboard, "KEYS"),
        Page::Appearance => (Icon::Sliders, "APPEARANCE"),
        Page::Theme => (Icon::Palette, "THEMES"),
        Page::Agents => (Icon::Agent, "AGENTS"),
    }
}

/// A menu of the menu bar's icon on the menu page.
fn menu_icon(title: &str) -> Icon {
    match title {
        "File" => Icon::Document,
        "Edit" => Icon::Pencil,
        "View" => Icon::Eye,
        "Projects" => Icon::Stack,
        _ => Icon::Gear,
    }
}
