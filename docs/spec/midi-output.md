---
description: A track's MIDI output (MIDI To): where a MIDI track's notes also go, to a MIDI output port or another track's input, on which channel, with what timing, and the all-notes-off on stop and on a change
read_when: MIDI output, MIDI To, external synth, hardware synth, track.setMidiOutput, MIDI out port, sequencer track driving another track, note routing between tracks, all notes off
type: spec
status: current
last_verified: 2026-11-30
covers:
  - crates/engine/src/midi_out.rs
  - crates/engine/src/midi_out_tests.rs
  - crates/session/src/track_midi_out.rs
  - crates/session/tests/midi_output.rs
  - crates/ui/src/session/mixer_io.rs
---

# MIDI output (MIDI To)

A track that plays notes has a MIDI input (what it hears from controllers, ADR 0017) and a MIDI
output: where its notes also go. It works like the *MIDI To* chooser of other DAWs' track I/O
sections. Sources: the behaviour of track MIDI routing as public DAW manuals describe it (a track
sends its notes to an external port and channel, or to another track's input), the MIDI 1.0
specification for the messages, and our own tests. No code was taken from elsewhere.

## The choice

- **To:** *No output* (the default), another track that plays notes, or a MIDI output port. The
  chooser lists *No output*, then every other track by name, then the output ports there are
  now; a chosen port that is not there is listed as *(not connected)* and gets nothing until
  it is plugged in again. A port is found the same way as the inputs: the ports are looked at
  every 2 seconds, so a device plugged in later is found within seconds.
- **Channel:** 1 to 16, or *All channels*. A port gets the chosen channel; *All* sends on
  channel 1. A track gets the notes whatever channel its input listens to with *All*; with a
  channel, only a track whose input listens to every channel or to that one takes them.
- **No loops:** a track cannot send to itself, and a track whose own MIDI To leads back to this
  one (A to B to A, or through more tracks) is greyed out in the chooser and refused by
  `track.setMidiOutput`. A project file with such a loop is refused when it is opened.
- Where: the track's menu (*MIDI To*), in the Arrangement header's I/O row beside the MIDI
  input (*To*), and in the Launcher mixer's I/O section (*MIDI To* and its channel, two
  drop-downs; [UI](ui-session-view.md) › I/O section). Saved with the project (`midi_output`: `{ "to": "none" | { "port": name } |
  { "track": id }, "channel": 1–16 or null }`, left out while it is *No output*); undo takes a
  change back.

## What is sent

- The notes the track plays after its MIDI effects: its clips' notes (arrangement and
  launcher), and the notes played through it from a controller while it is armed or monitoring,
  with controllers, pitch bend and channel pressure. Note-ons, note-offs (with the release
  velocity), control changes, pitch bend and channel pressure become MIDI 1.0 messages.
- A track with an instrument keeps playing it; its notes also go out. A track without an
  instrument and with an output sounds nothing itself (also with *Tone without instrument* on):
  the notes are for the destination.
- **Stop:** every held note gets its note-off, then an all-notes-off (controller 123) on the
  channel, so an external synth never hangs on a stop.
- **A change:** when a track's output changes (another port, track or channel, or none), where
  it went gets an all-notes-off: a port at once, a track in the next block. When a port is
  closed because no track sends to it any more, or because it went away, each of its 16
  channels gets an all-notes-off first.

## Timing

- The engine places every message on the frame of the block where its note falls, as for an
  instrument. A port's message is stamped with the time that frame is heard: when the block was
  rendered, on the live clock, plus the output's measured latency. A thread of the session's
  holds each message until its time and writes it then (checked every half millisecond), so
  the notes keep the spacing of their frames whatever the block size, and come out together with
  the audio of the same block. What is left is the port's driver and cable.
- A track's notes for another track play on that track one block later, at the same frame in
  the block: the chains of one block may run at once on render workers, so the destination
  cannot hear the source in the same block. At the EITR's 32-frame blocks and 48 kHz that is
  0.67 ms.

## Commands

- `track.setMidiOutput` `{ track, to?, channel? }`: `to` is `"none"`, a port's name, or
  `"track:<id>"`; `channel` 1 to 16 or 0 for every channel. A part left out stays.
- `midi.inputs` also lists the output ports there are (`outputs`: `name`, `id`, `sent` when a
  track sends to it, `open`).
- `project.tracks` shows each track's `midi_output`: `{ "to": "none" | port | { "track": id },
  "channel" }`.

## Not yet (TODO)

- **MIDI clock** in and out (start, stop, song position, 24 pulses a quarter note): the next
  order.
- **Automation and CC lanes out:** a track's automation of MIDI controllers sent to the port.
- Program changes and system exclusive out; a per-port latency offset.
