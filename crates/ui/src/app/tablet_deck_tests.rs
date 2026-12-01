// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use suhina_engine::model::Note;

fn note(time: f64, key: u8) -> Note {
    Note::new(time, 0.25, key, 0.8)
}

#[test]
fn a_step_holds_the_notes_that_start_in_its_sixteenth_of_the_bar() {
    let notes = [note(0.0, 36), note(0.25, 38), note(1.0, 36), note(4.0, 36), note(4.6, 42)];
    let first = steps_of(&notes, 0, 4.0);
    assert_eq!(first[0], vec![0]);
    assert_eq!(first[1], vec![1]);
    assert_eq!(first[4], vec![2]);
    assert!(first[15].is_empty(), "the note at beat 4 is in the next bar");
    let second = steps_of(&notes, 1, 4.0);
    assert_eq!(second[0], vec![3]);
    // 4.6 beats is 0.6 into the bar: the third sixteenth.
    assert_eq!(second[2], vec![4]);
}

#[test]
fn a_bar_of_no_length_has_no_steps() {
    let steps = steps_of(&[note(0.0, 60)], 0, 0.0);
    assert!(steps.iter().all(Vec::is_empty));
}

#[test]
fn a_new_step_plays_the_clips_commonest_key_or_c3() {
    assert_eq!(step_key(&[]), 60);
    assert_eq!(step_key(&[note(0.0, 36), note(1.0, 38), note(2.0, 36)]), 36);
    // A tie goes to the lower key.
    assert_eq!(step_key(&[note(0.0, 40), note(1.0, 38)]), 38);
}

#[test]
fn the_knobs_are_a_device_groups_macros_first() {
    use suhina_engine::model::{Device, DeviceKind, DeviceParam};
    let mut project = crate::demo::demo_project();
    let track = project.tracks.iter().find(|t| t.channel.is_some()).map(|t| t.id).unwrap();
    let channel = project.channel_of_track_mut(track).unwrap();
    let mut group = Device::new("Group", DeviceKind::Group(Box::default()));
    group.params.push(DeviceParam::new("macro.2", 0.75));
    channel.devices.insert(0, group);
    let knobs = deck_knobs(&project, track, None);
    assert_eq!(knobs.len(), 8);
    assert_eq!(knobs[1].param, "macro.2");
    assert_eq!(knobs[1].normalized, 0.75);
    assert_eq!(knobs[0].label, "Macro 1");
    assert_eq!(knobs[0].device, 0);
}
