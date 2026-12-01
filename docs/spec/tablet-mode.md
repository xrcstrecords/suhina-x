---
description: Tablet mode, a touch frame of pages, a top bar, a middle bar and a deck around Suhina's own views, and the EITR Dotted theme
read_when: tablet mode, touch screen, deck, pads, menu grid, project sheet, EITR Dotted, device fold
type: spec
status: draft
last_verified: 2026-12-01
covers:
  - crates/ui/src/app/tablet.rs
  - crates/ui/src/app/tablet_deck.rs
  - crates/ui/src/app/tablet_sheets.rs
  - crates/ui/src/settings/tablet_settings.rs
  - crates/ui/themes/eitr-dotted/theme.css
---

# Tablet mode

Tablet mode is a setting (**Settings › Appearance › Window › Tablet mode**, `tablet_mode` in the
settings file). Off, the window is the mouse interface as it is. On, with a project open, the menu
bar, the project tabs, the toolbar and the status bar give way to a frame made for a touch screen
of about 1920 by 1080 points, around the views Suhina already has. It is GUI only: every button
runs a command or a menu item that exists, through `App::do_action` and `App::run_menu_item`.

## The frame

- **Top bar** (`tablet-bar[kind="top"]`), always there: stop, play and record
  (`transport.stop`, `transport.play`, with SHIFT `transport.toggle`, `transport.toggleRecord`),
  BROWSE (`view.browser`), UNDO and REDO (`edit.undo`, `edit.redo`), the project display (`lcd`:
  the project's name, the CPU, the tempo, the position and the time; a tap opens the project
  sheet), the page buttons LAUNCH, ARRANGE, MIXER, CLIP and DEVICE, `< ARR`
  (`launcher.backToArrangement`, lit while launched clips override the arrangement) and MENU.
- **Middle bar** (`tablet-bar[kind="middle"]`): SHIFT (latched by a tap: finer drags on the
  deck, and play goes on from where it stopped), `< TRACK` and `TRACK >`
  (`track.selectPrevious`, `track.selectNext`) and `< DEVICE` and `DEVICE >`
  (`device.selectPrevious`, `device.selectNext`), each pair with the current number in a small box
  between (`label[kind="value"]`, with the selected track's color as its `color` attribute), the
  deck's modes PADS, KNOBS, MUTE, MIX, STEPS and KEYS, the page's own buttons, and FOLD or OPEN for
  the deck.
- **The page** in the middle, and the **deck** (`deck[kind]`) along the bottom: open on every page
  by default; each page keeps its own deck mode and whether its deck is folded
  (`tablet_decks`, `tablet_deck_folded`).
- Previous and next are two buttons of words, `< TRACK` and `TRACK >`, never arrow glyphs.

## Pages

- **Launcher**: the Launcher view without its mixer: tracks across, scenes down. A double tap on
  a clip opens it on the CLIP page.
- **Arranger**: the Arrangement view as it is. FOLLOW keeps the play position in view while the
  transport runs.
- **Mixer**: the Launcher view's mixer over the whole page: each strip's I/O drop-downs, device
  rows, sends, pan, fader, meter and its switches. I/O (the mixer's own I/O setting), DEVICES and
  SENDS show or hide those sections on every strip.
- **Clip**: the detail area over the whole page, showing the clip. Its row
  (`tablet-bar[kind="page"]`): FOLD folds the clip's properties to the edge, `< CLIP` and
  `CLIP >` move to the clip above or below on the same track (`selection.up`, `selection.down`),
  `< TRACK` and `TRACK >` to the same scene on the track beside (`selection.left`,
  `selection.right`), SELECT, DRAW and ERASE (`pianoRoll.tool1`, `tool2`, `tool4`), GRID FINER and
  GRID WIDER (`pianoRoll.gridNarrow`, `gridWiden`), QUANT (`pianoRoll.quantize`), HALF and DOUBLE
  (`clip.setLength` at half or twice the length), and BACK to the page it was opened from
  (Escape too).
- **Device**: the detail area over the whole page, showing the track's chain left to right. FOLD
  DEVICE folds the selected device to a narrow bar (`device[kind="folded"]`; the window action
  `device.fold`), and a tap on the bar unfolds it. EDITOR opens the plug-in's own window
  (`view.plugin`), which fills the screen scaled to fit; a double tap on a plug-in's panel does the
  same (`device.openEditor`). + DEVICE opens Quick add.

## Deck

- **PADS**: sixteen pads in two rows from C1, played on the selected track through the live
  input the computer keyboard plays. `< BAR` and `BAR >` move them by an octave.
- **KEYS**: two octaves of keys from C3, the same way.
- **KNOBS**: eight knobs: the macros of the track's first device group, or else the first eight
  continuous parameters of the selected device of Suhina's own (`device.setParam` with
  `normalized`).
- **MUTE**: a pad for each track, lit while the track sounds (`track.setMute`).
- **MIX**: a fader and a meter for each track (`track.setVolume`; a double tap sets 0 dB).
- **STEPS**: sixteen steps of the shown MIDI clip's bar, chosen with `< BAR` and `BAR >`; a tap
  adds a sixteenth note of the clip's commonest key (`note.add`) or deletes the notes that start
  there (`note.delete`).

## Sheets

- **Menu** (`menu-grid`): a tile (`menu-tile`) for each menu of the menu bar; a tap shows that
  menu's items as rows, run as the menu bar runs them. SETTINGS, TABLET MODE OFF and CLOSE sit
  at its top.
- **Project sheet** (`project-sheet`): the open projects (a tap switches with `project.switch`),
  the File menu's lists (the recent projects), the project's tempo and measure, and the File menu's
  items as buttons along the bottom.

## The look

Every part is an element of the style sheets (`tablet`, `tablet-bar`, `lcd`, `deck`, `deck-pad`,
`menu-grid`, `menu-tile`, `project-sheet`, with `button[kind="page"]`, `"deck-mode"`, `"step"`,
`"transport"` and `"tablet"`), so a theme changes the look without code. The base sheet gives them
the palette's colors. The built-in theme **EITR Dotted** gives the EITR look: a black ground,
dotted outlines (`border-style: dotted`) in each track's color (`attr(color type(<color>))`),
solid on what is selected, a white fill on what is on, Chakra Petch (`font-family`), knobs as a ring
of dots with a needle (`knob-ring { border-style: dotted; }`) and meters as columns of dots
(`meter-style: dots`).

## Not yet

- Gamepad mapping, edge strips, pinch zoom of the clip size, swiping on a lane header for a
  volume fader, and long-press menus are not part of tablet mode yet.
- `< PRESET` and `PRESET >` on the plug-in page wait for a command that steps a plug-in's
  presets; there is none.
- Holding a step and turning a knob to lock a parameter on it (parameter locks) needs an engine
  feature that does not exist.
- The deck's pads take one touch at a time.
