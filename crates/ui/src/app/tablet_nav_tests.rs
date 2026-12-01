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
