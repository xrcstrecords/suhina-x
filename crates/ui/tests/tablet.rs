// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode (`docs/spec/tablet-mode.md`) on the demo project at the tablet's 1920 by 1080: the
//! deck's pads play the selected track, several fingers act at once, and the arrows, Enter and
//! Escape move through the mixer and the sheets.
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

/// A drop-down list on a page of Settings opens right under its field, zoomed like the page: it
/// once opened far to the bottom right, mostly off the screen, so Audio › Device showed no
/// devices.
#[test]
fn a_drop_down_on_a_page_of_settings_opens_under_its_field() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    h.get_by_label("Settings AUDIO").click();
    h.run_steps(2);
    // Down the page with the wheel until the Device row shows.
    h.hover_at(egui::pos2(900.0, 700.0));
    for _ in 0..40 {
        if h.query_by_label_contains("Device: ").is_some() {
            break;
        }
        h.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -60.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
        });
        h.step();
    }
    h.run_steps(2);
    let field = h.get_by_label_contains("Device: ");
    let at = field.rect();
    field.click_accesskit();
    h.run_steps(4);
    // Where the field and the list's first entry show on the screen: what egui gives them in their
    // layers' points, through their layers' zoom.
    let layers = h.ctx.memory(|m| m.areas().visible_layer_ids());
    let to_screen = |layer: &egui::LayerId| h.ctx.layer_transform_to_global(*layer).unwrap_or_default();
    let page = layers
        .iter()
        .filter(|l| l.order == egui::Order::Middle && to_screen(l).scaling > 1.0)
        .find(|l| !egui::Popup::is_id_open(&h.ctx, l.id))
        .expect("the settings page zoomed");
    let list = layers.iter().find(|l| egui::Popup::is_id_open(&h.ctx, l.id)).expect("the list open");
    let field = to_screen(page) * at;
    let entry = to_screen(list) * h.get_by_label("Default (none)").rect();
    assert!(
        entry.top() >= field.bottom() - 4.0 && entry.top() <= field.bottom() + field.height(),
        "the list under the field: field {field:?}, first entry {entry:?}"
    );
    assert!(
        (entry.left() - field.left()).abs() <= field.height(),
        "the list at the field's left: {field:?}, {entry:?}"
    );
    assert_eq!(to_screen(list).scaling, to_screen(page).scaling, "the list zoomed like the page");
}

/// The same on the start screen's Audio settings (no project open), where the owner met it.
#[test]
fn a_drop_down_in_the_start_screens_audio_settings_opens_under_its_field() {
    start_screen_audio_device_list(false);
}

/// egui keeps each layer's zoom in the memory the app saves with the window. A Device list last
/// shown zoomed on a page of tablet mode's menu came back zoomed the next run: on the start
/// screen it opened twice as big, to the bottom right of its field (eitr-x, 2026-12-03). The
/// first frame forgets those zooms.
#[test]
fn a_zoom_kept_from_the_last_run_does_not_move_the_start_screens_device_list() {
    start_screen_audio_device_list(true);
}

/// Opens Audio settings on the start screen in tablet mode, then its Device list, and checks the
/// list shows right under the field, as big as the dialog. With `restored`, the window starts
/// with the zoom the owner's eitr-x had saved for the list.
fn start_screen_audio_device_list(restored: bool) {
    for (size, ppp, zoom) in [((1920.0, 1080.0), 1.0, 100), ((1920.0, 1080.0), 1.0, 50), ((960.0, 540.0), 2.0, 100)] {
        let mut h = Harness::builder()
            .with_context_setup(move |ctx| {
                if restored {
                    let stale = egui::emath::TSTransform::new(egui::vec2(-643.0, -143.1), 2.2);
                    ctx.memory_mut(|m| {
                        for name in ["Device", "Driver", "Sample rate", "Input"] {
                            let list = egui::Id::unique(("audio-setting", name)).with("popup");
                            for order in [egui::Order::Foreground, egui::Order::Tooltip, egui::Order::Middle] {
                                m.to_global.insert(egui::LayerId::new(order, list), stale);
                            }
                        }
                    });
                }
            })
            .allow_missing_glyphs()
            .with_size(size)
            .with_pixels_per_point(ppp)
            .with_step_dt(0.25)
            .with_max_steps(4)
            .build_ui_state(|ui, app: &mut App| app.ui(ui), {
                let mut app = App::new();
                app.set_browser_open(false);
                app
            });
        theme::install(&h.ctx);
        let ctx = h.ctx.clone();
        let mut settings = h.state().settings().clone();
        settings.view.tablet.on = true;
        settings.zoom = zoom;
        h.state_mut().set_settings(&ctx, settings);
        h.run();
        let panel = h
            .ctx
            .memory(|m| m.areas().visible_layer_ids())
            .into_iter()
            .find(|l| {
                l.order == egui::Order::Middle && h.ctx.layer_transform_to_global(*l).is_some_and(|t| t.scaling > 1.0)
            })
            .unwrap();
        let button = h.ctx.layer_transform_to_global(panel).unwrap() * h.get_by_label("Audio settings").rect();
        h.hover_at(button.center());
        h.run_steps(2);
        for pressed in [true, false] {
            h.input_mut().events.push(egui::Event::PointerButton {
                pos: button.center(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.step();
        }
        h.run_steps(4);
        let field = h.get_by_label_contains("Device: ");
        let at = field.rect();
        field.click();
        h.run_steps(4);
        let layers = h.ctx.memory(|m| m.areas().visible_layer_ids());
        let to_screen = |layer: &egui::LayerId| h.ctx.layer_transform_to_global(*layer).unwrap_or_default();
        let list = layers.iter().find(|l| egui::Popup::is_id_open(&h.ctx, l.id)).expect("the list open");
        let dialog = layers.iter().find(|l| l.id == egui::Id::unique("settings-dialog")).expect("the dialog");
        let field = to_screen(dialog) * at;
        let entry = to_screen(list) * h.get_by_label("Default (none)").rect();
        assert!(
            entry.top() >= field.bottom() - 4.0 && entry.top() <= field.bottom() + field.height(),
            "{size:?}: the list under the field: field {field:?}, first entry {entry:?}"
        );
        assert!((entry.left() - field.left()).abs() <= field.height(), "{size:?}: {field:?}, {entry:?}");
        assert_eq!(to_screen(list).scaling, to_screen(dialog).scaling, "the list as big as the dialog");
        // The dialog's other lists the same: each right next to its field, as big as the dialog.
        let dialog = *dialog;
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        for name in ["Driver: ", "Sample rate: ", "Input: "] {
            let field = h.get_by_label_contains(name);
            let at = field.rect();
            field.click();
            h.run_steps(4);
            let layers = h.ctx.memory(|m| m.areas().visible_layer_ids());
            let to_screen = |layer: &egui::LayerId| h.ctx.layer_transform_to_global(*layer).unwrap_or_default();
            let list = layers
                .iter()
                .find(|l| egui::Popup::is_id_open(&h.ctx, l.id))
                .unwrap_or_else(|| panic!("{name}: the list open"));
            let field = to_screen(&dialog) * at;
            let shown = to_screen(list) * h.ctx.memory(|m| m.area_rect(list.id)).expect("the list's rect");
            // Under the field, or over it where the window has no room below.
            let under = shown.top() >= field.bottom() - 4.0 && shown.top() <= field.bottom() + field.height();
            let over = shown.bottom() <= field.top() + 4.0 && shown.bottom() >= field.top() - field.height();
            assert!(under || over, "{size:?} {name}: the list next to the field: field {field:?}, list {shown:?}");
            assert!((shown.left() - field.left()).abs() <= field.height(), "{size:?} {name}: {field:?}, {shown:?}");
            assert_eq!(to_screen(list).scaling, to_screen(&dialog).scaling, "{name}: the list as big as the dialog");
            h.key_press(egui::Key::Escape);
            h.run_steps(4);
        }
    }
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
    // SHIFT (or Shift held) and Up moves the selected note a key up,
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

/// Renders tablet mode's menu page, a page of Settings on it and the start screen to
/// `target/ui-snapshots/tablet-*.png`, for looking at:
/// `cargo test -p suhina-ui --test tablet -- --ignored`.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn render_the_menu_page_a_settings_page_and_the_start_screen() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-snapshots");
    std::fs::create_dir_all(&out).unwrap();
    let shot = |h: &mut Harness<'static, App>, name: &str| {
        h.remove_cursor();
        h.run_steps(4);
        let image = h.render().unwrap_or_else(|e| panic!("render failed: {e}"));
        image.save(out.join(format!("tablet-{name}.png"))).unwrap();
    };
    let mut renderer = engine();
    let mut h = rendered(&mut renderer, true, false);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    shot(&mut h, "menu");
    // One page after another, as a finger goes through them.
    for word in ["APPEARANCE", "AUDIO", "PROJECTS", "PLUG-INS", "KEYS", "THEMES", "LAUNCHER"] {
        h.get_by_label(&format!("Settings {word}")).click();
        h.run_steps(2);
        shot(&mut h, &format!("settings-{}", word.to_lowercase()));
        key(&mut h, egui::Key::Escape);
    }
    h.get_by_label("Menu Edit").click();
    h.run_steps(2);
    shot(&mut h, "menu-edit");
    // A small screen (half the points, twice the pixels): the pages zoom less, names never under
    // their controls.
    let mut h = rendered(&mut renderer, true, true);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    for word in ["MIDI", "AUDIO", "APPEARANCE"] {
        h.get_by_label(&format!("Settings {word}")).click();
        h.run_steps(2);
        shot(&mut h, &format!("settings-{}-small", word.to_lowercase()));
        key(&mut h, egui::Key::Escape);
    }
    let mut h = rendered(&mut renderer, false, false);
    shot(&mut h, "start");
    // Context menus at tablet mode's size: a track's and a clip's on the Launcher, a clip's on the
    // Arranger.
    let mut h = rendered(&mut renderer, true, false);
    for (label, name) in [("Track Bass", "context-track"), ("Select Walk on Bass (scene 2)", "context-clip")] {
        let at = h.get_by_label(label).rect().center();
        right_click(&mut h, at);
        shot(&mut h, name);
        key(&mut h, egui::Key::Escape);
    }
    h.get_by_label("ARRANGE").click();
    h.run_steps(3);
    let at = h.get_all_by_label_contains("Walk").next().unwrap().rect().center();
    right_click(&mut h, at);
    shot(&mut h, "context-arranger-clip");
}

/// The window at the tablet's size drawn by the GPU, tablet mode on; with a project open or at
/// the start, with none; `small`, 960 by 540 points at twice the pixels.
fn rendered(renderer: &mut Renderer, project: bool, small: bool) -> Harness<'static, App> {
    let mut app = App::new();
    app.set_browser_open(false);
    if project {
        let mut session = Session::new(demo_project());
        session.attach_player(suhina_session::Player::new(renderer.controller(), None));
        app.set_session(session, &[]);
    }
    let mut harness = Harness::builder()
        .allow_missing_glyphs()
        .with_size(if small { (960.0, 540.0) } else { (1920.0, 1080.0) })
        .with_pixels_per_point(if small { 2.0 } else { 1.0 })
        .with_step_dt(0.25)
        .with_max_steps(4)
        .wgpu()
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    theme::install(&harness.ctx);
    let ctx = harness.ctx.clone();
    let mut settings = harness.state().settings().clone();
    settings.view.tablet.on = true;
    settings.theme = "eitr-dotted".into();
    harness.state_mut().set_settings(&ctx, settings);
    harness.run();
    harness
}

/// B1: a page of Settings opened after another (the icons between them) shows its settings over
/// the sheet, not under it, and Escape on it goes back to the menu page, not to the page under it.
#[test]
fn a_second_page_of_settings_shows_over_the_sheet_and_escape_goes_back_to_the_menu_page() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    for (tile, setting) in [("Settings APPEARANCE", "Animations"), ("Settings AUDIO", "List the audio devices again")] {
        h.get_by_label(tile).click();
        h.run_steps(3);
        let sheet = egui::LayerId::new(egui::Order::Middle, egui::Id::unique("tablet-sheet"));
        let shown = h.get_by_label_contains(setting).rect();
        let on_top = h.ctx.layer_id_at(shown.center());
        assert_ne!(on_top, Some(sheet), "{tile}: {setting} is under the sheet");
        assert!(h.query_by_label("Back to the menu").is_some(), "{tile} opened");
        h.get_by_label("Back to the menu").click();
        h.run_steps(2);
        assert!(h.query_by_label("TABLET MODE OFF").is_some(), "BACK went to the menu page");
    }
    // Escape, with a setting's control last touched, goes back to the icons.
    h.get_by_label("Settings AUDIO").click();
    h.run_steps(3);
    h.get_by_label("List the audio devices again").click();
    h.run_steps(2);
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("Back to the menu").is_none(), "Escape left the page of Settings");
    assert!(h.query_by_label("TABLET MODE OFF").is_some(), "Escape went back to the menu page");
    // A menu's items are a level under the icons too.
    h.get_by_label("Menu Edit").click();
    h.run_steps(2);
    assert!(h.query_by_label("Settings AUDIO").is_none(), "the Edit menu's items took the pages' place");
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("TABLET MODE OFF").is_some(), "Escape stayed on the menu page");
    assert!(h.query_by_label("Settings AUDIO").is_some(), "Escape went back to the icons");
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("TABLET MODE OFF").is_none(), "Escape on the icons closes the menu page");
}

/// B1: with tablet mode on and no project open, the start screen is drawn at tablet mode's size,
/// as its dialogs are; off, at the mouse interface's.
#[test]
fn the_start_screen_takes_tablet_mode_s_size() {
    let width = |tablet: bool| {
        let mut h = Harness::builder()
            .allow_missing_glyphs()
            .with_size((1920.0, 1080.0))
            .with_step_dt(0.25)
            .with_max_steps(4)
            .build_ui_state(|ui, app: &mut App| app.ui(ui), App::new());
        theme::install(&h.ctx);
        let ctx = h.ctx.clone();
        let mut settings = h.state().settings().clone();
        settings.view.tablet.on = tablet;
        h.state_mut().set_settings(&ctx, settings);
        h.run_steps(4);
        assert!(h.state().start_panel_open());
        // The start panel's own layer, zoomed as tablet mode's sheets are.
        let layer = egui::LayerId::new(egui::Order::Middle, egui::Id::unique(("tablet-zoomed", "start-panel")));
        let scale = h.ctx.layer_transform_to_global(layer).map_or(1.0, |t| t.scaling);
        (h.get_by_label("New project").rect().width() * scale, h.query_by_label("File").is_some())
    };
    let ((mouse, menu_bar), (tablet, tablet_menu_bar)) = (width(false), width(true));
    assert!(tablet > mouse * 2.0, "New project is {tablet} wide in tablet mode, {mouse} without");
    assert!(menu_bar, "the mouse interface's start screen has its menu bar");
    assert!(!tablet_menu_bar, "tablet mode's start screen is the start panel alone");
}

/// B1 (eitr-x): on a smaller window the tablet start screen zooms less, so the recent projects keep
/// their list beside the audio card instead of vanishing under it.
#[test]
fn the_tablet_start_screen_keeps_its_project_list() {
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size((1100.0, 650.0))
        .with_step_dt(0.25)
        .with_max_steps(4)
        .build_ui_state(|ui, app: &mut App| app.ui(ui), App::new());
    theme::install(&h.ctx);
    let ctx = h.ctx.clone();
    let mut settings = h.state().settings().clone();
    settings.view.tablet.on = true;
    h.state_mut().set_settings(&ctx, settings);
    h.run_steps(4);
    assert!(h.state().start_panel_open());
    assert!(h.query_by_label("Recent projects").is_some(), "the start screen lost its Recent list");
}

/// B1: a menu's items on the menu page are rows as big as the pages of Settings show theirs.
#[test]
fn a_menu_s_items_are_big_rows() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("MENU").click();
    h.run_steps(2);
    h.get_by_label("Menu Edit").click();
    h.run_steps(2);
    let undo = h.get_by_label_contains("Undo").rect();
    assert!(undo.height() >= 50.0 && undo.width() >= 600.0, "Undo's row is {undo:?}");
}

/// The clip page with the Keys track's "Chords 1" clip shown.
fn clip_page_with_a_clip(h: &mut Harness<'static, App>) {
    h.get_by_label("Track Keys").click();
    h.run_steps(2);
    h.get_by_label("CLIP").click();
    h.run_steps(2);
    for _ in 0..2 {
        h.get_by_label("Clip page CLIP >").click();
        h.run_steps(3);
    }
}

fn click_at(h: &mut Harness<'static, App>, pos: egui::Pos2) {
    let input = h.input_mut();
    input.events.push(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        input.events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
}

/// The clip page's two folds are named apart: the strip's folds the clip's column, the middle
/// bar's the deck. Both worked only with no clip shown: they had one id, and the one drawn last
/// took the clicks.
#[test]
fn both_fold_buttons_of_the_clip_page_work_with_a_clip_shown() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    clip_page_with_a_clip(&mut h);
    let page = suhina_ui::settings::tablet_settings::Page::Clip;
    assert!(h.query_by_label("Pad C1").is_some(), "the deck shows");
    // The middle bar's FOLD folds the deck, and the page takes its room.
    let before = h.get_by_label("Fold the clip column").rect();
    let deck = h.get_by_label("Fold the deck").rect().center();
    click_at(&mut h, deck);
    h.run_steps(3);
    assert!(h.state().settings().view.tablet.is_folded(page), "the deck folded");
    assert!(h.query_by_label("Pad C1").is_none(), "no deck");
    assert_eq!(h.get_by_label("Fold the clip column").rect(), before, "the strip stays");
    h.get_by_label("Open the deck").click();
    h.run_steps(3);
    assert!(!h.state().settings().view.tablet.is_folded(page), "the deck is back");
    h.get_by_label("Fold the deck").click();
    h.run_steps(3);
    assert!(h.state().settings().view.tablet.is_folded(page), "folded again");
    // The strip's FOLD folds the clip's column, and back.
    let column = h.get_by_label("Fold the clip column").rect().center();
    click_at(&mut h, column);
    h.run_steps(3);
    assert!(h.query_all_by_label("Unfold the clip column").next().is_some(), "the column folded");
    click_at(&mut h, column);
    h.run_steps(3);
    assert!(h.query_by_label("Fold the clip column").is_some(), "the column is back");
}

/// The keyboard's focus: egui's focused control, and its label for readers and tests.
fn focused(h: &Harness<'static, App>) -> Option<(egui::Id, String)> {
    let id = h.ctx.memory(|m| m.focused())?;
    let label = h
        .query_all_by(|n| n.is_focused())
        .next()
        .map(|n| format!("{n:?}"))
        .and_then(|debug| debug.split("label: \"").nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned))
        .unwrap_or_default();
    Some((id, label))
}

fn open_settings_page(h: &mut Harness<'static, App>, word: &str) {
    h.get_by_label("MENU").click();
    h.run_steps(2);
    h.get_by_label(&format!("Settings {word}")).click();
    h.run_steps(3);
}

#[test]
fn on_a_page_of_settings_the_arrows_walk_the_controls_and_enter_opens_the_plug_in_manager() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    open_settings_page(&mut h, "PLUG-INS");
    assert!(h.query_by_label("Back to the menu").is_some());
    // The first arrow takes the page's first control; Down goes on row by row, Up back.
    key(&mut h, egui::Key::ArrowDown);
    let first = focused(&h).expect("a control of the page has the keys");
    key(&mut h, egui::Key::ArrowDown);
    let second = focused(&h).expect("still on the page");
    assert_ne!(first.0, second.0, "Down moved on");
    key(&mut h, egui::Key::ArrowUp);
    assert_eq!(focused(&h).map(|f| f.0), Some(first.0), "Up came back");
    // Down to Manage plug-ins, and Enter opens the plug-in manager on the sheet.
    for _ in 0..40 {
        if focused(&h).is_some_and(|f| f.1 == "Open the plug-in manager") {
            break;
        }
        key(&mut h, egui::Key::ArrowDown);
    }
    assert_eq!(focused(&h).map(|f| f.1), Some("Open the plug-in manager".to_owned()));
    key(&mut h, egui::Key::Enter);
    assert!(h.query_by_label("Find a plug-in").is_some(), "Enter opened the plug-in manager");
    assert!(h.query_by_label("Back to the menu").is_some(), "on the same sheet");
    // Escape goes back to the page, then to the menu.
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("Find a plug-in").is_none(), "Escape closed the manager");
    assert!(h.query_by_label("Open the plug-in manager").is_some(), "back on the Plug-ins page");
    key(&mut h, egui::Key::Escape);
    assert!(h.query_by_label("Back to the menu").is_none(), "then to the menu page");
}

#[test]
fn manage_plug_ins_opens_the_plug_in_manager_on_the_settings_sheet() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    open_settings_page(&mut h, "PLUG-INS");
    // The page is zoomed on a layer of its own: readers' rects are its unzoomed ones.
    h.get_by_label("Open the plug-in manager").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Find a plug-in").is_some(), "the manager shows");
    // BACK goes to the page, not the menu.
    h.get_by_label("Back to the menu").click_accesskit();
    h.run_steps(3);
    assert!(h.query_by_label("Open the plug-in manager").is_some());
}

#[test]
fn the_project_sheet_has_open_new_save_save_as_rename_and_delete() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("Project").click();
    h.run_steps(3);
    for name in ["Project Open", "Project New", "Project Save", "Project Save as", "Project Rename", "Project Delete"] {
        assert!(h.query_by_label(name).is_some(), "{name}");
    }
    // The demo project has no file: Rename and Delete have nothing to act on.
    for name in ["Project Delete", "Project Rename"] {
        assert!(h.query_all_by(|n| n.label().as_deref() == Some(name) && n.is_disabled()).next().is_some(), "{name}");
    }
}

/// Each page of tablet mode, left alone with nothing playing, stops asking for frames: an idle
/// window draws nothing (B4, a laggy interface on eitr-x).
#[test]
fn an_idle_tablet_page_asks_for_no_frames() {
    let mut renderer = engine();
    for size in [(1920.0, 1080.0), (1010.0, 568.0)] {
        let mut h = tablet_sized(&mut renderer, size);
        for _ in 0..6 {
            h.step();
        }
        let mut left = 0;
        for _ in 0..20 {
            if !h.ctx.has_requested_repaint() {
                break;
            }
            h.step();
            left += 1;
        }
        assert!(!h.ctx.has_requested_repaint(), "{size:?}: still asks for frames after {left} more");
    }
}

/// The DEVICE page's + DEVICE opens the browser, as the mixer's does, not Quick add (owner
/// 2026-12-03); with the browser already open it stays open.
#[test]
fn the_device_page_s_add_device_button_opens_the_browser() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("Track Keys").click();
    h.run_steps(2);
    h.get_by_label("DEVICE").click();
    h.run_steps(2);
    assert!(!h.state().settings().browser_open, "the browser starts closed");
    h.get_by_label("+ DEVICE").click();
    h.run_steps(2);
    assert!(h.state().settings().browser_open, "+ DEVICE opens the browser");
    assert!(!h.state().quick_add_open(), "+ DEVICE does not open Quick add");
    h.get_by_label("+ DEVICE").click();
    h.run_steps(2);
    assert!(h.state().settings().browser_open, "a second tap leaves the browser open");
}

/// A right click (a long press on the touch screen) at `pos`.
fn right_click(h: &mut Harness<'static, App>, pos: egui::Pos2) {
    h.hover_at(pos);
    h.step();
    for pressed in [true, false] {
        h.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(4);
}

/// The open egui menu or list's layer, its zoom and where it shows on the screen.
fn open_menu(h: &Harness<'static, App>) -> (egui::LayerId, f32, egui::Rect) {
    let layers = h.ctx.memory(|m| m.areas().visible_layer_ids());
    let menu = layers.into_iter().find(|l| egui::Popup::is_id_open(&h.ctx, l.id)).expect("a menu open");
    let transform = h.ctx.layer_transform_to_global(menu).unwrap_or_default();
    let rect = h.ctx.memory(|m| m.area_rect(menu.id)).expect("the menu's rect");
    (menu, transform.scaling, transform * rect)
}

/// The owner (12-03): context menus in tablet mode were drawn at the mouse interface's size. A
/// clip's and a track's menu on the Launcher, and a clip's on the Arranger, come up zoomed as the
/// dialogs are, next to where they were opened and whole on the screen; a submenu takes the same
/// zoom, not twice it.
#[test]
fn context_menus_take_tablet_mode_s_size() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    let screen = h.ctx.content_rect();
    let check = |h: &mut Harness<'static, App>, label: &str| {
        let at = h.get_all_by_label_contains(label).next().unwrap_or_else(|| panic!("{label}")).rect().center();
        right_click(h, at);
        let (_, zoom, shown) = open_menu(h);
        assert!((zoom - suhina_ui::kit::dialog::TABLET_ZOOM).abs() < 0.01, "{label}: zoom {zoom}");
        assert!(screen.expand(1.0).contains_rect(shown), "{label}: on the screen: {shown:?}");
        assert!(shown.expand(shown.width()).contains(at), "{label}: near where it opened: {shown:?} {at:?}");
        key(h, egui::Key::Escape);
        h.run_steps(2);
    };
    check(&mut h, "Select Walk on Bass (scene 2)");
    check(&mut h, "Track Bass");
    h.get_by_label("ARRANGE").click();
    h.run_steps(3);
    check(&mut h, "Walk");
}
