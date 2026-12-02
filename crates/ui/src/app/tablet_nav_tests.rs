// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_arrows_step_through_a_grid_of_items_and_stop_at_its_edges() {
    // Ten items, four to a row.
    assert_eq!(step_focus(0, NavKey::Right, 10, 4), 1);
    assert_eq!(step_focus(0, NavKey::Left, 10, 4), 0);
    assert_eq!(step_focus(1, NavKey::Down, 10, 4), 5);
    assert_eq!(step_focus(9, NavKey::Down, 10, 4), 9);
    assert_eq!(step_focus(6, NavKey::Up, 10, 4), 2);
    assert_eq!(step_focus(9, NavKey::Right, 10, 4), 9);
    assert_eq!(step_focus(3, NavKey::Enter, 10, 4), 3);
    assert_eq!(step_focus(5, NavKey::Down, 0, 4), 0, "no items");
}

#[test]
fn the_keymaps_selection_actions_are_the_arrows_and_enter() {
    assert_eq!(NavKey::of_action("selection.left"), Some(NavKey::Left));
    assert_eq!(NavKey::of_action("selection.launch"), Some(NavKey::Enter));
    assert_eq!(NavKey::of_action("edit.undo"), None);
}

#[test]
fn the_arrows_step_through_settings_row_by_row_and_along_a_row() {
    let rect = |x: f32, y: f32| Rect::from_min_size(Pos2::new(x, y), Vec2::new(60.0, 20.0));
    let id = |n: u32| egui::Id::unique(("control", n));
    // Row one: a switch; row two: three segments; row three: a button.
    let controls = vec![
        (id(1), rect(300.0, 0.0)),
        (id(2), rect(300.0, 40.0)),
        (id(3), rect(362.0, 40.0)),
        (id(4), rect(424.0, 40.0)),
        (id(5), rect(300.0, 80.0)),
    ];
    assert_eq!(step_control(&controls, controls[0].1, NavKey::Down), Some(id(2)), "the row below, its first");
    assert_eq!(step_control(&controls, controls[1].1, NavKey::Right), Some(id(3)));
    assert_eq!(step_control(&controls, controls[3].1, NavKey::Right), None, "the row's end");
    assert_eq!(step_control(&controls, controls[3].1, NavKey::Down), Some(id(5)));
    assert_eq!(step_control(&controls, controls[2].1, NavKey::Up), Some(id(1)));
    assert_eq!(step_control(&controls, controls[0].1, NavKey::Up), None, "the top");
}
