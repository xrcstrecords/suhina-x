// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn tablet_settings_round_trip_through_the_settings_file() {
    let mut settings = TabletSettings { on: true, ..Default::default() };
    settings.set_deck(Page::Clip, DeckMode::Steps);
    settings.set_deck(Page::Mixer, DeckMode::Mix);
    settings.set_folded(Page::Mixer, true);
    let mut read = TabletSettings::default();
    for line in settings.to_text().lines() {
        let (key, value) = line.split_once(" = ").unwrap_or_else(|| panic!("{line}"));
        assert!(read.parse(key, value), "{line}");
    }
    assert_eq!(read, settings);
    assert_eq!(read.deck(Page::Clip), DeckMode::Steps);
    assert!(read.is_folded(Page::Mixer));
    assert!(!read.is_folded(Page::Launcher));
}

#[test]
fn tablet_mode_is_off_with_every_deck_open_on_pads_by_default() {
    let settings = TabletSettings::default();
    assert!(!settings.on);
    for page in Page::ALL {
        assert_eq!(settings.deck(page), DeckMode::Pads);
        assert!(!settings.is_folded(page));
    }
}

#[test]
fn a_bad_tablet_line_is_refused_and_changes_nothing() {
    let mut settings = TabletSettings::default();
    assert!(!settings.parse("tablet_mode", "maybe"));
    assert!(!settings.parse("tablet_decks", "pads,knobs"));
    assert!(!settings.parse("tablet_decks", "pads,pads,pads,pads,drums"));
    assert!(!settings.parse("tablet_deck_folded", "open,open,open,open,shut"));
    assert_eq!(settings, TabletSettings::default());
}
