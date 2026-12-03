// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_finger_has_to_go_some_way_before_it_turns_a_knob_or_swipes() {
    // A little move does nothing yet.
    assert_eq!(decide(Vec2::new(4.0, 6.0), true), Gesture::Undecided);
    // Up or down from a knob turns it; not from anywhere else.
    assert_eq!(decide(Vec2::new(3.0, -KNOB_START), true), Gesture::Knob);
    assert_eq!(decide(Vec2::new(3.0, -40.0), false), Gesture::Undecided);
    // Sideways, far enough and mostly sideways, is a swipe, even one that started on a knob.
    assert_eq!(decide(Vec2::new(-SWIPE_START, 8.0), true), Gesture::Swipe);
    // Diagonal is neither while it is more up than twice sideways.
    assert_eq!(decide(Vec2::new(30.0, 20.0), false), Gesture::Undecided);
}

#[test]
fn a_swipe_turns_a_tiles_pages_then_moves_along_the_chain() {
    // On page 1 of 3, a swipe on toward the chain's end shows page 2; on the last it moves on.
    assert_eq!(swiped(1, Some((0, 3)), 0, 4), (Some(1), 0));
    assert_eq!(swiped(1, Some((2, 3)), 0, 4), (None, 1));
    // Back from the first page goes back along the chain, never before its start.
    assert_eq!(swiped(-1, Some((0, 3)), 2, 4), (None, 1));
    assert_eq!(swiped(-1, None, 0, 4), (None, 0));
    // Never past the furthest first tile.
    assert_eq!(swiped(1, None, 4, 4), (None, 4));
}

#[test]
fn pages_hold_eight_parameters() {
    assert_eq!(pages(0), 1);
    assert_eq!(pages(8), 1);
    assert_eq!(pages(9), 2);
}

fn parameter(control: ParameterControl, min: f64, max: f64) -> GraphParameter {
    GraphParameter {
        text: String::new(),
        default: min,
        ui: suhina_device_sdk::ParameterUi::default(),
        control,
        unit: String::new(),
        id: "p".into(),
        name: "P".into(),
        min,
        max,
        value: min,
    }
}

#[test]
fn a_knob_travels_along_its_parameters_scale() {
    let linear = parameter(ParameterControl::Knob, -10.0, 10.0);
    assert!((travel_of(&linear, 0.0) - 0.5).abs() < 1e-9);
    assert!((value_at(&linear, 0.25) + 5.0).abs() < 1e-9);
    let log = parameter(ParameterControl::LogKnob, 20.0, 20_000.0);
    assert!((value_at(&log, 0.5) - 632.455_532).abs() < 1e-3, "{}", value_at(&log, 0.5));
    assert!((travel_of(&log, value_at(&log, 0.3)) - 0.3).abs() < 1e-9);
    let choice = parameter(ParameterControl::Choice, 0.0, 3.0);
    assert_eq!(value_at(&choice, 0.4), 1.0);
}
