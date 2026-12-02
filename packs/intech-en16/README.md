# Intech EN16 — Suhina's surface program

The Intech Studio Grid EN16 (sixteen endless encoders with push buttons in a 4 x 4 grid, a light
under each) as a Suhina surface program, on the module's factory configuration. It follows the
two Ableton Live setups Intech Studio describes for its modules: the selected device's
parameters on the sixteen encoders, and a small mixer — volume, pan and two sends, with mute,
solo and arm on the pushes — for a few tracks that follow the selection.

Suhina ships it: the manifest, the script, this README and `LICENSE-CC0.txt` ride inside the
executable and unpack into the library's `Scripts/MIDI/intech-en16/` folder, and the app
installs the program into its extensions store so the port scan starts it for the module's port
(`docs/spec/shipped-scripts.md`).

## Where the knowledge comes from

Suhina's own, written from public documentation alone — the repository's clean-room rules:

- **Intech Studio's Grid documentation** (docs.intech.studio): the factory configuration's MIDI
  numbering — an element sends CC `32 + 16 x column + element` on the channel
  `4 x row + page` (so a lone module sends CC 32–47 on channel 1 for page 1 and channel 2 for
  page 2), a push a note on the same number, an encoder an absolute value from 0 to 127 — the
  module's MIDI receive, which takes a value sent back on the element's own message as the
  encoder's value and light, and the port's name ("Intech Grid MIDI Device", older modules
  "Intech Studio").
- **Intech Studio's public descriptions of its Ableton Live setups**: the Blue Hand guide (the
  encoders on the selected device's parameters) and the "Ableton Mixer and Launch Control"
  workflow (volume, pan and two sends on the encoders, mute, solo and arm on the pushes, the
  tracks following the selection).

No part of it comes from another product's code, content or script: Intech's and Ableton's
control-surface scripts were not read. Suhina's own content: **CC0-1.0** (the SPDX line in
`script.lua`; `license` in `extension.json`; the full text in `LICENSE-CC0.txt`). Suhina has no
affiliation with Intech Studio or Ableton, and the name says what hardware the script is for —
no endorsement.

## What it wires

The elements are numbered as the module numbers them, 1 to 16 from the top left, row by row.

- **Page 1 (channel 1): the device.** The sixteen encoders turn the selected device's dials
  (`device.setParam`, in the panel's order, as the APC40 MkII script reads them), sixteen at a
  time. The pushes: 1 and 2 select the previous and next track (`track.selectPrevious`,
  `track.selectNext`), 4 switches the device on or off (`device.setEnabled`), 13 and 14 select
  the previous and next device (`device.selectPrevious`, `device.selectNext`), and 15 and 16
  take the previous and next sixteen dials.
- **Page 2 (channel 2): the mixer.** Each column is a track, four tracks at a time; the rows
  are volume (silence to +6 dB), pan, and the track's first two sends (`track.setVolume`,
  `track.setPan`, `track.setSend`, one gesture per control). The pushes by row: mute, solo,
  record arm and select (`track.setMute`, `track.setSolo`, `track.setArm`, `track.select`). The
  four tracks are the Launcher's columns, and they follow the selection: selecting a track
  outside them moves the page to the four it is among.
- **Feedback.** Every value goes back to the module on the element's own message, so an encoder
  with its MIDI receive on starts where the session is and its light shows the value. A value
  is not written back while its encoder turns, nor when it is only the session's echo of the
  turn, so the encoder never jumps under the hand.
- Pages 3 and 4 stay the user's: the script does nothing with them.
- **Quitting** sets every value of the two pages to zero, so the lights go dark.

## Not yet

- **The module's MIDI receive.** Intech's documentation has the receive (value and light sync)
  set up per element in the module's configuration; whether the factory configuration has it on
  is not documented. Without it the script still controls everything, but the encoders do not
  pick up the session's values and the lights do not follow.
- **Colours.** The factory configuration takes no colour by MIDI; a light's colour needs the
  module's own Lua configuration, so the script sets only values.
- **More modules.** One EN16, plugged in directly. A second module sends on other numbers
  (another column or row); the script ignores them.
- Not tried on the hardware yet, the elements' order (1 at the top left, row by row) included.
