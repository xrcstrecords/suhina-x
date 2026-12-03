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
    let knobs = deck_knobs(&project, track, None, None);
    assert_eq!(knobs.len(), 8);
    assert_eq!(knobs[1].param, "macro.2");
    assert_eq!(knobs[1].normalized, 0.75);
    assert_eq!(knobs[0].label, "Macro 1");
    assert_eq!(knobs[0].device, 0);
}

#[test]
fn with_a_project_key_the_pads_play_its_scale_from_its_root() {
    use suhina_engine::model::{Scale, ScaleMode};
    assert_eq!(pad_keys(None, 0)[..3], [Some(36), Some(37), Some(38)]);
    let d_minor = Scale::new(2, ScaleMode::Minor);
    let keys: Vec<u8> = pad_keys(d_minor, 0).into_iter().flatten().collect();
    // D E F G A Bb C, then D an octave up.
    assert_eq!(keys[..8], [38, 40, 41, 43, 45, 46, 48, 50]);
    assert_eq!(keys.len(), 16);
}

#[test]
fn the_chord_pads_are_the_keys_triads_and_sevenths() {
    use suhina_engine::model::{Scale, ScaleMode};
    let c_major = Scale::new(0, ScaleMode::Major).unwrap();
    assert_eq!(chord_keys(c_major, 0, false, 0), [48, 52, 55]);
    assert_eq!(chord_keys(c_major, 1, true, 0), [50, 53, 57, 60]);
    // The eighth pad is the root an octave up.
    assert_eq!(chord_keys(c_major, 7, false, 0), [60, 64, 67]);
    let labels: Vec<String> = (0..7).map(|d| chord_label(c_major, d, false)).collect();
    assert_eq!(labels, ["I C", "ii D", "iii E", "IV F", "V G", "vi A", "vii° B"]);
    assert_eq!(chord_label(c_major, 0, true), "Imaj7 C");
    assert_eq!(chord_label(c_major, 4, true), "V7 G");
    assert_eq!(chord_label(c_major, 6, true), "viiø7 B");
    let a_minor = Scale::new(9, ScaleMode::Minor).unwrap();
    assert_eq!(chord_label(a_minor, 0, false), "i A");
    assert_eq!(chord_keys(a_minor, 0, false, 0), [57, 60, 64]);
}
