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
- A bar's buttons never lie over each other, at any screen size or interface scale. A bar is laid
  out as one row: its left group, the room between and its right group. When they do not fit, the
  buttons, their words and the gaps narrow, down to four fifths of their width; when that is
  still too wide, the right group follows the left one and the row scrolls sideways under a
  finger.

## Pages

- **Launcher**: the Launcher view without its mixer: tracks across, scenes down. A double tap on
  a clip opens it on the CLIP page.
- **Arranger**: the Arrangement view as it is. FOLLOW keeps the play position in view while the
  transport runs.
- **Mixer**: the Launcher view's mixer over the whole page: each strip's I/O drop-downs, device
  rows, sends, pan, fader, meter and its switches. I/O (the mixer's own I/O setting), DEVICES and
  SENDS show or hide those sections on every strip. The device list keeps three rows and the
  fader takes the rest of the height; a strip too short for a fader of 160 points drops its sends,
  then its I/O section, so the faders always show. The tracks' scroll bar runs under the strips,
  not over their names.
- **Clip**: the detail area over the whole page, showing the clip. One column at the left holds,
  top to bottom, the slot clip's follow action, the clip's properties and its note tools (Notes
  and Transform); the note editor takes the rest of the width. The piano roll's own toolbar is
  left out: the page's strip (`tablet-bar[kind="page"]`, two rows of bar-sized buttons) stands
  in for it, each tool a button with its icon and its word (`button[kind="tool"]`). The first
  row: FOLD folds the whole column to a thin strip (a tap on the strip unfolds it), `< CLIP` and
  `CLIP >` move to the clip above or below on the same track (`selection.up`, `selection.down`),
  `< TRACK` and `TRACK >` to the same scene on the track beside (`selection.left`,
  `selection.right`), the tools SELECT, DRAW, PAINT, ERASE, SLICE and MUTE, HALF and DOUBLE
  (`clip.setLength` at half or twice the length), and BACK to the page it was opened from
  (Escape too). The second row: CUT, COPY, PASTE and DUPLICATE (the note clipboard), QUANTIZE
  (`pianoRoll.quantize`), FOLD ROWS, SCALE and HIGHLIGHT (the rows' Fold, Scale and Highlight
  scale), GHOSTS and the workflow mode (its name, such as SELECT-FIRST) opening their lists under
  them (`button[kind="menu"]`), and `< GRID`, the grid value (opening the grid list) and
  `GRID >` (`pianoRoll.gridNarrow`, `gridWiden`). The wheel and a pinch zoom and scroll the note editor as in the
  mouse interface.
- **Device**: the detail area over the whole page, showing the track's chain left to right and
  nothing else (no follow action). FOLD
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

- **Browser**: BROWSE opens the browser over four fifths of the page's width, the same browser
  with every function it has, zoomed so its words are as high on the screen as the theme's
  `tablet-browser { font-size }` says, in the screen's own pixels at any interface scale (EITR
  Dotted: 37 px, a 14 pt file dialog at double scale; 1.9 times its size where a theme sets
  none): its search, places, categories and rows are big enough for a finger. The lists and menus it opens come up at the same size.
- **Menu** (`menu-grid`): a page of big icons with a name under each (`menu-tile` with its
  `menu-icon`): one for each page of Settings, then one for each menu of the menu bar. A menu's
  tile shows its items as rows under the tiles, run as the menu bar runs them. A page's tile opens
  that page of Settings on the same sheet (`menu-grid[kind="settings"]`): `< BACK` to the icons,
  its icon and name, CLOSE, and its settings under them as Settings draws them, 2.2 times their
  size. TABLET MODE OFF and CLOSE sit at the top of the icons; Escape goes back from a page to
  the icons.
- **Project sheet** (`project-sheet`): the open projects (a tap switches with `project.switch`),
  the File menu's lists (the recent projects), the project's tempo and measure, and the File menu's
  items as buttons along the bottom.

## Dialogs

Every dialog the window shows (saving, opening, the questions before closing, the plug-in
dialogs and the others drawn over the window) is drawn 2.2 times its size in tablet mode, over
a dark veil, its box in the middle. Its buttons are `button[kind="dialog"]`, the one that
answers (the last) lit (`[checked]`). The look is the theme's `dialog` rules: EITR Dotted gives
it a black box in a dotted frame and pill buttons, the one that answers filled white. The
system's own file dialog is not part of it.

## Keyboard

While a text field has the keys (a name to save, the browser's search, a field of Settings), a
keyboard (`keyboard`, its keys `keyboard-key[kind]`) comes up over the deck: the digits and
DELETE, the letters, OK (Enter: it answers the field as Enter does), SHIFT for the next capital,
`-`, `.` and `_`, HIDE, SPACE and the arrows that move the cursor. A key types into the field the
frame after its press, as the system's keys do; HIDE lets go of the field and the keyboard stays
away until another field takes the keys. A touch screen under X11 gets no keyboard from the
system, so tablet mode brings its own.

## The look

Every part is an element of the style sheets (`tablet`, `tablet-bar`, `lcd`, `deck`, `deck-pad`,
`menu-grid`, `menu-tile`, `menu-icon`, `project-sheet`, `keyboard`, `keyboard-key`, with
`button[kind="page"]`, `"deck-mode"`, `"step"`, `"transport"`, `"tool"`, `"menu"`, `"dialog"` and
`"tablet"`), so a theme changes the look without code. The base sheet gives them
the palette's colors. The built-in theme **EITR Dotted** gives the EITR look: a black ground,
dotted outlines (`border-style: dotted`) in each track's color (`attr(color type(<color>))`),
solid on what is selected, a white fill on what is on, Chakra Petch (`font-family`), knobs as a ring
of dots with a needle (`knob-ring { border-style: dotted; }`) and meters as columns of dots
(`meter-style: dots`). With the scale highlighted, the scale's rows are a clear blue on the black
(`piano-row[kind="scale"]`, the root's brighter `piano-row[kind="root"]`).

## Not yet

- Gamepad mapping, edge strips, pinch zoom of the clip size, swiping on a lane header for a
  volume fader, and long-press menus are not part of tablet mode yet.
- `< PRESET` and `PRESET >` on the plug-in page wait for a command that steps a plug-in's
  presets; there is none.
- Holding a step and turning a knob to lock a parameter on it (parameter locks) needs an engine
  feature that does not exist.
- The deck's pads take one touch at a time.
- The browser, the settings and the dialogs are drawn zoomed, so their words are a little soft;
  the audio editor's Reset warp question and the track color window are not zoomed yet.
