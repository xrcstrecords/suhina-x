// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_project_display_counts_bars_beats_and_sixteenths_from_one() {
    assert_eq!(position_text(0.0, 120.0, 4, 4), ("1.1.1".to_owned(), "0:00".to_owned()));
    // Bar 3, beat 2, the third sixteenth: 8 + 1 + 0.5 beats.
    assert_eq!(position_text(9.5, 120.0, 4, 4).0, "3.2.3");
    // 90 beats at 60 BPM are a minute and a half.
    assert_eq!(position_text(90.0, 60.0, 4, 4).1, "1:30");
    // In 6/8 a bar is three quarter notes, counted in eighths.
    assert_eq!(position_text(3.0, 120.0, 6, 8).0, "2.1.1");
    assert_eq!(position_text(3.5, 120.0, 6, 8).0, "2.2.1");
}

#[test]
fn the_project_display_shows_the_start_for_a_position_that_is_not_a_number() {
    assert_eq!(position_text(f64::NAN, 0.0, 0, 0), ("1.1.1".to_owned(), "0:00".to_owned()));
    assert_eq!(position_text(-4.0, 120.0, 4, 4).0, "1.1.1");
}

#[test]
fn a_bar_lays_its_buttons_out_from_both_sides_and_leaves_the_rest_between() {
    let mut row = Row::new(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 64.0)));
    let first = row.take(100.0);
    let last = row.take_right(80.0);
    assert_eq!(first.left(), INSET);
    assert_eq!(last.right(), 1000.0 - INSET);
    let rest = row.rest();
    assert_eq!(rest.left(), first.right() + GAP);
    assert_eq!(rest.right(), last.left() - GAP);
}

#[test]
fn tablet_mode_starts_on_the_launcher_with_follow_on_and_the_mixers_first_bank() {
    let tablet = TabletUi::default();
    assert_eq!(tablet.page, Page::Launcher);
    assert_eq!(tablet.sheet, Sheet::None);
    assert!(tablet.follow && tablet.io_sheet.is_none() && tablet.bank == 0);
    assert!(!tablet.shift && !tablet.clip_folded);
}

#[test]
fn a_row_that_does_not_fit_narrows_its_buttons_then_scrolls() {
    assert_eq!(fit(900.0, 1000.0), (1.0, None));
    let (squeeze, wide) = fit(1100.0, 1000.0);
    assert!((squeeze - 1000.0 / 1100.0).abs() < 1e-4 && wide.is_none());
    let (squeeze, wide) = fit(2000.0, 1000.0);
    assert_eq!(squeeze, LEAST_SQUEEZE);
    assert_eq!(wide, Some(2000.0 * LEAST_SQUEEZE));
}

#[test]
fn the_tablet_browser_is_zoomed_to_the_themes_size_on_the_screen() {
    use super::super::browser_panel::{TABLET_BROWSER_ZOOM, zoom_for};
    assert_eq!(zoom_for(None, 1.0), TABLET_BROWSER_ZOOM);
    let at_one = zoom_for(Some(36.0), 1.0);
    assert!((at_one - 36.0 / crate::kit::theme::TEXT).abs() < 1e-4);
    // At an interface scale of 1.5 the same words on the screen need less zoom.
    assert!((zoom_for(Some(36.0), 1.5) - at_one / 1.5).abs() < 1e-4);
}

#[test]
fn on_the_clip_page_the_d_pad_steps_the_selection_and_with_shift_moves_the_notes() {
    use super::super::tablet_nav::clip_page_action;
    use egui::Key;
    assert_eq!(clip_page_action(Key::ArrowLeft, false), Some("pianoRoll.selectPreviousNote"));
    assert_eq!(clip_page_action(Key::ArrowRight, false), Some("pianoRoll.selectNextNote"));
    assert_eq!(clip_page_action(Key::ArrowUp, false), Some("pianoRoll.selectHigherNote"));
    assert_eq!(clip_page_action(Key::ArrowDown, false), Some("pianoRoll.selectLowerNote"));
    assert_eq!(clip_page_action(Key::ArrowLeft, true), Some("pianoRoll.earlier"));
    assert_eq!(clip_page_action(Key::ArrowRight, true), Some("pianoRoll.later"));
    assert_eq!(clip_page_action(Key::ArrowUp, true), Some("pianoRoll.up"));
    assert_eq!(clip_page_action(Key::ArrowDown, true), Some("pianoRoll.down"));
    assert_eq!(clip_page_action(Key::Enter, false), None);
}

#[test]
fn a_name_that_starts_with_its_number_is_not_numbered_twice() {
    assert_eq!(super::numbered(1, "1 MIDI"), "1 MIDI");
    assert_eq!(super::numbered(10, "10-JD-800"), "10-JD-800");
    assert_eq!(super::numbered(1, "OsTIrus PAD"), "1 OsTIrus PAD");
    // 1 is not the start of 12.
    assert_eq!(super::numbered(1, "12 Bass"), "1 12 Bass");
}

#[test]
fn the_project_display_keeps_room_for_its_counters_so_the_name_stays_put() {
    // The position, the time, the tempo and the CPU keep the room of their widest text in use;
    // the key keeps its own width.
    assert_eq!(lcd_reserve("9.4.4"), Some("000.0.0"));
    assert_eq!(lcd_reserve("10.1.1"), Some("000.0.0"));
    assert_eq!(lcd_reserve("1:30"), Some("00:00"));
    assert_eq!(lcd_reserve("120.0"), Some("000.0"));
    assert_eq!(lcd_reserve("CPU 9%"), Some("CPU 100%"));
    assert_eq!(lcd_reserve("C MAJ"), None);
    assert_eq!(lcd_reserve("NO KEY"), None);
}

#[test]
fn a_list_egui_places_by_a_zoomed_field_is_zoomed_round_where_it_hangs_from() {
    let window = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0));
    // A list of 200 by 100 points hanging from (800, 500), the field's lower left corner on the
    // screen, zoomed twice: it starts there and is twice its size, not twice as far from the corner.
    let popup = Rect::from_min_size(Pos2::new(800.0, 500.0), Vec2::new(200.0, 100.0));
    let t = popup_transform(popup, popup.min, 2.0, window);
    assert_eq!(t * popup, Rect::from_min_size(Pos2::new(800.0, 500.0), Vec2::new(400.0, 200.0)));
    // Near the bottom it moves up onto the window.
    let low = Rect::from_min_size(Pos2::new(800.0, 950.0), Vec2::new(200.0, 100.0));
    let t = popup_transform(low, low.min, 2.0, window);
    assert_eq!((t * low).bottom(), 1080.0);
    assert_eq!((t * low).left(), 800.0);
}

#[test]
fn a_list_placed_on_the_window_stays_on_the_screen_and_above_the_keyboard_when_zoomed() {
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0));
    let room = Rect::from_min_max(Pos2::ZERO, Pos2::new(1920.0, 750.0));
    // Quick add's list in the window's middle (400 by 300 points), zoomed twice: still in the
    // middle across, and above the keyboard's top.
    let list = Rect::from_center_size(Pos2::new(960.0, 540.0), Vec2::new(400.0, 300.0));
    let shown = fit_zoomed(list, 2.0, screen, room, true) * list;
    assert!((shown.center().x - 960.0).abs() < 1.0);
    assert!(shown.bottom() <= 750.0 + 0.01 && shown.top() >= 0.0);
    assert!((shown.width() - 800.0).abs() < 0.01);
    // A list near the right edge hanging from its corner comes back onto the screen.
    let right = Rect::from_min_size(Pos2::new(1700.0, 100.0), Vec2::new(200.0, 100.0));
    let shown = fit_zoomed(right, 2.0, screen, screen, false) * right;
    assert_eq!(shown.right(), 1920.0);
    assert_eq!(shown.top(), 100.0);
    // A dialog under the keyboard's top moves up by as much, never past the screen's top.
    let base = egui::emath::TSTransform::new(Vec2::ZERO, 2.0);
    let dialog = Rect::from_min_size(Pos2::new(100.0, 150.0), Vec2::new(400.0, 300.0));
    let moved = above_keyboard(base, dialog, room) * dialog;
    assert_eq!(moved.bottom(), 750.0);
    let tall = Rect::from_min_size(Pos2::new(100.0, 20.0), Vec2::new(400.0, 500.0));
    assert_eq!((above_keyboard(base, tall, room) * tall).top(), 0.0);
}

#[test]
fn the_project_display_always_shows_the_cpu() {
    let f = |n: usize| {
        super::lcd_fields(
            "CPU 7%".into(),
            "120.0".into(),
            "C MAJ".into(),
            "1.1.1".into(),
            "0:00".into(),
            move |fields: &[String]| fields.len() <= n,
        )
    };
    // Room for all five: the CPU first.
    let (fields, extra) = f(5);
    assert_eq!(fields[0], "CPU 7%");
    assert_eq!(fields.len(), 5);
    assert!(extra.is_none());
    // Room for four: the time goes, the CPU stays.
    let (fields, extra) = f(4);
    assert_eq!(fields, ["CPU 7%", "120.0", "C MAJ", "1.1.1"]);
    assert!(extra.is_none());
    // No room: the name takes a row of its own and the CPU goes on it.
    let (fields, extra) = f(0);
    assert_eq!(fields, ["120.0", "C MAJ", "1.1.1"]);
    assert_eq!(extra.as_deref(), Some("CPU 7%"));
}
