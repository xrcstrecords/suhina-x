// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::app::menus::Item;

#[test]
fn a_menus_items_are_rows_and_a_submenus_follow_its_name_indented() {
    let entries = vec![
        Entry::Item(Item::new("file.new", "New…")),
        Entry::Separator,
        Entry::Submenu {
            label: "Open recent".into(),
            enabled: true,
            entries: vec![Entry::Item(Item::new("menu.recent.0", "Jaws Live"))],
        },
    ];
    let mut rows = Vec::new();
    item_rows(&entries, 0, &mut rows);
    assert_eq!(
        rows,
        vec![
            (Some("file.new".to_owned()), "New…".to_owned(), true, 0),
            (None, "Open recent".to_owned(), true, 0),
            (Some("menu.recent.0".to_owned()), "Jaws Live".to_owned(), true, 1),
        ]
    );
}

#[test]
fn a_buttons_words_are_the_items_label_in_capitals_without_its_dots() {
    assert_eq!(button_words("Save as…"), "SAVE AS");
    assert_eq!(button_words("Export..."), "EXPORT");
    assert_eq!(button_words("Save"), "SAVE");
}

#[test]
fn every_page_of_settings_has_an_icon_and_a_name_of_its_own() {
    let shown: Vec<_> = settings_view::Page::ALL.iter().map(|(page, _)| page_icon(*page)).collect();
    for (index, (icon, name)) in shown.iter().enumerate() {
        assert!(!name.is_empty());
        assert!(shown.iter().skip(index + 1).all(|(other, other_name)| other != icon && other_name != name), "{name}");
    }
}

#[test]
fn the_key_steps_its_root_round_twelve_and_its_scale_round_the_list() {
    use suhina_engine::model::{Scale, ScaleMode};
    assert_eq!(key_step(None, 0, 0), None);
    assert_eq!(key_step(None, 1, 0), Some(serde_json::json!({ "root": 0, "mode": "major" })), "from none: C major");
    let b = Scale::new(11, ScaleMode::Minor);
    assert_eq!(key_step(b, 1, 0), Some(serde_json::json!({ "root": 0, "mode": "minor" })));
    let c = Scale::new(0, ScaleMode::Major);
    assert_eq!(key_step(c, 0, -1), Some(serde_json::json!({ "root": 0, "mode": "blues" })));
}
