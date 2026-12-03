// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's DEVICE page (`docs/spec/tablet-mode.md` › Pages › Device): tiles the page's
//! height, touch-size parameters, long-press menus, swipes between parameter pages and devices,
//! and macro learn (`docs/spec/device-groups.md` › Macros).
#![allow(clippy::unwrap_used)] // test helpers outside #[test] functions

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use suhina_engine::model::*;
use suhina_engine::{AudioPool, Renderer};
use suhina_session::Session;
use suhina_ui::{App, kit::theme};

/// One audio track: a group holding an overdrive and a compressor, then an EQ.
fn project() -> Project {
    let branch = Branch {
        devices: vec![
            Device::new("Overdrive", DeviceKind::Builtin("overdrive".into())),
            Device::new("Compressor", DeviceKind::Builtin("compressor".into())),
        ],
        ..Branch::new("A")
    };
    Project {
        tracks: vec![Track {
            content: ContentKinds { notes: false, audio: true },
            channel: Some(ChannelId(1)),
            ..Track::new(TrackId(1), "Drums")
        }],
        channels: vec![Channel {
            devices: vec![
                Device::group("Crush", DeviceGroup::with_branches(vec![branch])),
                Device::new("Delay", DeviceKind::Builtin("delay".into())),
            ],
            ..Channel::new(ChannelId(1), "C1")
        }],
        ..Project::default()
    }
}

fn engine() -> Renderer {
    Renderer::stopped(&project(), &AudioPool::new(), 48_000, suhina_session::devices()).unwrap()
}

/// The window at the tablet's 1920 by 1080, tablet mode on, on the DEVICE page; `gpu` draws it.
fn device_page(renderer: &mut Renderer, gpu: bool) -> Harness<'static, App> {
    device_page_of(renderer, gpu, if gpu { 880.0 } else { 1080.0 })
}

/// [`device_page`] in a window `height` tall.
fn device_page_of(renderer: &mut Renderer, gpu: bool, height: f32) -> Harness<'static, App> {
    let mut session = Session::new(project());
    session.attach_player(suhina_session::Player::new(renderer.controller(), None));
    let mut app = App::new();
    app.set_browser_open(false);
    app.set_session(session, &[]);
    let builder =
        Harness::builder().allow_missing_glyphs().with_size((1920.0, height)).with_step_dt(0.25).with_max_steps(4);
    let builder = if gpu { builder.wgpu() } else { builder };
    let mut h = builder.build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    theme::install(&h.ctx);
    let ctx = h.ctx.clone();
    let mut settings = h.state().settings().clone();
    settings.view.tablet.on = true;
    settings.theme = "eitr-dotted".into();
    h.state_mut().set_settings(&ctx, settings);
    h.run();
    h.get_by_label("TRACK >").click();
    h.run_steps(2);
    h.get_by_label("DEVICE").click();
    h.run_steps(3);
    h
}

/// Renders the DEVICE page to `target/ui-snapshots/tablet-device-*.png`, for looking at:
/// `cargo test -p suhina-ui --test main tablet_device -- --ignored`.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn render_the_device_page() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ui-snapshots");
    std::fs::create_dir_all(&out).unwrap();
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, true);
    h.remove_cursor();
    h.run_steps(4);
    h.render().unwrap().save(out.join("tablet-device-page.png")).unwrap();
}

fn finger(h: &mut Harness<'static, App>, phase: egui::TouchPhase, pos: egui::Pos2) {
    let events = &mut h.input_mut().events;
    events.push(egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos,
        force: None,
    });
    events.push(egui::Event::PointerMoved(pos));
    match phase {
        egui::TouchPhase::Start => events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }),
        egui::TouchPhase::End => events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }),
        _ => {}
    }
}

/// A finger from `from` to `to` in `steps` frames, then lifted.
fn drag(h: &mut Harness<'static, App>, from: egui::Pos2, to: egui::Pos2, steps: usize) {
    finger(h, egui::TouchPhase::Start, from);
    h.step();
    for i in 1..=steps {
        let at = from + (to - from) * (i as f32 / steps as f32);
        finger(h, egui::TouchPhase::Move, at);
        h.step();
    }
    finger(h, egui::TouchPhase::End, to);
    h.step();
    h.run_steps(2);
}

fn project_of(h: &Harness<'static, App>) -> Project {
    h.state().session().unwrap().project().clone()
}

fn group_of(p: &Project) -> DeviceGroup {
    p.channels[0].devices[0].as_group().cloned().unwrap()
}

fn param(p: &Project, path: &[usize], id: &str) -> Option<f64> {
    device_at(&p.channels[0].devices, path)?.params.iter().rev().find(|x| x.id == id).map(|x| x.value)
}

#[test]
fn the_tiles_fill_the_pages_height_and_their_knobs_are_finger_size() {
    let mut renderer = engine();
    let h = device_page(&mut renderer, false);
    let page = h.get_by_label("+ DEVICE").rect().bottom();
    let drive = h.get_by_label("Drive").rect();
    let macro_one = h.get_by_label("Macro 1").rect();
    let pads = h.get_by_label("PADS").rect().top();
    assert!(drive.height() >= 150.0 && drive.width() >= 100.0, "a knob a finger turns: {drive:?}");
    assert!(macro_one.height() >= 100.0, "a macro's knob: {macro_one:?}");
    // Two rows of knobs take the page from its row to the middle bar.
    let release = h.get_by_label("Release").rect();
    assert!(release.bottom() > pads - 120.0 && drive.top() < page + 120.0, "{drive:?} {release:?} {page} {pads}");
}

#[test]
fn a_long_press_on_a_parameter_opens_its_menu_with_map_to_macro() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    let at = h.get_by_label("Drive").rect().center();
    finger(&mut h, egui::TouchPhase::Start, at);
    h.step();
    // Held still past a click's time.
    for _ in 0..5 {
        finger(&mut h, egui::TouchPhase::Move, at);
        h.step();
    }
    finger(&mut h, egui::TouchPhase::End, at);
    h.run_steps(2);
    assert!(h.query_by_label("Map to macro").is_some(), "the long press opened the parameter's menu");
    let before = param(&project_of(&h), &[0, 0, 0], "drive");
    assert_eq!(before, None, "holding the knob still did not move it");
}

/// A long press on a tile's name opens the device's own menu: Group, Remove device and the rest.
/// The owner (12-03): a parameter's long-press menu came up big, but its submenu Map to macro ▸
/// Macro 1 … 8 at the mouse interface's size. Every menu open, the submenu too, is zoomed as the
/// first one is, and shows whole on the screen.
#[test]
fn a_submenu_takes_its_menus_tablet_size() {
    let mut renderer = engine();
    let mut h = device_page_of(&mut renderer, false, 760.0);
    let screen = h.ctx.content_rect();
    let at = h.get_all_by_label("Drive").next().expect("Drive").rect().center();
    finger(&mut h, egui::TouchPhase::Start, at);
    h.step();
    for _ in 0..5 {
        finger(&mut h, egui::TouchPhase::Move, at);
        h.step();
    }
    finger(&mut h, egui::TouchPhase::End, at);
    h.run_steps(3);
    let entry = h.get_all_by_label("Map to macro").last().expect("Map to macro").rect().center();
    h.hover_at(entry);
    h.run_steps(4);
    assert!(h.get_all_by_label("Macro 8").count() >= 2, "the submenu is open");
    let layers = h.ctx.memory(|m| m.areas().visible_layer_ids());
    let menus: Vec<_> = layers
        .into_iter()
        .filter(|l| l.order != egui::Order::Background)
        .filter_map(|l| Some((l, h.ctx.memory(|m| m.area_rect(l.id))?)))
        .filter(|(l, _)| l.order == egui::Order::Foreground || l.order == egui::Order::Tooltip)
        .collect();
    assert!(menus.len() >= 2, "the menu and its submenu: {menus:?}");
    for (layer, rect) in menus {
        let t = h.ctx.layer_transform_to_global(layer).unwrap_or_default();
        assert!(t.scaling > 1.5, "{layer:?} zoomed for fingers: {}", t.scaling);
        assert!(screen.expand(1.0).contains_rect(t * rect), "{layer:?} on the screen: {:?}", t * rect);
    }
}

#[test]
fn a_long_press_on_a_tiles_name_opens_the_device_menu() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    let at = h.get_by_label("Device Compressor").rect().center();
    finger(&mut h, egui::TouchPhase::Start, at);
    h.step();
    for _ in 0..5 {
        finger(&mut h, egui::TouchPhase::Move, at);
        h.step();
    }
    finger(&mut h, egui::TouchPhase::End, at);
    h.run_steps(2);
    assert!(h.query_by_label_contains("Group").is_some(), "the device's menu offers Group");
    assert!(h.query_by_label_contains("Remove device").is_some());
}

#[test]
fn a_swipe_turns_a_tiles_pages_and_the_chain_without_moving_a_knob() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    let before = project_of(&h);
    // The compressor has twelve parameters: two pages. A swipe from its Threshold knob shows the second.
    let threshold = h.get_by_label("Threshold").rect().center();
    drag(&mut h, threshold, threshold - egui::vec2(220.0, 10.0), 6);
    assert!(h.query_by_label("Threshold").is_none(), "the tile's second page shows");
    assert!(h.query_by_label("Input").is_none());
    assert_eq!(project_of(&h), before, "the swipe moved no knob");
    // A swipe on the page under the tiles moves along the chain: the Delay comes into view.
    assert!(h.query_by_label("DEVICES 1-3 / 4").is_some());
    let under = h.get_by_label_contains("DEVICES ").rect().center();
    drag(&mut h, under, under - egui::vec2(300.0, 0.0), 6);
    assert!(h.query_by_label("DEVICES 2-4 / 4").is_some(), "the delay's tile shows after the swipe");
    // And back.
    drag(&mut h, under, under + egui::vec2(300.0, 0.0), 6);
    assert!(h.query_by_label("DEVICES 1-3 / 4").is_some());
    assert_eq!(project_of(&h), before);
}

#[test]
fn up_and_down_on_a_knob_turns_it() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    let drive = h.get_by_label("Drive").rect().center();
    drag(&mut h, drive, drive - egui::vec2(0.0, 120.0), 6);
    let moved = param(&project_of(&h), &[0, 0, 0], "drive").expect("the drive was set");
    assert!(moved > 0.5, "{moved}");
}

#[test]
fn map_then_a_turned_knob_maps_it_to_the_macro_and_a_second_tap_cancels() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    h.get_by_label("MAP Macro 2 of Crush").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("MOVE A PARAMETER TO MAP TO MACRO 2").is_some(), "the hint shows");
    // A second tap cancels.
    h.get_by_label("MAP Macro 2 of Crush").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("MOVE A PARAMETER").is_none());
    h.get_by_label("MAP Macro 2 of Crush").click();
    h.run_steps(2);
    let tone = h.get_by_label("Tone").rect().center();
    drag(&mut h, tone, tone - egui::vec2(0.0, 80.0), 4);
    let group = group_of(&project_of(&h));
    assert_eq!(group.macros[1].mappings.len(), 1, "{:?}", group.macros[1]);
    assert_eq!(group.macros[1].mappings[0].param, "tone");
    assert!(h.query_by_label_contains("MOVE A PARAMETER").is_none(), "learn is done");
    // One parameter only: the next turn of another knob maps nothing.
    let drive = h.get_by_label("Drive").rect().center();
    drag(&mut h, drive, drive - egui::vec2(0.0, 80.0), 4);
    assert_eq!(group_of(&project_of(&h)).macros.iter().map(|m| m.mappings.len()).sum::<usize>(), 1);
}

/// On a short page (the deck and its rows under it, as on eitr-x) a macro's knob still takes its
/// cell's height, and its MAP sits inside the knob's cell, big enough for a finger.
#[test]
fn a_short_pages_macros_are_big_knobs_with_map_in_their_foot() {
    let mut renderer = engine();
    let mut h = device_page_of(&mut renderer, false, 760.0);
    h.get_by_label("Device Overdrive").click();
    h.run_steps(2);
    let knob = h.get_by_label("Macro 1").rect();
    let map = h.get_by_label("MAP Macro 1 of Crush").rect();
    assert!(knob.height() >= 125.0, "a big macro knob: {knob:?}");
    assert!(knob.contains_rect(map), "MAP in the knob's cell: {map:?} {knob:?}");
    assert!(map.height() >= 30.0 && map.width() >= 64.0, "MAP a finger hits: {map:?}");
    h.get_by_label("MAP Macro 1 of Crush").click();
    h.run_steps(2);
    assert!(h.query_by_label_contains("MOVE A PARAMETER TO MAP TO MACRO 1").is_some(), "MAP still answers");
}

/// MAP answers a finger's tap as it does a click (on eitr-x it did not at first).
#[test]
fn map_answers_a_finger_tap() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    // The Overdrive inside the group picked first, as on the box.
    let od = h.get_by_label("Device Overdrive").rect().center();
    finger(&mut h, egui::TouchPhase::Start, od);
    h.step();
    finger(&mut h, egui::TouchPhase::End, od);
    h.run_steps(2);
    let at = h.get_by_label("MAP Macro 1 of Crush").rect().center();
    finger(&mut h, egui::TouchPhase::Start, at);
    h.step();
    finger(&mut h, egui::TouchPhase::End, at);
    h.run_steps(2);
    assert!(h.query_by_label_contains("MOVE A PARAMETER TO MAP TO MACRO 1").is_some(), "the tap turned MAP on");
}

#[test]
fn a_folded_group_is_one_tile_and_its_devices_keep_their_own_folds() {
    let mut renderer = engine();
    let mut h = device_page(&mut renderer, false);
    assert!(h.query_by_label_contains("DEVICES 1-3 / 4").is_some());
    // The overdrive folded on its own, then the group.
    let run = |h: &mut Harness<'static, App>, device: &str, collapsed: bool| {
        let action = suhina_ui::kit::widgets::Action::new(
            "device.setCollapsed",
            serde_json::json!({ "track": 1, "device": device, "collapsed": collapsed }),
        );
        h.state_mut().run(&action);
        h.run_steps(2);
    };
    run(&mut h, "0/0/0", true);
    run(&mut h, "0", true);
    assert!(h.query_by_label("Drive").is_none() && h.query_by_label("Threshold").is_none());
    assert!(h.query_by_label_contains("/ 2").is_some(), "the group and the delay: two tiles");
    run(&mut h, "0", false);
    assert!(h.query_by_label("Threshold").is_some(), "the compressor shows again");
    assert!(h.query_by_label("Drive").is_none(), "the overdrive is still folded");
    assert!(project_of(&h).collapsed_devices.len() == 1);
}
