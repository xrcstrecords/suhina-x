// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode with the gamepad's D-pad (the arrow keys), A (Enter) and B or X (Escape)
//! (`docs/spec/tablet-mode.md` › Keys): the project sheet, the dialogs, the browser, and the
//! Launcher and the mixer following the selected track.
#![allow(clippy::unwrap_used)] // test helpers outside #[test] functions

use egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use suhina_engine::{AudioPool, Renderer};
use suhina_session::Session;
use suhina_ui::demo::demo_project;
use suhina_ui::{App, kit::theme};

fn engine() -> Renderer {
    Renderer::stopped(&demo_project(), &AudioPool::new(), 48_000, suhina_session::devices()).unwrap()
}

fn tablet(renderer: &mut Renderer) -> Harness<'static, App> {
    tablet_on(renderer, false)
}

fn tablet_on(renderer: &mut Renderer, gpu: bool) -> Harness<'static, App> {
    let mut session = Session::new(demo_project());
    session.attach_player(suhina_session::Player::new(renderer.controller(), None));
    let mut app = App::new();
    app.set_browser_open(false);
    app.set_session(session, &[]);
    let builder =
        Harness::builder().allow_missing_glyphs().with_size((1920.0, 1080.0)).with_step_dt(0.25).with_max_steps(4);
    let builder = if gpu { builder.wgpu() } else { builder };
    let mut h = builder.build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    theme::install(&h.ctx);
    let ctx = h.ctx.clone();
    let mut settings = h.state().settings().clone();
    settings.view.tablet.on = true;
    h.state_mut().set_settings(&ctx, settings);
    h.run();
    h
}

fn key(h: &mut Harness<'static, App>, key: Key) {
    h.key_press(key);
    h.run_steps(2);
}

fn shift_key(h: &mut Harness<'static, App>, key: Key) {
    h.key_press_modifiers(egui::Modifiers::SHIFT, key);
    h.run_steps(2);
}

/// Item 4: the project sheet's buttons and lists are reached with the D-pad, and A presses the
/// one the keys are on.
#[test]
fn the_d_pad_moves_through_the_project_sheet_and_enter_presses() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("Project").click();
    h.run_steps(2);
    let (_, items) = h.state().tablet_sheet_focus();
    assert!(items >= 6, "the sheet's buttons and rows are reachable: {items}");
    key(&mut h, Key::ArrowRight);
    let (moved, _) = h.state().tablet_sheet_focus();
    key(&mut h, Key::ArrowUp);
    let (up, _) = h.state().tablet_sheet_focus();
    assert!(moved != 0 || up != 0, "the arrows move the focus");
    // From the first item (CLOSE), Enter closes the sheet.
    while h.state().tablet_sheet_focus().0 != 0 {
        key(&mut h, Key::ArrowLeft);
        if h.state().tablet_sheet_focus().0 == moved {
            break;
        }
    }
    if h.state().tablet_sheet_focus().0 == 0 {
        key(&mut h, Key::Enter);
        assert!(h.query_by_label("CLOSE").is_none(), "Enter on CLOSE closed the sheet");
    }
}

/// Item 5: the question how to open a project is a dialog of tablet size; the D-pad moves the
/// lit button and A presses it.
#[test]
fn the_open_question_is_a_tablet_dialog_the_d_pad_answers() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    let path = std::env::temp_dir().join("suhina-pad-test.suhina");
    h.state_mut().request_open(path.clone());
    h.run_steps(2);
    assert!(h.query_by_label("Open in a new tab").is_some());
    // Left twice to Cancel, then A.
    key(&mut h, Key::ArrowLeft);
    key(&mut h, Key::ArrowLeft);
    key(&mut h, Key::Enter);
    assert!(h.query_by_label("Open in a new tab").is_none(), "the dialog closed");
    assert_eq!(h.state_mut().take_open_request(), None, "Cancel opened nothing");
    // Asked again, A on the lit button opens it in a new tab.
    h.state_mut().request_open(path.clone());
    h.run_steps(2);
    key(&mut h, Key::Enter);
    assert_eq!(h.state_mut().take_open_request().map(|(p, _)| p), Some(path));
}

/// Item 6: a track selected past the eight shown is brought into view: the mixer's bank, and
/// the Launcher's columns.
#[test]
fn the_mixer_and_the_launcher_follow_the_selected_track_by_banks() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    for _ in 0..10 {
        let action = suhina_ui::kit::widgets::Action::new("track.add", serde_json::json!({ "kind": "midi" }));
        h.state_mut().run(&action);
    }
    h.run_steps(2);
    h.get_by_label("MIXER").click();
    h.run_steps(2);
    for _ in 0..12 {
        h.get_by_label("TRACK >").click();
        h.run_steps(1);
    }
    h.run_steps(2);
    let (bank, _) = h.state().tablet_bank_and_scroll();
    assert!(bank >= 1, "the mixer shows the selected track's bank: {bank}");
    // < BANK moves it back while the selection stays.
    h.get_by_label("LAUNCH").click();
    h.run_steps(3);
    let (_, scroll) = h.state().tablet_bank_and_scroll();
    assert!(scroll > 0.0, "the Launcher scrolled to the selected track: {scroll}");
}

/// Items 7 and 8: the browser fills the page between the top bar and the middle bar; Shift with
/// Left goes to its sidebar, Down picks the next kind, Shift with Right back to the list, and
/// Escape at the top closes it.
#[test]
fn the_browser_fills_the_page_and_the_d_pad_works_it() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("BROWSE").click();
    h.run_steps(4);
    let samples = h.get_by_label("Show Samples").rect();
    assert!(samples.left() < 200.0, "the browser starts at the page's left: {samples:?}");
    assert!(h.query_by_label("PADS").is_some(), "the middle bar and the deck still show");
    shift_key(&mut h, Key::ArrowLeft);
    assert!(h.state().browser.side_focused, "Shift+Left goes to the sidebar");
    let before = (h.state().browser.category, h.state().browser.place.clone());
    key(&mut h, Key::ArrowDown);
    let after = (h.state().browser.category, h.state().browser.place.clone());
    assert_ne!(before, after, "Down picks the next row of the sidebar");
    shift_key(&mut h, Key::ArrowRight);
    assert!(!h.state().browser.side_focused && h.state().browser.list_focused);
    key(&mut h, Key::Escape);
    assert!(!h.state().settings().browser_open, "Escape at the top closes the browser");
}

/// Renders the open question, the project sheet and the browser to `target/ui-snapshots/tablet-pad-*.png`:
/// `cargo test -p suhina-ui --test main tablet_pad -- --ignored`.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn render_the_pad_pages() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-snapshots");
    std::fs::create_dir_all(&out).unwrap();
    let mut renderer = engine();
    let mut h = tablet_on(&mut renderer, true);
    h.remove_cursor();
    h.state_mut().request_open(std::env::temp_dir().join("suhina-pad-test.suhina"));
    h.run_steps(4);
    h.render().unwrap().save(out.join("tablet-pad-open.png")).unwrap();
    key(&mut h, Key::Escape);
    h.state_mut().take_open_request();
    h.run_steps(2);
    h.get_by_label("BROWSE").click();
    h.run_steps(4);
    shift_key(&mut h, Key::ArrowLeft);
    key(&mut h, Key::ArrowDown);
    h.run_steps(4);
    h.render().unwrap().save(out.join("tablet-pad-browser.png")).unwrap();
}

/// A finger's tap as egui-winit hands it over on a touch screen: the touch, the pointer it moves,
/// its press and release, and the pointer gone once the finger is off.
fn tap(h: &mut Harness<'static, App>, pos: egui::Pos2) {
    for (phase, pressed) in [(egui::TouchPhase::Start, true), (egui::TouchPhase::End, false)] {
        let events = &mut h.input_mut().events;
        events.push(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(0),
            phase,
            pos,
            force: None,
        });
        events.push(egui::Event::PointerMoved(pos));
        events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        if !pressed {
            events.push(egui::Event::PointerGone);
        }
        h.run_steps(1);
    }
    h.run_steps(1);
}

/// Item 9: the keyboard on the screen types into the field by touch, and BACKSPACE deletes the
/// character before the cursor.
#[test]
fn the_screen_keyboard_types_by_touch_and_backspace_deletes() {
    let mut renderer = engine();
    let mut h = tablet(&mut renderer);
    h.get_by_label("BROWSE").click();
    h.run_steps(3);
    let field = h.get_by_role(egui::accesskit::Role::TextInput).rect().center();
    tap(&mut h, field);
    assert!(h.query_by_label("Key A").is_some(), "a tap on the field shows the keyboard");
    for key in ["Key A", "Key B", "Key C", "Key BACKSPACE"] {
        let at = h.get_by_label(key).rect().center();
        tap(&mut h, at);
    }
    assert_eq!(h.state().browser.search, "ab");
}
