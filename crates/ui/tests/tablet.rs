// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode (`docs/spec/tablet-mode.md`) on the demo project at the tablet's 1920 by 1080: the
//! deck's pads play the selected track, several fingers act at once, and the arrows, Enter and
//! Escape (a game pad's D-pad, A and X) move through the mixer and the sheets.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] functions

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use suhina_engine::model::{LaneData, Note, TrackId};
use suhina_engine::{AudioPool, Renderer};
use suhina_session::Session;
use suhina_ui::demo::demo_project;
use suhina_ui::{App, kit::theme};

fn engine() -> Renderer {
    Renderer::stopped(&demo_project(), &AudioPool::new(), 48_000, suhina_session::devices()).unwrap()
}

fn tablet(renderer: &mut Renderer) -> Harness<'static, App> {
    tablet_sized(renderer, (1920.0, 1080.0))
}

fn tablet_sized(renderer: &mut Renderer, size: (f32, f32)) -> Harness<'static, App> {
    let mut session = Session::new(demo_project());
    session.attach_player(suhina_session::Player::new(renderer.controller(), None));
    let mut app = App::new();
    app.set_browser_open(false);
    app.set_session(session, &[]);
    let mut harness = Harness::builder()
        .allow_missing_glyphs()
        .with_size(size)
        .with_step_dt(0.25)
        .with_max_steps(4)
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    theme::install(&harness.ctx);
    let ctx = harness.ctx.clone();
    let mut settings = harness.state().settings().clone();
    settings.view.tablet.on = true;
    harness.state_mut().set_settings(&ctx, settings);
    harness.run();
    harness
}

fn touch(h: &mut Harness<'static, App>, id: u64, phase: egui::TouchPhase, pos: egui::Pos2) {
    h.input_mut().events.push(egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(id),
        phase,
        pos,
        force: None,
    });
}

fn key(h: &mut Harness<'static, App>, key: egui::Key) {
    h.key_press(key);
    h.run_steps(2);
}

fn volume(h: &Harness<'static, App>, track: TrackId) -> f64 {
    let p = h.state().session().unwrap().project();
    let channel = p.channel_of_track(track).unwrap();
    channel.volume
}

#[test]
fn two_fingers_on_two_pads_hold_two_notes_on_the_selected_track_until_each_lifts() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("Track Keys").click();
    h.run_steps(3);
    let keys = h.state().session().unwrap().project().tracks.iter().find(|t| t.name == "Keys").unwrap().id;
    let a = h.get_by_label("Pad C1").rect().center();
    let b = h.get_by_label("Pad E1").rect().center();
    touch(&mut h, 1, egui::TouchPhase::Start, a);
    touch(&mut h, 2, egui::TouchPhase::Start, b);
    h.run_steps(2);
    let held = h.state().tablet_deck_held();
    assert_eq!(held.len(), 2, "{held:?}");
    assert!(held.iter().all(|(_, track)| *track == Some(u64::from(keys.0))), "the selected track plays: {held:?}");
    touch(&mut h, 1, egui::TouchPhase::End, a);
    h.run_steps(2);
    assert_eq!(h.state().tablet_deck_held().len(), 1, "the other finger still holds its pad");
    touch(&mut h, 2, egui::TouchPhase::End, b);
    h.run_steps(2);
    assert!(h.state().tablet_deck_held().is_empty());
}

#[test]
fn two_fingers_move_two_faders_of_the_mixer_at_once() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MIXER").click();
    h.run_steps(3);
    let tracks: Vec<(TrackId, String)> =
        h.state().session().unwrap().project().tracks.iter().take(2).map(|t| (t.id, t.name.clone())).collect();
    let before: Vec<f64> = tracks.iter().map(|(t, _)| volume(&h, *t)).collect();
    let a = h.get_by_label(&format!("Volume {}", tracks[0].1)).rect().center();
    let b = h.get_by_label(&format!("Volume {}", tracks[1].1)).rect().center();
    touch(&mut h, 5, egui::TouchPhase::Start, a);
    touch(&mut h, 6, egui::TouchPhase::Start, b);
    h.run_steps(1);
    touch(&mut h, 5, egui::TouchPhase::Move, a + egui::vec2(0.0, -60.0));
    touch(&mut h, 6, egui::TouchPhase::Move, b + egui::vec2(0.0, 60.0));
    h.run_steps(2);
    touch(&mut h, 5, egui::TouchPhase::End, a + egui::vec2(0.0, -60.0));
    touch(&mut h, 6, egui::TouchPhase::End, b + egui::vec2(0.0, 60.0));
    h.run_steps(2);
    let after: Vec<f64> = tracks.iter().map(|(t, _)| volume(&h, *t)).collect();
    assert!(after[0] > before[0], "the first fader went up: {before:?} to {after:?}");
    assert!(after[1] < before[1], "the second went down: {before:?} to {after:?}");
}

#[test]
fn the_arrows_move_through_the_mixer_and_enter_and_escape_open_and_close_a_pill() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MIXER").click();
    h.run_steps(2);
    h.get_by_label("Mixer I/O").click();
    h.run_steps(2);
    // Right selects the first strip, then the next one.
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::ArrowRight);
    let second = h.state().session().unwrap().project().tracks.iter().filter(|t| !t.folder).nth(1).unwrap().id;
    assert_eq!(h.state().session().unwrap().selected_track(), Some(second));
    // The keys are on IN: Down goes to OUT, Up back; Enter opens IN's list, Escape closes it.
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::ArrowUp);
    key(&mut h, egui::Key::Enter);
    assert!(h.state().tablet_io_sheet_open(), "Enter opened the pill's list");
    assert!(h.query_by_label("Close I/O").is_some());
    key(&mut h, egui::Key::ArrowDown);
    key(&mut h, egui::Key::Escape);
    assert!(!h.state().tablet_io_sheet_open(), "Escape closed it");
}

#[test]
fn the_arrows_move_through_the_menu_page_and_enter_opens_a_page_of_settings() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    assert!(h.query_by_label("Back to the menu").is_none());
    key(&mut h, egui::Key::ArrowRight);
    key(&mut h, egui::Key::Enter);
    assert!(h.query_by_label("Back to the menu").is_some(), "Enter opened the second page of Settings");
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("Back to the menu").is_none(), "Escape went back to the menu page");
    assert!(h.query_by_label("TABLET MODE OFF").is_some());
}

/// The notes of the Keys track's clip in its second slot ("Chords 1").
fn chord_notes(h: &Harness<'static, App>) -> Vec<Note> {
    let p = h.state().session().unwrap().project();
    let keys = p.tracks.iter().find(|t| t.name == "Keys").unwrap().id;
    let column = p.launcher.columns.iter().find(|c| c.track == keys).unwrap();
    let clip = column.slots[1].clip.as_ref().unwrap();
    match &p.content(clip.content).unwrap().lanes[0].data {
        LaneData::Notes(notes) => notes.to_vec(),
        LaneData::Audio(_) => Vec::new(),
    }
}

fn selected_notes(h: &Harness<'static, App>) -> Vec<usize> {
    h.state().piano_roll().selected.iter().copied().collect()
}

#[test]
fn on_the_clip_page_the_d_pad_steps_through_the_notes_and_shift_moves_them() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("Track Keys").click();
    h.run_steps(2);
    h.get_by_label("CLIP").click();
    h.run_steps(2);
    // The clip page's CLIP stepper goes down the Keys track to its "Chords 1" slot.
    for _ in 0..2 {
        h.get_by_label("Clip page CLIP >").click();
        h.run_steps(3);
    }
    let notes = chord_notes(&h);
    assert!(notes.len() > 3, "{notes:?}");
    // Right takes the first note (in time, then from the lowest key), then the next one.
    key(&mut h, egui::Key::ArrowRight);
    let first = selected_notes(&h);
    assert_eq!(first.len(), 1, "one note selected: {first:?}");
    let at = notes[first[0]];
    // Up goes to a higher note, Down back to a lower one, Left back in time; no note moves.
    key(&mut h, egui::Key::ArrowUp);
    let up = selected_notes(&h);
    assert_eq!(up.len(), 1);
    assert!(notes[up[0]].key > at.key, "Up took a higher note: {:?} from {at:?}", notes[up[0]]);
    key(&mut h, egui::Key::ArrowDown);
    let down = selected_notes(&h);
    assert!(notes[down[0]].key < notes[up[0]].key, "Down took a lower note");
    assert_eq!(chord_notes(&h), notes, "stepping moves no note");
    // SHIFT (the game pad's lower-left button, as Shift) and Up moves the selected note a key up,
    // SHIFT and Right moves it later.
    let chosen = notes[down[0]];
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowUp);
    h.run_steps(3);
    let moved = chord_notes(&h);
    assert!(
        moved.iter().any(|n| n.key == chosen.key + 1 && n.time == chosen.time),
        "Shift+Up moved {chosen:?} a key up: {moved:?}"
    );
    h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    h.run_steps(3);
    let later = chord_notes(&h);
    assert!(
        later.iter().any(|n| n.key == chosen.key + 1 && n.time > chosen.time),
        "Shift+Right moved it later: {later:?}"
    );
}

#[test]
fn the_menu_page_s_system_tile_asks_for_the_system_s_settings_only_where_there_is_a_program() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    // Linux without SUHINA_SYSTEM_SETTINGS_CMD: no tile.
    h.state_mut().set_system_settings_available(false);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    assert!(h.query_by_label("System settings").is_none());
    h.get_by_label("MENU").click();
    h.run_steps(2);
    // With a program: the tile closes the menu page and asks the app once.
    h.state_mut().set_system_settings_available(true);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    h.get_by_label("System settings").click();
    h.run_steps(2);
    assert!(h.query_by_label("TABLET MODE OFF").is_none(), "the menu page closed");
    assert!(h.state_mut().take_system_settings_request());
    assert!(!h.state_mut().take_system_settings_request(), "asked once");
}

fn column_offset(h: &Harness<'static, App>) -> f32 {
    suhina_ui::detail::detail_view::tablet_column_offset(&h.ctx).unwrap()
}

/// On a short screen (EITR-X's 1920 by 1080 at 2.2 times) the clip page's column is taller than
/// the page: a swipe on it scrolls it and glides on, the wheel scrolls it, and it never scrolls
/// past what it holds.
#[test]
fn the_clip_page_s_column_scrolls_with_a_swipe_and_the_wheel() {
    let mut renderer = engine();
    let mut h = tablet_sized(&mut renderer, (1920.0, 1080.0));
    h.get_by_label("Track Keys").click();
    h.run_steps(2);
    h.get_by_label("CLIP").click();
    h.run_steps(2);
    // Down the Keys track to its "Chords 1" slot: a launcher clip, with its follow action.
    for _ in 0..2 {
        h.get_by_label("Clip page CLIP >").click();
        h.run_steps(3);
    }
    assert_eq!(column_offset(&h), 0.0, "the column starts at its top");
    // A swipe up from low on the column's left edge (where nothing takes a drag).
    let (from, to) = (egui::pos2(14.0, 700.0), egui::pos2(14.0, 500.0));
    h.hover_at(from);
    h.step();
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    for step in 1..=4 {
        h.hover_at(from + (to - from) * (step as f32 / 4.0));
        h.step();
    }
    let swiped = column_offset(&h);
    assert!(swiped > 50.0, "the swipe scrolled the column down: {swiped}");
    h.input_mut().events.push(egui::Event::PointerButton {
        pos: to,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
    h.step();
    let glided = column_offset(&h);
    assert!(glided >= swiped, "let go, it glides on: {glided} from {swiped}");
    // The wheel up brings it back to its top, and no further.
    h.hover_at(egui::pos2(60.0, 300.0));
    for _ in 0..20 {
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 200.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        });
        h.step();
    }
    h.run_steps(8);
    assert_eq!(column_offset(&h), 0.0, "the wheel scrolled it back to its top");
    // Far down with the wheel: it stops where its end shows.
    for _ in 0..40 {
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -400.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        });
        h.step();
    }
    h.run_steps(8);
    let end = column_offset(&h);
    assert!(end > swiped.min(100.0) && end < 2000.0, "stopped at the end: {end}");
    // While it does not fit, its scroll bar shows; a tap on its middle moves the thumb there.
    h.get_by_label("Clip column scroll bar").click();
    h.run_steps(3);
    let tapped = column_offset(&h);
    assert!(tapped > 0.0 && tapped < end, "the bar tapped in its middle: {tapped} (end {end})");
}
