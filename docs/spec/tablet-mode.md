---
description: Tablet mode, a touch frame of pages, a top bar, a middle bar and a deck around Suhina's own views, and the EITR Dotted theme
read_when: tablet mode, touch screen, deck, pads, chords, project key, tablet mixer, multitouch, keys, menu grid, project sheet, EITR Dotted, EITR Solid, device fold
type: spec
status: draft
last_verified: 2026-12-01
covers:
  - crates/ui/src/app/tablet.rs
  - crates/ui/src/app/tablet_deck.rs
  - crates/ui/src/app/tablet_mixer.rs
  - crates/ui/src/app/tablet_nav.rs
  - crates/ui/src/app/tablet_touch.rs
  - crates/ui/src/app/tablet_sheets.rs
  - crates/ui/src/settings/tablet_settings.rs
  - crates/ui/themes/eitr-dotted/theme.css
  - crates/ui/themes/eitr-solid/theme.css
---

# Tablet mode

Tablet mode is a setting (**Settings › Appearance › Window › Tablet mode**, `tablet_mode` in the
settings file). Off, the window is the mouse interface as it is. On, with a project open, the menu
bar, the project tabs, the toolbar and the status bar give way to a frame made for a touch screen
of about 1920 by 1080 points, around the views Suhina already has. It is GUI only: every button
runs a command or a menu item that exists, through `App::do_action` and `App::run_menu_item`.
With no project open (the start panel), tablet mode on shows the start panel alone over the window
(no menu bar, toolbar or status bar), it and the dialogs over it 2.2 times their size, as it
draws its dialogs.

## The frame

- **Top bar** (`tablet-bar[kind="top"]`), always there: stop, play and record
  (`transport.stop`, `transport.play`, with SHIFT `transport.toggle`, `transport.toggleRecord`),
  BROWSE (`view.browser`), UNDO and REDO (`edit.undo`, `edit.redo`), the project display (`lcd`:
  the project's name, the CPU, the tempo, the project's key (such as `A MIN`, or `NO KEY`), the
  position and the time, each whole, packed from the right with the name in what is left; each
  field keeps the room of the widest text it shows in use (the CPU `CPU 100%`, the tempo `000.0`,
  the position `000.0.0`, the time `00:00`), so the name and the fields stay put while the
  position counts on; a
  narrow display keeps the tempo, the key and the position, and where those leave no room for the
  name, the name goes on a row of its own above them; a tap opens the project sheet, where the key
  is set), the page buttons LAUNCH, ARRANGE, MIXER, CLIP and DEVICE, `< ARR`
  (`launcher.backToArrangement`, lit while launched clips override the arrangement) and MENU.
- **Middle bar** (`tablet-bar[kind="middle"]`): SHIFT (latched by a tap, or held by a finger
  while another one plays: finer drags on the deck and the mixer, and play goes on from where it
  stopped), `< TRACK` and `TRACK >`
  (`track.selectPrevious`, `track.selectNext`) and `< DEVICE` and `DEVICE >`
  (`device.selectPrevious`, `device.selectNext`), each pair with the current number in a small box
  between (`label[kind="value"]`, with the selected track's color as its `color` attribute), the
  deck's modes PADS, KEYS, CHORDS, KNOBS, MUTE, MIX and STEPS, the page's own buttons, and FOLD or OPEN for
  the deck. Where the seven modes would make the bar scroll, and always on the mixer page, they
  are one button with the current mode's word and a chevron (`button[kind="menu"]`, "Deck mode"):
  a tap opens the seven as big buttons, four to a row, over the deck (above the bar when the deck
  is folded); a tap on one picks it, a tap elsewhere or Escape closes the list. The mixer page's
  middle bar has no `< DEVICE` and `DEVICE >`.
- **The page** in the middle, and the **deck** (`deck[kind]`) along the bottom: open on every page
  by default; each page keeps its own deck mode and whether its deck is folded
  (`tablet_decks`, `tablet_deck_folded`).
- Previous and next are two buttons of words, `< TRACK` and `TRACK >`, never arrow glyphs.
- A bar's buttons never lie over each other, at any screen size or interface scale. A bar is laid
  out as one row: its left group, the room between and its right group. When they do not fit, the
  buttons, their words and the gaps narrow, down to seven tenths of their width; when that is
  still too wide, the right group follows the left one and the row scrolls sideways under a
  finger.

## Pages

- **Launcher**: the Launcher view without its mixer: tracks across, scenes down. A double tap on
  a clip opens it on the CLIP page. The buttons after the last track (+ MIDI track, + Audio track,
  + Return track) are as big as tablet mode's own: 14 pt words, 44 pt high. With the deck folded,
  the tracks and the slots are scaled so eight tracks by eight scenes fill the page, without
  scrolling; more tracks and scenes scroll as before.
- **Arranger**: the Arrangement view as it is, with its header column at least 300 points wide
  and each track not resized by hand at least 88 points high, so a header lays its controls out
  at their roomiest size; the buttons after the last track are as big as on the Launcher. FOLLOW
  keeps the play position in view while the transport runs.
- **Mixer** (`tablet-mixer`): a mixer of its own, made for fingers, over the whole page. Eight
  strips (`tablet-strip`) and the main one, always the same width: more tracks are reached with
  `< BANK` and `BANK >` on the middle bar (the box between shows the bank, such as `1-8`) or a
  swipe across the strips, never with narrower strips. Each strip is tinted with its track's color
  under a solid name block (`strip-name`: the track's number and name); the selected track's strip
  has a solid outline, the others a dotted one; a tap on the name selects the track. A name that
  already starts with the track's number (`# MIDI` is shown as `1 MIDI`, `10-JD-800`) is not
  numbered twice, here and on the MUTE pads; a return track's strip shows its name alone (`A
  RETURN`). Top to
  bottom:
  - the part the middle bar's MIX, I/O and DEVICES choose (`button[kind="page-mode"]`), the only
    part that changes, as tall in every mode:
    - MIX: pan and the sends to the first two return tracks (A and B), each a big knob on a row of
      its own with its word and value beside it (`knob[kind="strip"]`, lit in the track's color);
      a drag on the row moves it by how far it went, a double tap resets it (pan to the center, a
      send off) (`track.setPan`, `track.setSend`);
    - I/O: three big pills IN, OUT and MIDI TO (`button[kind="pill"]`, outlined in the track's
      color while it routes something; a pill too narrow for its word and its route side by side
      shows the word over the route). A pill opens one big list over the mixer
      (`tablet-sheet`, its rows `list-row[kind="sheet"]` as big as the browser's): IN lists the
      MIDI inputs (All ins, the ports, No input) of a MIDI track or the audio inputs of an audio
      track, with the channel as `< CHANNEL` [n] `CHANNEL >` and Monitor (IN, AUTO, OFF) along
      its bottom (`track.setMidiInput`, `track.setAudioInput`); OUT lists Main and the group
      tracks (`track.setOutput`); MIDI TO lists No output, the tracks (one that sends back is
      shown and cannot be chosen) and the output ports, with its channel (`track.setMidiOutput`).
      The list has its own room between the title and the bottom row: its rows shrink to 40 pt
      to fit, and a longer list scrolls inside that room, never under the channel or Monitor.
      CLOSE, a tap beside the list or Escape closes it. There are no drop-downs;
    - DEVICES: the chain as rows, a dot in the track's color (dim for a device that is off), up
      to three, then `+ DEVICE` (with how many more there are); a tap on a row opens the device
      on the DEVICE page, `+ DEVICE` opens the browser;
  - M, S and R, big (`button[kind="strip-mute"]`, `"strip-solo"`, `"strip-arm"`;
    `track.setMute`, `track.setSolo`, `track.setArm`);
  - the peak readout (`peak`): the highest peak since it was last reset, in dBFS, numbers only:
    `peak[kind="ok"]` (green in EITR Dotted), `[kind="hot"]` above -6 dBFS (yellow) and
    `[kind="clip"]` at 0 dBFS or over, or once the meter clipped (red); a tap resets it and the
    meter's clip light (`mixer.resetClip`);
  - the fader (`fader[kind="tablet"]`) with its meter beside it: a long throw with a wide cap; a
    drag anywhere on the fader's area moves it by how far the drag went (relative, so a short
    drag is a fine change; ten times finer with SHIFT), a double tap sets 0 dB
    (`track.setVolume`); the meter is a column of dots (EITR Dotted: 30, `meter-segments`);
  - the volume in dB (`label[kind="db"]`).

  The main strip has the audio output's name in a pill, its peak, fader (`mixer.setMainVolume`),
  meter and dB. The name, M S R, the fader and the dB never move when the mode changes, and
  nothing else in a strip grows, so the fader keeps the height that is left with the deck open
  or folded.
- **Clip**: the detail area over the whole page, showing the clip. One column at the left holds,
  top to bottom, the slot clip's follow action, the clip's properties and its note tools (Notes
  and Transform), drawn one and a half times its size so its words are about as big as the page's
  buttons' (at most two fifths of the page's width); the note editor takes the rest of the width. When
  what the column holds is taller than the page (a launcher clip's follow action with the
  clip's properties under it, on a short screen), the column scrolls up and down as the
  Launcher's tracks do: a one-finger (or left-button) drag that starts where nothing takes a
  drag moves it and glides to a stop when let go, the wheel over it scrolls it, a widget the
  keyboard's focus moves to is scrolled just far enough to show it whole, and a scroll bar at
  its right edge shows the part in view (drag its thumb or tap the bar to move). It never
  scrolls past its top or its end; the editor beside it does not move. The piano roll's own toolbar is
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
  `GRID >` (`pianoRoll.gridNarrow`, `gridWiden`). With no MIDI clip open (the page says "No
  clip selected") the menus and the grid are greyed, the grid value reads `-`. The wheel and a pinch zoom and scroll the note editor as in the
  mouse interface.
- **Device**: the track's chain as **tiles**, each as tall as the page, side by side (about three
  at 1920 points), nothing else (no follow action). After a group's tile come the devices of its
  shown branch, nested groups the same way. A device's tile has its on switch, its name and, for a
  plug-in, EDITOR (its own window) and CONFIGURE (`device-groups.md` › Configure) in its header,
  then eight of its parameters as big knobs in two rows of four, a page of them, and the page as
  dots and `n/m` at its foot. A switch is a button. A plug-in shows its configured parameters when
  it has some, else every parameter it lists, once it runs. A group's tile shows its eight macros,
  each a knob as tall as its cell with its name and value (and, once it maps some, how many
  parameters it maps: `40% · 2`) above it and a **MAP** button in the open foot of its ring
  (`device-groups.md` › Macro learn), and its branches as buttons at the right of its header (along
  its foot when they do not fit there): a tap shows that branch's devices.
  - A finger that goes up or down from a knob by 12 points turns it (a full turn is 260 points;
    SHIFT ten times finer). A finger that goes sideways by 40 points, at least twice as far as up
    or down, is a **swipe**, and nothing it went down on moves. A swipe on a device's tile turns
    its pages; on its last page (or first, going back), on a group's tile or anywhere else on the
    page, it moves along the chain one tile at a time. The foot of the page shows a dot for each
    tile, those in view filled, and `DEVICES 1-3 / 5`. A device picked some other way (`< DEVICE`,
    `DEVICE >`, the mixer) comes into view.
  - A long press on a knob (a right-click with the mouse) opens its menu: Map to macro ▸ Macro
    1 … 8 of the group around it, or Unmap from its macro; for a configured parameter, Remove from
    shown, Move left and Move right. A mapped parameter is marked with a dot and its own turns
    send nothing. While a macro learns, the page's row says **Move a parameter to map to Macro N**.
  - A tap on a tile picks its device. FOLD DEVICE folds the selected device to a narrow bar
    (`device[kind="folded"]`; the window action `device.fold`), and a tap on the bar unfolds it;
    a folded group hides the devices inside it. EDITOR opens the selected plug-in's own window
    (`view.plugin`; the first running plug-in when the selection is none), which fills the screen
    scaled to fit. + DEVICE opens the browser (`view.browser`), as the mixer's + DEVICE does; it
    stays open if it already is.

## Deck

The pads, keys and chords always play the selected track, and follow a change of selection at
once (the notes held on the track before end). A track that is armed and hears every MIDI port
plays them through the live input the computer keyboard plays, so they monitor and record as a
controller's keys do; any other track plays them through its instrument as the piano roll's keys
do (`preview.noteOn` with `add`, `preview.noteOff`), armed or not.

- **PADS**: sixteen pads in two rows from C1, or, when the project has a key, the keys of its
  scale up from its root (the root's pads `deck-pad[kind="root"]`). `< OCT` and `OCT >` move
  them by an octave (KEYS and CHORDS too); KNOBS, MUTE and MIX keep the pair's room free on the
  middle bar, so its buttons stay where they are whichever mode is picked.
- **KEYS**: two octaves of keys from C3 (key 60), the same way; with a project key, each key says whether
  it is in the scale (`deck-pad[scale="in"]`, `"out"`, `"root"`).
- **CHORDS**: the chords of the project's key (C major when it has none): the bottom row the
  triads on each degree of its scale, I to vii and I an octave up, the top row their sevenths, as
  a phone groovebox's chord pads do (`deck-pad[kind="chord"]`). A pad says its degree (upper case
  major, lower case minor, ° diminished, ø half-diminished, + augmented, 7 or maj7) and its root,
  such as `ii D` or `V7 G`, and holds its chord while it is held.
- **KNOBS**: eight knobs: the macros of the track's first device group, or else the first eight
  continuous parameters of the selected device of Suhina's own (`device.setParam` with
  `normalized`), or of a plug-in on the track: its configured parameters in their order, or the
  first eight it lists (`device.setParam` with `value`, the knob spanning its own range).
- **MUTE**: a pad for each track, lit while the track sounds (`track.setMute`).
- **MIX**: a fader and a meter for each track (`track.setVolume`; a double tap sets 0 dB), eight
  at a time; with more tracks, `< BANK` and `BANK >` on its right move by eight (the mixer page's
  bank).
- **STEPS**: sixteen steps of the shown MIDI clip's bar, chosen with `< BAR` and `BAR >`; a tap
  adds a sixteenth note of the clip's commonest key (`note.add`) or deletes the notes that start
  there (`note.delete`).

## Sheets

- **Browser**: BROWSE opens the browser over the whole middle area: the page's whole width,
  from the top bar down to the middle bar, the middle bar and the deck staying in view. The same browser
  with every function it has, zoomed so its words are as high on the screen as the theme's
  `tablet-browser { font-size }` says, in the screen's own pixels at any interface scale (EITR
  Dotted: 37 px, a 14 pt file dialog at double scale; 1.9 times its size where a theme sets
  none): its search, places, categories and rows are big enough for a finger. The lists and menus it opens come up at the same size.
- The menu grid, its pages of Settings and the project sheet cover everything under the top bar
  (the clip and device pages' own rows, the page, the middle bar and the deck).
- **Menu** (`menu-grid`): a page of big icons with a name under each (`menu-tile` with its
  `menu-icon`): one for each page of Settings, then SYSTEM where Options › System settings… is in
  the menu ([ui-settings](ui-settings.md) › System settings; it opens the system's own settings and
  closes the sheet), then one for each menu of the menu bar but Options. A menu's
  tile shows its items as rows under the tiles, in words as big as the pages of Settings show
  theirs, in wide columns that scroll when they do not fit, run as the menu bar runs them;
  while they show, the pages' tiles give way to them, and a tap on the lit tile brings the pages back. The tiles
  are as tall as lets them all fit the screen, and a long name gets smaller rather than cut. The
  project sheet keeps CLOSE at the right of its bottom row; the File menu's items take what is
  left. A page's tile opens
  that page of Settings on the same sheet (`menu-grid[kind="settings"]`): `< BACK` to the icons,
  its icon and name, CLOSE, and its settings under them as Settings draws them, 2.2 times their
  size (less on a small screen, so the page keeps 600 points: names and controls side by side; a
  long name is cut before its control), over the whole sheet, one setting to a row as wide as the sheet; the page scrolls. TABLET
  MODE OFF and CLOSE sit at the top of the icons; Escape goes back from a page, or from a menu's
  items, to the icons, and from the icons closes the sheet.
- **Project sheet** (`project-sheet`): the open projects (a tap switches with `project.switch`),
  the File menu's lists (the recent projects), the project's tempo and measure, its key
  (`< ROOT` [root] `ROOT >`, `< SCALE` [scale] `SCALE >` and NO KEY, `project.setDefaultScale`:
  one undo step each), and along the bottom OPEN (`file.open`), NEW (`file.new`), SAVE, SAVE AS,
  RENAME and DELETE, then the File menu's other items that fit, and CLOSE. RENAME and DELETE need
  a project saved to a `.suhina` file. RENAME asks for the new name (`project.rename`: the file
  is renamed in its folder, its backups in `.backup` beside it take the new name, a name taken in
  the folder is refused). DELETE asks first, "Close *Song* and delete …/Song.suhina?", and only
  its Delete button deletes (`project.delete` with `confirm`: the project closes and its file is
  deleted; its backups are kept); Enter, Escape and Cancel delete nothing.
- The project sheet is worked from the keys as well: the arrows move the outline over its buttons,
  the open projects, the lists' rows and NO KEY, to the nearest one in their direction; Enter
  (the gamepad's A) presses the one outlined; Escape (the gamepad's X or Back) closes the sheet. The questions
  its buttons ask (Save as, Rename, Delete) are dialogs, worked as the dialogs below are.

## The project key

The project has a key: a root and a scale, saved with it (`default_scale`, ADR 0001 ›
Amendment: clip scales) and set with `project.setDefaultScale`. A new MIDI clip follows it
(`clip.setScale` with `follow: true`); a clip given a scale of its own, or none, keeps that. The
piano roll marks and highlights the scale of a clip that follows the key as it does a clip's
own; the pads, keys and chords use it.

## Dialogs

Every dialog the window shows (saving, opening, the questions before closing, the plug-in
dialogs, the audio editor's Reset warp question, the track and clip color window and the others
drawn over the window) is drawn 2.2 times its size in tablet mode, over
a dark veil, its box in the middle. Its buttons are `button[kind="dialog"]`, the one that
answers (the last) lit (`[checked]`). The look is the theme's `dialog` rules: EITR Dotted gives
it a black box in a dotted frame and pill buttons, the one that answers filled white. The
system's own file dialog is not part of it. In the New or open dialog's lists a row's name comes
first, whole where it fits, and its note (tracks and returns, a folder) takes what is left beside
it, cut to that or left out: the two never lie over each other.

The drop-down lists, menus and tooltips that a zoomed part (a page of Settings, a dialog, the
clip page's column) opens come up zoomed as well, hanging from what opened them and moved in so
none of them is past an edge of the screen; quick add's list stays in the middle of the screen.
The context menus and drop-down lists opened from a page drawn at its own size (a right click or
long press on a track, a clip, a device, a browser row; a drop-down on the device page) come up
zoomed as the dialogs are (2.2 times), round the point they hang from and kept on the screen, so
their rows are as big for fingers as the ones above; a submenu takes the zoom of its menu, never
twice it.
While the keyboard on the screen is up, they and the dialogs sit above it.

The question how to open a project while one is open (Settings › On open: Ask) is such a
dialog in tablet mode, not the bar over the page: "Open *name*", Cancel, In place of
*project* and In a new tab, as big as the other dialogs. In every dialog Left and Right (the
D-pad) move the lit button along its buttons, and Enter (A) presses the one lit; Escape cancels.

## Keyboard

While a text field has the keys (a name to save, the browser's search, a field of Settings), a
keyboard (`keyboard`, its keys `keyboard-key[kind]`) comes up over the deck: the digits and
BACKSPACE (it deletes the character before the cursor), the letters, OK (Enter: it answers the field as Enter does), SHIFT for the next capital,
`-`, `.` and `_`, HIDE, SPACE and the arrows that move the cursor. A key types into the field the
frame after its press, as the system's keys do; HIDE lets go of the field and the keyboard stays
away until another field takes the keys. A touch screen under X11 gets no keyboard from the
system, so tablet mode brings its own. A tap on a key counts even when the finger's release is the
only thing the frame sees of it (a touch screen sends no pointer position once the finger
lifts): the field gets the keys back and the key types.

## Touch

Every finger acts on its own. The deck's pads and keys sound a note for each finger and end it
when that finger lifts (a chord of pads at once, a pad held while another plays); several mute
pads toggle together; two faders or knobs of the mixer move together, each by its own finger;
a finger held on SHIFT holds it while another taps. A touch belongs to what it went down on until
it lifts (a finger that slides off a fader still moves it), except on the keys, where a finger
slides from key to key. egui hands every touch point over (`Event::Touch`); while no finger is
down these parts read the mouse as before. Two fingers on the clip page's notes or the
Arrangement still pinch to zoom.

## Keys

Tablet mode works from the arrows, Enter, Escape and Shift (held while down) as well as by touch.
On eitr-x the gamepad sends them (EITR's suhina-padkeys): the D-pad the arrows, A Enter, X and
Back Escape, B a right click, and the Home button Shift while it is held (the X panel's Shift button).
In tablet mode:

- the arrows move what is selected: the strip on the mixer (Left and Right, the bank following;
  Up and Down move between the strip's items: its pills or device rows, then M, S and R), the
  slot on the Launcher (as in the mouse interface), the note on the clip page (Left and Right the
  note before or after in time, `pianoRoll.selectPreviousNote` and `selectNextNote`; Up and Down
  the nearest higher or lower note, nearest in time first, then in key: `selectHigherNote` and
  `selectLowerNote`, which have no key of their own in the keymap; with SHIFT held, Shift or SHIFT
  on the screen, the arrows move the selected notes instead, Up and Down a key,
  Left and Right in time, as the mouse interface's arrows do; the clip page takes these arrows
  before the keymap), the device on the device page, an item of the sheet over the page
  (the menu page's tiles and a menu's items, a pill's list) and a key of the keyboard on the
  screen;
- Enter acts on it: opens a pill's list, picks a row, opens a tile, toggles M, S or R, opens a
  device's editor on the device page, presses a key of the keyboard, answers a dialog;
- on a page of Settings (and the plug-in manager opened from it) the arrows move the keyboard's
  focus from control to control: Up and Down to the nearest control of the row above or below,
  Left and Right along a row (a segmented control's parts, a row's buttons); the first arrow takes
  the page's first control. Enter clicks the control focused: a switch changes, a drop-down opens
  (its own arrows, Enter and Escape then), a button acts (Manage plug-ins opens the plug-in
  manager on the same sheet). The keys stay on the page; the page scrolls to the control;
- Escape closes the keyboard, a pill's list or the sheet over the page (the plug-in manager goes
  back to its page, a page of Settings or a menu's items to the icons), and leaves the clip page
  for the page it was opened from;
- with the browser open, Up and Down move through the focused column: the list (its rows, and
  their preview) or the sidebar (its places and kinds, each shown as it is reached). Shift with
  Left goes to the sidebar, Shift with Right back to the list; plain Left and Right in the list
  close and open folders. Enter (A) on the sidebar goes to the list; in the list it opens a
  folder or loads the row onto the selected track, as a double tap does. Escape (X or Back) goes up to
  the folder the row is in, and at the top closes the browser. The row or place the keys are on
  shows outlined and is kept in view;
- on LAUNCH and MIXER, < TRACK and TRACK > (and any other change of the selected track) keep it
  in view: when it leaves the eight columns or strips shown, the Launcher scrolls and the
  mixer's bank (the deck's BANK) moves to the eight that hold it;
- a right click opens the item's menu as in the mouse interface.

The item the keys are on shows an outline (`tablet-focus`, EITR Dotted: a thick white one) while
the keys are in use; a touch or a click hides it.

## The look

Every part is an element of the style sheets (`tablet`, `tablet-bar`, `lcd`, `deck`, `deck-pad`,
`menu-grid`, `menu-tile`, `menu-icon`, `project-sheet`, `keyboard`, `keyboard-key`, with
`button[kind="page"]`, `"deck-mode"`, `"step"`, `"transport"`, `"tool"`, `"menu"`, `"dialog"` and
`"tablet"`), so a theme changes the look without code. The base sheet gives them
the palette's colors. The built-in theme **EITR Dotted** gives the EITR look: a black ground,
dotted outlines (`border-style: dotted`) in each track's color (`attr(color type(<color>))`),
solid on what is selected, a white fill on what is on, Chakra Petch (`font-family`), knobs as a ring
of dots with a needle (`knob-ring { border-style: dotted; }`) and meters as columns of dots
(`meter-style: dots`, 30 of them). Its `* { border-dot-shape: square; }` draws every dot as a
sharp square on the pixel grid, as EITR's own panels draw them: the dotted outlines in straight
rows with square corners, a knob's dots and a meter's. Other themes' dots are round (the initial
value). With the scale highlighted, the scale's rows are a clear blue on the black
(`piano-row[kind="scale"]`, the root's brighter `piano-row[kind="root"]`).
The built-in theme **EITR Solid** is EITR Dotted with every dotted line drawn solid
(`border-style: solid` where EITR Dotted says `dotted`, nothing else changed): its knobs' rings are
one solid arc, lit up to the value (`knob-ring { border-style: solid; border-color: ...; }`; a
solid ring needs the `border-color`, as `solid` is every element's initial border style), and its
meters stay columns of dots. A test keeps its rules equal to EITR Dotted's with `dotted` swapped.

## Not yet

- Edge strips, pinch zoom of the clip size, swiping on a lane header for a volume fader, and
  long-press menus are not part of tablet mode yet.
- `< PRESET` and `PRESET >` on the plug-in page wait for a command that steps a plug-in's
  presets; there is none.
- Holding a step and turning a knob to lock a parameter on it (parameter locks) needs an engine
  feature that does not exist.
- The browser, the settings and the dialogs are drawn zoomed, so their words are a little soft.
- The project sheet's controls and the clip page's strip are reached by touch only, not by the
  arrow keys.
