// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn touch(id: u64, phase: egui::TouchPhase, x: f32, y: f32) -> (u64, egui::TouchPhase, Pos2) {
    (id, phase, Pos2::new(x, y))
}

fn frame(touches: &mut Touches, events: Vec<(u64, egui::TouchPhase, Pos2)>) {
    touches.take(&events, false);
}

#[test]
fn two_fingers_hold_two_pads_and_each_lifts_on_its_own() {
    let mut touches = Touches::default();
    let left = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::splat(50.0));
    let right = Rect::from_min_size(Pos2::new(100.0, 0.0), Vec2::splat(50.0));
    frame(
        &mut touches,
        vec![touch(1, egui::TouchPhase::Start, 10.0, 10.0), touch(2, egui::TouchPhase::Start, 110.0, 10.0)],
    );
    assert!(touches.active);
    assert!(touches.down_in(left) && touches.down_in(right));
    assert_eq!((touches.taps_in(left), touches.taps_in(right)), (1, 1));
    frame(&mut touches, vec![touch(1, egui::TouchPhase::End, 10.0, 10.0)]);
    assert!(!touches.down_in(left), "the left finger lifted");
    assert!(touches.down_in(right), "the right one still holds its pad");
    assert_eq!(touches.taps_in(right), 0, "a held finger taps once");
    frame(&mut touches, vec![]);
    assert_eq!(touches.list.len(), 1);
}

#[test]
fn two_fingers_drag_two_faders_each_by_its_own_move() {
    let mut touches = Touches::default();
    let a = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(50.0, 300.0));
    let b = Rect::from_min_size(Pos2::new(100.0, 0.0), Vec2::new(50.0, 300.0));
    frame(
        &mut touches,
        vec![touch(7, egui::TouchPhase::Start, 20.0, 200.0), touch(8, egui::TouchPhase::Start, 120.0, 200.0)],
    );
    frame(
        &mut touches,
        vec![touch(7, egui::TouchPhase::Move, 20.0, 150.0), touch(8, egui::TouchPhase::Move, 120.0, 260.0)],
    );
    assert_eq!(touches.drag_in(a), Vec2::new(0.0, -50.0));
    assert_eq!(touches.drag_in(b), Vec2::new(0.0, 60.0));
    // A finger that slides off its fader still drags it: it belongs to where it went down.
    frame(&mut touches, vec![touch(7, egui::TouchPhase::Move, 80.0, 140.0)]);
    assert_eq!(touches.drag_in(a), Vec2::new(60.0, -10.0));
    assert_eq!(touches.drag_in(b), Vec2::ZERO);
}

#[test]
fn a_mouse_with_no_finger_down_is_a_mouse_again() {
    let mut touches = Touches::default();
    frame(&mut touches, vec![touch(1, egui::TouchPhase::Start, 1.0, 1.0)]);
    frame(&mut touches, vec![touch(1, egui::TouchPhase::End, 1.0, 1.0)]);
    touches.take(&[], true);
    assert!(!touches.active);
}
