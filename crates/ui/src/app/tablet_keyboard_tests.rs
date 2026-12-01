// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_keyboard_has_numbers_letters_and_its_own_keys() {
    let keys: Vec<Key> = rows().into_iter().flatten().map(|(key, _)| key).collect();
    for c in "1234567890qwertyuiopasdfghjklzxcvbnm".chars() {
        assert!(keys.contains(&Key::Char(c)), "{c} is missing");
    }
    for key in [Key::Backspace, Key::Enter, Key::Shift, Key::Space, Key::Hide] {
        assert!(keys.contains(&key), "{key:?} is missing");
    }
}

#[test]
fn a_key_types_its_character_and_shift_makes_a_capital() {
    assert_eq!(Key::Char('a').event(false), Some(egui::Event::Text("a".to_owned())));
    assert_eq!(Key::Char('a').event(true), Some(egui::Event::Text("A".to_owned())));
    assert_eq!(Key::Space.event(false), Some(egui::Event::Text(" ".to_owned())));
    assert!(matches!(Key::Enter.event(false), Some(egui::Event::Key { key: egui::Key::Enter, pressed: true, .. })));
    assert!(matches!(
        Key::Backspace.event(false),
        Some(egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. })
    ));
    assert_eq!(Key::Hide.event(false), None);
    assert_eq!(Key::Shift.event(false), None);
}
