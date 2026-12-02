---
description: Plan and tools for observing the PreSonus ATOM SQ's native mode on the wire, before a surface program is written for it; observed facts only
read_when: ATOM SQ, PreSonus, native mode, controller capture, MIDI spy, surface program research
type: system
status: draft
last_verified: 2026-12-02
covers:
  - docs/research/atom-sq/midi_spy.swift
---

# ATOM SQ native mode: capture plan

The ATOM SQ's owner's manual documents what each control does in Studio One and Ableton Live,
but not the messages of the native mode those hosts use (how a host switches it on, the note
and CC numbers, the screen and the lights). Its MCU mode is documented but carries too little
(no screen, no pad colours, no layouts), so a surface program for Suhina needs the native mode,
and the native mode needs to be observed first ([#1779](https://github.com/suhina-daw/suhina-daw/issues/1779)).

The only sources are the wire traffic between the controller and a host that drives it (Studio
One, Ableton Live), and open-source code under a GPL-3.0-compatible licence that documents the
messages (CONTRIBUTING.md › Taking code from open-source projects). A host's own control-surface
script is never read, decompiled or copied. Nothing goes in the protocol section below until a
capture shows it.

## Tools

- `midi_spy.swift` (this folder, macOS): a CoreMIDI proxy. `swift midi_spy.swift "ATM SQ" <log>`
  makes "ATM SQ (spy)" and "ATM SQ Control (spy)" ports that pass everything through and log
  both directions with a timestamp. In the host, turn the real ATOM SQ ports off and choose the
  spy ports (Live: Settings › Link, Tempo & MIDI, control surface ATOMSQ with the spy ports;
  Studio One may only drive a device it recognises by its USB identity, in which case use the
  next tool).
- Snoize **MIDI Monitor** with *Spy on output to destinations* on (it installs a spy driver):
  records what any program sends to the real ATOM SQ ports, and what the ports send, without a
  proxy. Save each capture as a `.mmon` file and export it as text.

Captures go to `logs/atom-sq/` (not in the repository), one file per step group, named
`<host>-<group>.txt`, for example `live-connect.txt`.

## Capture checklist

For each host (Live 12, then Studio One):

1. **Connect handshake:** start the capture, plug the ATOM SQ in (or start the host with it
   plugged in), wait until the logo lights blue; then quit the host (the goodbye messages).
2. **Every button:** each press and release, alone and with Shift held.
3. **Encoders:** knobs 1–8 slow and fast, both ways; touch and release without turning; the
   screen encoder both ways, alone and with Shift.
4. **Touch strip:** touch, slide end to end, release, in each layout.
5. **Pads:** a soft and a hard hit, pressure while held, in each pad layout (Keys, Blocks,
   Continuous) and in Song mode.
6. **Screen and layouts:** each mode change (Song, Instrument, Editor, User) and each screen
   page; select a track and a device with names of different lengths, so the screen's text
   messages show their layout.
7. **Lights and colours:** clips of several colours in the Session (pad colours), playing and
   queued clips, solo, mute and arm on and off, play, record and the metronome on and off.
8. **Mode switches:** the controller's Setup pages switched to MIDI mode and back while the host
   runs.

## Owner step list (one capture)

1. Start the spy (or MIDI Monitor with the spy on) and note the log file name.
2. Start Live 12 with the ATOM SQ plugged in; wait for the blue logo.
3. Press and release every button once, top left to bottom right; then again with Shift held.
4. Turn each knob right then left; then touch each without turning.
5. Turn the screen encoder right then left; then with Shift.
6. Slide the touch strip end to end.
7. Hit pad 1 softly, then hard, then hold and press harder.
8. Press Song, Instrument, Editor and User in turn; on each, step through its screen pages.
9. In Live, launch a clip, stop it, solo, mute and arm a track, start and stop the transport.
10. Quit Live; stop the capture. Repeat with Studio One.

## Protocol (observed)

Nothing observed yet. Each fact below will name the capture file and line it comes from.

| What | Message | Seen in |
|---|---|---|
| Native mode on | — | — |
| Native mode off | — | — |
| Buttons | — | — |
| Knobs 1–8 | — | — |
| Screen encoder | — | — |
| Touch strip | — | — |
| Pads | — | — |
| Pad colours | — | — |
| Button lights | — | — |
| Screen text | — | — |
