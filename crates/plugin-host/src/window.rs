// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The windows plug-ins' editors live in: plain top-level windows on the host's main thread,
//! which the plug-ins' own views are attached to. Several may be open at once, one per
//! instance whose editor is open; what happened to each (asked to close, its size) is kept by
//! its id in a list on the main thread.
//!
//! Windows (Win32) and Linux (X11, through `x11rb`); macOS (AppKit, through `objc2-app-kit`):
//! one `NSWindow` per open editor, its content view the plug-in's view attaches into, the
//! application an accessory (no Dock icon of its own) whose events the main loop pumps.
//! Cross-process embedding does not exist there (a view of the host's process cannot attach
//! to another process's window), so an embedded editor opens in a window of its own instead.
//! On any other system opening one is an error for now (ADR 0006).
//!
//! An editor's window is owned by the engine's window when the engine names it
//! ([`set_owner`]): it floats above Suhina, has no taskbar entry of its own and is minimised
//! with it (Win32 owner window; X11 `WM_TRANSIENT_FOR`). macOS has no cross-process window
//! ownership either, so there the editor is a plain window of the host's process.
//!
//! An embedded editor ([`Window::open_embedded`]) is instead a child inside the engine's
//! window, where its device panel shows it: two windows, a *clip* the size of the panel's
//! visible area (what falls outside it is cut off, so a scrolled editor does not paint over the
//! rest of Suhina) and inside it the *view* the plug-in draws in, at the editor's full size.
//! The engine says where both go ([`place`]); until it does, the editor is hidden.

use std::cell::Cell;

thread_local! {
    /// Space presses caught in the editor windows since the host last sent them on.
    static TRANSPORT_KEYS: Cell<u32> = const { Cell::new(0) };
}

/// How many times Space was pressed in an editor window since the last call. The key is kept
/// from the plug-in: Space plays and stops the engine in every DAW, from its plug-in windows too.
pub(crate) fn take_transport_keys() -> u32 {
    TRANSPORT_KEYS.with(|k| k.replace(0))
}

/// The keys the app's computer keyboard plays (#944), as Windows virtual-key codes: A W S E D F
/// T G Y H U J K O L P and ; (VK_OEM_1) play, Z X move the octave, C V the velocity.
#[cfg(windows)]
fn is_note_key(key: u8) -> bool {
    b"AWSEDFTGYHUJKOLPZXCV".contains(&key) || key == 0xBA
}

thread_local! {
    static TYPED_KEYS: std::cell::RefCell<Vec<(u8, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(windows)]
fn caught_key(key: u8, pressed: bool) {
    TYPED_KEYS.with(|k| {
        let mut keys = k.borrow_mut();
        if keys.len() < 64 {
            keys.push((key, pressed));
        }
    });
}

/// The note keys caught in editor windows since the last call, oldest first.
pub(crate) fn take_typed_keys() -> Vec<(u8, bool)> {
    TYPED_KEYS.with(|k| std::mem::take(&mut *k.borrow_mut()))
}

#[cfg(any(windows, target_os = "macos"))]
fn caught_space(repeat: bool) {
    if !repeat {
        TRANSPORT_KEYS.with(|k| k.set(k.get().saturating_add(1)));
    }
}

pub(crate) use suhina_plugins::Placement;

thread_local! {
    static OWNER: Cell<Option<u64>> = const { Cell::new(None) };
}

/// The engine's window that the next editor window opened on this thread belongs to (a Win32
/// `HWND`, an X11 window id), or `None` for a window of its own.
pub(crate) fn set_owner(owner: Option<u64>) {
    OWNER.with(|o| o.set(owner));
}

/// The engine's window that the next editor window opened on this thread belongs to, as
/// [`set_owner`] set it: read only where a window can be opened (Windows, X11).
#[cfg(any(windows, target_os = "linux"))]
fn owner() -> Option<u64> {
    OWNER.with(Cell::get)
}

/// The size of a window's inside, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Size {
    pub width: u32,
    pub height: u32,
}

/// Names one open window, for the code that has no hold of the [`Window`] itself (a plug-in's
/// frame asking for a new size).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WindowId(usize);

#[cfg(windows)]
#[path = "window/windows.rs"]
mod imp;

#[cfg(target_os = "linux")]
#[path = "window/x11.rs"]
mod imp;

#[cfg(not(any(windows, target_os = "linux")))]
#[path = "window/macos.rs"]
mod imp;

#[cfg(not(windows))]
pub(crate) use imp::any_open;
#[cfg(windows)]
pub(crate) use imp::{Waker, wait};
pub(crate) use imp::{Window, centre_content, client_size, place, pump, resize, set_title, take_close_request};

/// The largest size of `base`'s shape that fits in `room`: what a window made larger than its
/// editor (maximised, or full screen on a small device) asks a resizable editor for, so an editor
/// that keeps its aspect fills the screen one way and is centred the other.
pub(crate) fn fit_aspect(base: Size, room: Size) -> Size {
    if base.width == 0 || base.height == 0 {
        return room;
    }
    let scale = content_scale(base, room);
    Size {
        width: ((f64::from(base.width) * scale).round() as u32).clamp(1, room.width.max(1)),
        height: ((f64::from(base.height) * scale).round() as u32).clamp(1, room.height.max(1)),
    }
}

/// How much `base` may grow (or must shrink) to fit in `room`, its shape kept.
pub(crate) fn content_scale(base: Size, room: Size) -> f64 {
    if base.width == 0 || base.height == 0 || room.width == 0 || room.height == 0 {
        return 1.0;
    }
    (f64::from(room.width) / f64::from(base.width)).min(f64::from(room.height) / f64::from(base.height))
}

/// Where an editor opens: a window of its own (owned by the engine's, when it named one with
/// [`set_owner`]), or embedded inside the engine's window `parent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Floating,
    Embedded { parent: u64 },
}

impl Window {
    /// Opens a window for an editor of inside `size` as `mode` says: floating, titled `title`
    /// and resizable by the user when `resizable`; or embedded and hidden until placed.
    pub(crate) fn open_as(mode: Mode, title: &str, size: Size, resizable: bool) -> Result<Self, String> {
        #[cfg(windows)]
        imp::interactive();
        match mode {
            Mode::Floating => Self::open(title, size, resizable),
            Mode::Embedded { parent } => Self::open_embedded(parent, size),
        }
    }
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn a_larger_window_asks_for_the_editors_shape_at_the_size_that_fits() {
        let base = Size { width: 800, height: 600 };
        let screen = Size { width: 1920, height: 1080 };
        assert_eq!(fit_aspect(base, screen), Size { width: 1440, height: 1080 });
        assert!((content_scale(base, screen) - 1.8).abs() < 1e-9);
        // A wide editor fills the width.
        let wide = Size { width: 1000, height: 400 };
        assert_eq!(fit_aspect(wide, screen), Size { width: 1920, height: 768 });
        // Nothing known about the editor: the room as it is.
        assert_eq!(fit_aspect(Size { width: 0, height: 0 }, screen), screen);
    }
}
