// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tablet mode's settings (`docs/spec/tablet-mode.md`): whether the window shows the touch frame
//! instead of the menus, toolbar and status bar, and for each page the deck's mode and whether the
//! deck is folded. Saved with the other view settings.

/// A page of tablet mode, in the order of the top bar's page buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Page {
    #[default]
    Launcher,
    Arranger,
    Mixer,
    Clip,
    Device,
}

impl Page {
    pub const ALL: [Page; 5] = [Page::Launcher, Page::Arranger, Page::Mixer, Page::Clip, Page::Device];

    /// The words on its button in the top bar.
    pub fn label(self) -> &'static str {
        match self {
            Page::Launcher => "LAUNCH",
            Page::Arranger => "ARRANGE",
            Page::Mixer => "MIXER",
            Page::Clip => "CLIP",
            Page::Device => "DEVICE",
        }
    }

    /// Its name in the settings file and as `tablet[kind]`.
    pub fn id(self) -> &'static str {
        match self {
            Page::Launcher => "launcher",
            Page::Arranger => "arranger",
            Page::Mixer => "mixer",
            Page::Clip => "clip",
            Page::Device => "device",
        }
    }

    pub fn index(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
}

/// What the deck along the bottom shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum DeckMode {
    /// Pads that play notes on the selected track.
    #[default]
    Pads,
    /// The selected device's first eight parameters.
    Knobs,
    /// One mute pad for each track.
    Mute,
    /// A small mixer: a fader and a meter for each track.
    Mix,
    /// Sixteen steps of the open clip's bar.
    Steps,
    /// A piano keyboard that plays the selected track.
    Keys,
    /// Pads that play the chords of the project's key on the selected track.
    Chords,
}

impl DeckMode {
    pub const ALL: [DeckMode; 7] = [
        DeckMode::Pads,
        DeckMode::Keys,
        DeckMode::Chords,
        DeckMode::Knobs,
        DeckMode::Mute,
        DeckMode::Mix,
        DeckMode::Steps,
    ];

    /// The words on its button in the middle bar.
    pub fn label(self) -> &'static str {
        match self {
            DeckMode::Pads => "PADS",
            DeckMode::Knobs => "KNOBS",
            DeckMode::Mute => "MUTE",
            DeckMode::Mix => "MIX",
            DeckMode::Steps => "STEPS",
            DeckMode::Keys => "KEYS",
            DeckMode::Chords => "CHORDS",
        }
    }

    /// Its name in the settings file and as `deck[kind]`.
    pub fn id(self) -> &'static str {
        match self {
            DeckMode::Pads => "pads",
            DeckMode::Knobs => "knobs",
            DeckMode::Mute => "mute",
            DeckMode::Mix => "mix",
            DeckMode::Steps => "steps",
            DeckMode::Keys => "keys",
            DeckMode::Chords => "chords",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        DeckMode::ALL.into_iter().find(|mode| mode.id() == id)
    }
}

/// Tablet mode's settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabletSettings {
    /// The window shows tablet mode's frame; off, the mouse interface as it is.
    pub on: bool,
    /// The deck's mode on each page, by [`Page::ALL`]'s order: the last one chosen there.
    pub decks: [DeckMode; 5],
    /// Whether the deck is folded on each page: open on every page by default.
    pub folded: [bool; 5],
}

impl Default for TabletSettings {
    fn default() -> Self {
        Self { on: false, decks: [DeckMode::Pads; 5], folded: [false; 5] }
    }
}

impl TabletSettings {
    pub fn deck(&self, page: Page) -> DeckMode {
        self.decks.get(page.index()).copied().unwrap_or_default()
    }

    pub fn set_deck(&mut self, page: Page, mode: DeckMode) {
        if let Some(slot) = self.decks.get_mut(page.index()) {
            *slot = mode;
        }
    }

    pub fn is_folded(&self, page: Page) -> bool {
        self.folded.get(page.index()).copied().unwrap_or(false)
    }

    pub fn set_folded(&mut self, page: Page, folded: bool) {
        if let Some(slot) = self.folded.get_mut(page.index()) {
            *slot = folded;
        }
    }

    /// Its lines of the settings file.
    pub fn to_text(&self) -> String {
        let decks: Vec<&str> = self.decks.iter().map(|d| d.id()).collect();
        let folded: Vec<&str> = self.folded.iter().map(|f| if *f { "folded" } else { "open" }).collect();
        format!(
            "tablet_mode = {}\ntablet_decks = {}\ntablet_deck_folded = {}\n",
            if self.on { "on" } else { "off" },
            decks.join(","),
            folded.join(",")
        )
    }

    /// Reads one line of the settings file; `false` when it is not one of these settings, or its
    /// value is not one they take (the setting keeps its value).
    pub fn parse(&mut self, key: &str, value: &str) -> bool {
        match key {
            "tablet_mode" => match value {
                "on" | "off" => self.on = value == "on",
                _ => return false,
            },
            "tablet_decks" => {
                let modes: Vec<Option<DeckMode>> = value.split(',').map(|v| DeckMode::from_id(v.trim())).collect();
                if modes.len() != 5 || modes.iter().any(Option::is_none) {
                    return false;
                }
                for (slot, mode) in self.decks.iter_mut().zip(modes.into_iter().flatten()) {
                    *slot = mode;
                }
            }
            "tablet_deck_folded" => {
                let folded: Vec<Option<bool>> = value
                    .split(',')
                    .map(|v| match v.trim() {
                        "folded" => Some(true),
                        "open" => Some(false),
                        _ => None,
                    })
                    .collect();
                if folded.len() != 5 || folded.iter().any(Option::is_none) {
                    return false;
                }
                for (slot, f) in self.folded.iter_mut().zip(folded.into_iter().flatten()) {
                    *slot = f;
                }
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
#[path = "tablet_settings_tests.rs"]
mod tests;
