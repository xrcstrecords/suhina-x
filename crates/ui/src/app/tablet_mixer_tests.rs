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
fn a_midi_tracks_pills_and_lists_are_its_midi_from_audio_to_and_midi_to() {
    let mut grid = TrackGrid::build(&crate::demo::demo_project(), None);
    grid.midi_ports = vec!["Keystep".into()];
    grid.midi_output_ports = vec!["Digitone".into()];
    let mut column = grid.columns.iter().find(|c| c.plays_notes).cloned().unwrap();
    column.midi_targets = vec![(TrackId(90), "Bass".into(), false), (TrackId(91), "Loop".into(), true)];
    let pills = pill_rows(&column, &grid);
    assert_eq!(pills.iter().map(|p| p.1).collect::<Vec<_>>(), ["IN", "OUT", "MIDI TO"]);
    let ins = io_rows(&column, IoKind::In, &grid);
    assert_eq!(ins.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["All ins", "Keystep", "No input"]);
    let to = io_rows(&column, IoKind::MidiTo, &grid);
    assert_eq!(to.len(), 4);
    assert!(!to[2].3, "a track that sends back to this one cannot be chosen");
    let action = io_action(&column, IoKind::MidiTo, to[1].1.clone());
    assert_eq!(action.id, "track.setMidiOutput");
    assert_eq!(action.params, json!({ "to": "track:90", "track": column.track.0 }));
}

/// MIDI TO's list once drew its sixth row under "< CHANNEL ALL CHANNEL >" (owner 2026-12-03):
/// the list now has its own room above the bottom row, and rows that do not fit scroll in it.
#[test]
fn the_io_sheet_list_ends_above_the_channel_row_at_any_length() {
    for (width, height) in [(1920.0, 1080.0), (1280.0, 800.0), (1024.0, 600.0), (800.0, 480.0)] {
        // The sheet's inner rect as `io_sheet` takes it: 90% of the page's height, less padding.
        let inner = Rect::from_min_size(Pos2::new(200.0, 40.0), Vec2::new(width * 0.64, height * 0.9 - 32.0));
        let list = io_sheet_list(inner);
        let bottom = io_sheet_bottom(inner);
        assert!(list.bottom() < bottom.top(), "{width}x{height}: the list ends above the channel row");
        assert!(list.top() >= inner.top() + 48.0, "{width}x{height}: and under the title");
        for count in 1..=80 {
            let row_h = io_row_height(list, count);
            assert!((40.0..=52.0).contains(&row_h), "{width}x{height}, {count} rows: {row_h}");
            // Rows that fit are drawn whole in the list; the rest scroll, clipped to it.
            let fit = ((list.height() + GAP) / (row_h + GAP)).floor() as usize;
            let last = list.top() + count.min(fit) as f32 * (row_h + GAP) - GAP;
            assert!(last <= list.bottom() + 0.01, "{width}x{height}, {count} rows: {last} > {}", list.bottom());
        }
    }
}
