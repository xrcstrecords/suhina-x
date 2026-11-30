---
description: Working the whole window from the arrow keys, Enter and Escape (a gamepad's D-pad, A and X): menus, the browser, dialogs, the Launcher's slots, its mixer and the device panel, and how the keys move between those areas
read_when: keyboard navigation, gamepad, D-pad, arrow keys in menus, Enter in the browser, Escape, F6, areas, focus between browser launcher mixer devices, view.nextArea, view.previousArea, dialog default button
type: spec
status: current
last_verified: 2026-11-30
covers:
  - crates/ui/src/app/key_areas.rs
  - crates/ui/src/app/keys.rs
  - crates/ui/src/browser/browser_view.rs
  - crates/ui/src/kit/menu.rs
  - crates/ui/src/app/export_dialog.rs
  - crates/ui/tests/mixer_strip.rs
  - crates/ui/src/session/mixer_io.rs
---

# Keyboard areas

The window can be worked from six keys: the four arrows, Enter and Escape. A device with a
gamepad and no keyboard (the EITR-X) sends exactly those from its D-pad, A and X. Sources: how
desktop programs commonly move between panes (F6) and through menus with the arrow keys, egui
0.37's own menu keys, and our own tests. No code was taken from elsewhere.

## Menus

An open menu or drop-down (a right-click menu, a strip's or a header's chooser) holds the keys
while it is open, and no shortcut acts behind it:

- **Down / Up** move the highlight through its entries; the first Down lights the first entry.
- **Right** on an entry with a submenu opens it and lights its first entry; **Left** in a
  submenu closes it and lights the entry that opened it.
- **Enter** picks the lit entry, as a click does.
- **Escape** closes one level: the open submenu, or the menu when no submenu is open.

The window otherwise keeps egui's keyboard focus away from buttons, so its shortcuts never wait;
while a menu is open it leaves egui that focus, which egui's menus move with the arrows.

## The browser

While a row of the list was pressed last, or F6 gave the browser the keys:

- **Down / Up** move the selection (and its preview).
- **Right** opens a folder, or goes into an open one; on a row that opens nothing it gives the
  keys back to the Launcher, which lies to its right.
- **Left** closes an open folder, or goes up to the folder the row is in.
- **Enter** does what a double-click on the row does: a project opens; a sample, MIDI file,
  preset, device or plug-in goes to the selected track; a folder or a heading opens or closes.
- **Escape** goes up to the folder the row is in, and from the top gives the keys back to the
  window. During a drag from the list, Escape cancels the drag instead.

## Dialogs

Every dialog closes with **Escape**, as its Cancel. **Enter** is the default button where the
dialog has a safe one: save, export, the unsaved-changes and name-clash questions, a dropped
folder. Where every answer changes something that a stray key should not (letting an agent in,
removing a group's processing, moving Suhina's folders, replacing a theme), Enter does nothing
and the answer takes a click or a tap.

## Areas

Besides menus, dialogs and text fields, the arrows, Enter and Escape act in one area at a time:

| Area | Arrows | Enter | Escape |
| --- | --- | --- | --- |
| Browser | as above | as above | as above |
| Launcher slots | move the selected slot, which scrolls into view | launch it | (the shortcuts' own) |
| Mixer | Left / Right choose the track (its strip lights); with the I/O section shown, Down / Up walk its fields | open the lit field's list (the monitoring: next value); on the strip itself, show the track's devices | back to the slots |
| Devices | Left / Right choose the device on the track | open its plug-in editor | back to the slots |

The keys move between areas two ways:

- **F6** (`view.nextArea`) goes round browser, slots, mixer, devices, skipping a hidden browser;
  **Shift+F6** (`view.previousArea`) goes the other way. Both are keymap actions and can be
  rebound. In the Arrangement only the browser and the view itself take part.
- **An arrow at an area's edge** goes to the area beside it, as they lie on the screen: Left at
  the slots' left edge goes to the browser, Down past the last scene to the mixer, Down from
  the mixer (past the I/O fields, when they show) to the devices; Up goes back, and Right on a
  browser row that opens nothing goes to the slots.

Entering an area picks something in it when nothing is: the first row, the first slot of the
selected track, the selected track's strip, its first device. A press of the pointer gives the
keys back to the slots (or to the browser's list, when the press is on it).

The gamepad needs no extra button: the edges reach every area. A spare button mapped to F6
reaches them in fewer presses.

## Not yet (TODO)

- The mixer's other controls (volume, pan, sends) from the keys.
- The device panel's parameters from the keys.
