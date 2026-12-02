// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_peak_readout_is_green_then_yellow_above_minus_6_then_red_at_full_scale() {
    let level = |db: f32| 10f32.powf(db / 20.0);
    assert_eq!(peak_text(level(-12.0), false), ("-12.0".to_owned(), "ok"));
    assert_eq!(peak_text(level(-3.04), false).1, "hot");
    assert_eq!(peak_text(level(0.0), false).1, "clip");
    assert_eq!(peak_text(level(1.5), false), ("1.5".to_owned(), "clip"));
    // A meter that clipped keeps the readout red, whatever it holds now.
    assert_eq!(peak_text(level(-20.0), true).1, "clip");
    assert_eq!(peak_text(0.0, false), ("-inf".to_owned(), "ok"));
}

#[test]
fn a_strip_keeps_the_fader_under_the_top_part_and_the_db_at_the_bottom() {
    for height in [420.0, 780.0, 960.0] {
        let rect = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(200.0, height));
        let l = strip_layout(rect);
        assert!(l.name.bottom() <= l.top.top() && l.top.bottom() <= l.buttons.top(), "{height}");
        assert!(l.buttons.bottom() <= l.peak.top() && l.peak.bottom() <= l.fader.top(), "{height}");
        assert!(l.fader.bottom() <= l.db.top() && l.db.bottom() <= rect.bottom(), "{height}");
        assert!(l.fader.height() > height * 0.25, "the fader keeps a long throw at {height}: {:?}", l.fader);
        assert!(l.meter.left() > l.fader.right() && rect.contains_rect(l.meter), "{height}");
    }
}

#[test]
fn a_bank_shows_eight_strips_and_folders_are_left_out() {
    let grid = TrackGrid::build(&crate::demo::demo_project(), None);
    let tracks = strip_tracks(&grid);
    assert_eq!(tracks.len(), grid.columns.iter().filter(|c| !c.folder).count());
    assert!(tracks.iter().all(|c| !c.folder));
}

#[test]
fn a_midi_tracks_pills_and_lists_are_its_midi_from_and_audio_to() {
    let mut grid = TrackGrid::build(&crate::demo::demo_project(), None);
    grid.midi_ports = vec!["Keystep".into()];
    let column = grid.columns.iter().find(|c| c.plays_notes).cloned().unwrap();
    let pills = pill_rows(&column, &grid);
    assert_eq!(pills.iter().map(|p| p.1).collect::<Vec<_>>(), ["IN", "OUT"]);
    let ins = io_rows(&column, IoKind::In, &grid);
    assert_eq!(ins.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["All ins", "Keystep", "No input"]);
    let action = io_action(&column, IoKind::In, ins[1].1.clone());
    assert_eq!(action.id, "track.setMidiInput");
    assert_eq!(action.params["track"], json!(column.track.0));
}
