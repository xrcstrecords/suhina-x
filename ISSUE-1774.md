### What you want to do

Send a track's notes somewhere other than its own instrument:

- **to a MIDI output port**, so clips in Suhina play an external hardware synth or drum machine through a MIDI interface, in time with the audio;
- **to another track**, on a chosen channel, so several tracks can each play their own part of one multitimbral plug-in instance (bass, pads and lead from separate tracks, each with its own clips, MIDI effects and mute).

Today a track's notes only reach the instrument on the same track, and there is no MIDI output at all. That rules out using Suhina with hardware synths, and makes multitimbral plug-ins (one instance, several parts) hard to use.

### How it could work

- A new command `track.setMidiOutput { track, to?, channel? }`: `to` is `"none"`, a MIDI port's name or `"track:<id>"`; `channel` 1–16, or 0 to keep each note's own channel. Undoable, and available from the UI, the CLI and MCP like every command.
- UI: a *MIDI To* submenu in the track's menu, a *To* field in the Arrangement header's I/O row, and an I/O section in the mixer strips (MIDI From, its channel, Monitor, MIDI To with its channel), filling the "planned with the I/O section" line of `docs/spec/ui-session-view.md` › Mixer.
- To a port: messages keep their frame in the block and go out with the audio of the same block (output latency taken into account); nothing on the audio thread allocates, locks or does I/O.
- To a track: the notes play on the destination one block later (the chains of a block may render in parallel). The channel reaches the destination's instrument, so a multitimbral plug-in plays each sender on its own part. Notes are held per sender, so one sender's note-off never ends another's note.
- A loop guard refuses routes that lead back to the sender. Stopping the transport or changing a route sends note-offs and all-notes-off for held notes.
- Project file: a track's `midi_output`, in a new format version.

Area: **Audio and MIDI input and output** (also Mixer and routing).

### How we know it's done

- A track routed to a MIDI port plays its clips on a hardware synth connected to that port, timed with the audio.
- Four tracks routed to one track hosting a multitimbral plug-in, on channels 1–4, each play their own part; notes are not cut off by another sender's note-offs.
- A route that would make a loop is grayed out and refused by the command; a project file with such a loop is refused when opened.
- Stopping the transport or removing a route leaves no hanging notes.
- The route is saved in the project and undoable.

### Checklist

- [x] I searched the open issues and the ROADMAP for this.

---

I have an implementation of this ready (spec in `docs/spec/midi-output.md`, tests included) and will open a draft pull request that closes this issue, so it can be looked at when the maintainers decide whether Suhina wants it. This issue and the pull request were written with AI assistance (Claude Code).
