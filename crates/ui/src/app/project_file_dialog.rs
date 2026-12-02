// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The questions before renaming or deleting the active project's file (the project sheet's
//! RENAME and DELETE, `project.rename` and `project.delete`). Delete asks every time and only its
//! own button deletes: Enter does not, and Escape, Cancel or a click beside it delete nothing.

use std::path::Path;

use egui::{Align2, Id, Key, Pos2, Rect, Ui, Vec2};

use super::project_dialog::{CloseChoice, LINE, SAVE_WIDTH, panel};
use crate::kit::element::{caption_ink, error_ink, hint_ink, name_ink};
use crate::kit::theme::{self, PAD};
use crate::kit::{dialog, widgets};

/// The rename question: the new name being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenamePrompt {
    pub name: String,
    /// The name field takes the keys when the prompt appears.
    pub focus: bool,
}

/// What the person answered to the rename question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameChoice {
    Rename(String),
    Cancel,
}

impl CloseChoice for RenameChoice {
    fn close() -> Self {
        Self::Cancel
    }
}

/// What the person answered to the delete question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteChoice {
    Delete,
    Cancel,
}

impl CloseChoice for DeleteChoice {
    fn close() -> Self {
        Self::Cancel
    }
}

/// Whether `name` can be the project's new file name: not empty, no folder separator or a
/// character some systems refuse, not starting or ending with a dot.
pub fn usable_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty()
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name.chars().count() <= 100
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
}

/// Asks for the new name of the project file `file`, over `area`. Returns the answer, or `None`
/// while it stays open.
pub fn show_rename(ui: &Ui, area: Rect, prompt: &mut RenamePrompt, file: &Path) -> Option<RenameChoice> {
    let style_class = dialog::enter("rename-project");
    crate::kit::floating::area(ui.ctx(), Id::unique("rename-project-prompt"), crate::kit::floating::Kind::Own)
        .order(egui::Order::Foreground)
        .fixed_pos(area.min)
        .show(ui.ctx(), |ui| {
            let mut styled_ui = style_class.ui(ui);
            let ui = &mut *styled_ui;
            ui.set_min_size(area.size());
            draw_rename(ui, &style_class, area, prompt, file)
        })
        .inner
}

fn draw_rename(
    ui: &mut Ui,
    dialog: &crate::kit::element::Entered,
    area: Rect,
    prompt: &mut RenamePrompt,
    file: &Path,
) -> Option<RenameChoice> {
    let mut closed: Option<RenameChoice> = None;
    let size = Vec2::new(SAVE_WIDTH, 2.0 * (LINE + 4.0) + PAD + dialog::BUTTON_HEIGHT);
    let panel = panel(ui, dialog, area, size, "Rename project", &mut closed);
    let painter = ui.painter_at(area);
    let small = theme::ui_font(theme::TEXT_SMALL);
    let line = Rect::from_min_size(Pos2::new(panel.left(), panel.top()), Vec2::new(panel.width(), LINE));
    widgets::text_in(&painter, line, Align2::LEFT_CENTER, "Name", small.clone(), caption_ink());
    let input = Rect::from_min_max(Pos2::new(line.left() + 52.0, line.top()), line.max);
    let edit = widgets::text_input_at(ui, input, egui::TextEdit::singleline(&mut prompt.name).font(small.clone()));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "New project name"));
    if std::mem::take(&mut prompt.focus) {
        edit.request_focus();
    }
    let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    let name = prompt.name.trim().to_string();
    let to = file.with_file_name(format!("{name}.{}", suhina_session::PROJECT_EXTENSION));
    let same = to == file;
    let taken = !same && to.exists();
    let usable = usable_name(&name) && !taken && !same;
    let note = line.translate(Vec2::new(0.0, LINE + 4.0));
    let (text, ink) = if !usable_name(&name) {
        ("A name without / \\ : * ? \" < > |, not starting or ending with a dot".to_string(), hint_ink())
    } else if taken {
        (format!("{} is there already; pick another name", to.display()), error_ink())
    } else if same {
        ("The project already has this name".to_string(), hint_ink())
    } else {
        (format!("{} (its backups are renamed too)", to.display()), name_ink())
    };
    widgets::text_in(&painter, note, Align2::LEFT_CENTER, &text, small, ink);
    let clicked = dialog::actions(
        ui,
        &painter,
        panel,
        &[dialog::Action::new("Cancel", "Cancel renaming"), dialog::Action::new("Rename", "Rename the project file")],
    );
    if clicked == Some(0) || ui.input(|i| i.key_pressed(Key::Escape)) || closed.is_some() {
        return Some(RenameChoice::Cancel);
    }
    if usable && (clicked == Some(1) || entered) {
        return Some(RenameChoice::Rename(name));
    }
    None
}

/// Asks whether to delete the project file `file` of the project `name`, over `area`. Returns the
/// answer, or `None` while it stays open. Only the Delete button deletes.
pub fn show_delete(ui: &Ui, area: Rect, name: &str, file: &Path) -> Option<DeleteChoice> {
    let style_class = dialog::enter("delete-project");
    crate::kit::floating::area(ui.ctx(), Id::unique("delete-project-prompt"), crate::kit::floating::Kind::Own)
        .order(egui::Order::Foreground)
        .fixed_pos(area.min)
        .show(ui.ctx(), |ui| {
            let mut styled_ui = style_class.ui(ui);
            let ui = &mut *styled_ui;
            ui.set_min_size(area.size());
            draw_delete(ui, &style_class, area, name, file)
        })
        .inner
}

fn draw_delete(
    ui: &mut Ui,
    dialog: &crate::kit::element::Entered,
    area: Rect,
    name: &str,
    file: &Path,
) -> Option<DeleteChoice> {
    let mut closed: Option<DeleteChoice> = None;
    let size = Vec2::new(SAVE_WIDTH, 2.0 * LINE + PAD + dialog::BUTTON_HEIGHT);
    let panel = panel(ui, dialog, area, size, "Delete project", &mut closed);
    let painter = ui.painter_at(area);
    let line = Rect::from_min_size(Pos2::new(panel.left(), panel.top()), Vec2::new(panel.width(), LINE));
    let message = format!("Close {name} and delete {}?", file.display());
    let fitted = widgets::fitted(&painter, &message, theme::ui_font(theme::TEXT), name_ink(), line.width());
    painter.galley(Pos2::new(line.left(), line.center().y - fitted.size().y / 2.0), fitted, name_ink());
    let hint = line.translate(Vec2::new(0.0, LINE));
    let note = "Its backups in the .backup folder beside it are kept";
    let fitted = widgets::fitted(&painter, note, theme::ui_font(theme::TEXT_SMALL), caption_ink(), hint.width());
    painter.galley(Pos2::new(hint.left(), hint.center().y - fitted.size().y / 2.0), fitted, caption_ink());
    let clicked = dialog::actions(
        ui,
        &painter,
        panel,
        &[dialog::Action::new("Cancel", "Keep the project"), dialog::Action::new("Delete", "Delete the project file")],
    );
    if clicked == Some(1) {
        return Some(DeleteChoice::Delete);
    }
    if clicked == Some(0) || ui.input(|i| i.key_pressed(Key::Escape)) || closed.is_some() {
        return Some(DeleteChoice::Cancel);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn names_with_a_separator_or_nothing_in_them_are_refused() {
        assert!(usable_name("Tune 2"));
        for name in ["", "  ", "a/b", "a\\b", "a:b", ".hidden", "end.", "what?"] {
            assert!(!usable_name(name), "{name:?}");
        }
    }

    #[test]
    fn delete_answers_only_on_its_own_button_and_never_on_enter() {
        let answer = std::cell::Cell::new(None);
        let file = std::path::PathBuf::from("/nowhere/Song.suhina");
        let mut harness =
            Harness::builder().allow_missing_glyphs().with_size(egui::vec2(800.0, 500.0)).build_ui(|ui| {
                let area = ui.max_rect();
                if let Some(choice) = show_delete(ui, area, "Song", &file) {
                    answer.set(Some(choice));
                }
            });
        harness.key_press(egui::Key::Enter);
        harness.run();
        assert_eq!(answer.get(), None, "Enter deletes nothing");
        harness.get_by_label("Delete the project file").click();
        harness.run();
        drop(harness);
        assert_eq!(answer.get(), Some(DeleteChoice::Delete));
    }

    #[test]
    fn delete_cancels_on_escape() {
        let answer = std::cell::Cell::new(None);
        let file = std::path::PathBuf::from("/nowhere/Song.suhina");
        let mut harness =
            Harness::builder().allow_missing_glyphs().with_size(egui::vec2(800.0, 500.0)).build_ui(|ui| {
                let area = ui.max_rect();
                if let Some(choice) = show_delete(ui, area, "Song", &file) {
                    answer.set(Some(choice));
                }
            });
        harness.key_press(egui::Key::Escape);
        harness.run();
        drop(harness);
        assert_eq!(answer.get(), Some(DeleteChoice::Cancel));
    }
}
