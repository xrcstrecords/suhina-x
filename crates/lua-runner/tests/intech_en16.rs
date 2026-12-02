// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The shipped Intech EN16 script against a stand-in Suhina (`support/fake_suhina.lua`): page 1
//! turns the selected device's dials in banks of sixteen, page 2 is a four-track mixer that
//! follows the selection, and the values go back to the module without fighting a turn. The
//! script under test is the shipped file itself.

mod support;

use support::Fake;

const SCRIPT: &str = include_str!("../../../packs/intech-en16/script.lua");

fn started(tracks: u32, dials: u32) -> Fake {
    let fake = Fake::new(SCRIPT);
    fake.run(&format!(
        r#"
        fake.ports("Intech Grid MIDI Device")
        fake.state("project.launcher", fake.launcher({tracks}))
        fake.state("project.tracks", fake.tracks({tracks}))
        fake.state("project.selection", fake.selection(1, {dials}, "Utility"))
        fake.clear()
        "#
    ));
    fake
}

#[test]
fn page_one_turns_the_selected_devices_dials() {
    let fake = started(2, 20);
    fake.run(
        r#"
        fake.cc(0, 32 + 4, 127)
        local c = fake.last("device.setParam")
        assert(c.params.param == "p5" and c.params.normalized == 1 and c.params.track == 1 and c.params.device == 0)
        assert(c.gesture == "intech-en16 device 1:0:p5")
        -- The push of encoder 16: the next bank, dials 17-20.
        fake.note(0, 32 + 15, 127)
        fake.cc(0, 32, 0)
        assert(fake.last("device.setParam").params.param == "p17")
        fake.clear()
        fake.cc(0, 32 + 4, 10)
        assert(#fake.commands == 0, "past the device's last dial")
        -- Pushes 13 and 14: the previous and next device; 1 and 2: the previous and next track.
        fake.note(0, 32 + 12, 127)
        fake.note(0, 32 + 13, 127)
        fake.note(0, 32 + 0, 127)
        fake.note(0, 32 + 1, 127)
        assert(#fake.commands_of("device.selectPrevious") == 1 and #fake.commands_of("device.selectNext") == 1)
        assert(#fake.commands_of("track.selectPrevious") == 1 and #fake.commands_of("track.selectNext") == 1)
        -- Push 4: the device off.
        fake.note(0, 32 + 3, 127)
        assert(fake.last("device.setEnabled").params.enabled == false)
        "#,
    );
}

#[test]
fn page_two_is_a_four_track_mixer() {
    let fake = started(6, 4);
    fake.run(
        r#"
        -- Row 1 volume, row 2 pan, rows 3 and 4 the first two sends; column 2 is track 2.
        fake.cc(1, 32 + 1, 127)
        assert(fake.last("track.setVolume").params.db == 6 and fake.last("track.setVolume").params.tracks[1] == 2)
        fake.cc(1, 32 + 1, 0)
        assert(fake.last("track.setVolume").params.db == "-inf")
        fake.cc(1, 32 + 5, 0)
        assert(fake.last("track.setPan").params.pan == -1)
        fake.cc(1, 32 + 9, 127)
        local a = fake.last("track.setSend")
        assert(a.params["return"] == 50 and a.params.level == 0)
        fake.cc(1, 32 + 13, 127)
        assert(fake.last("track.setSend").params["return"] == 51)
        -- Pushes: mute, solo, arm, select by row.
        fake.note(1, 32 + 2, 127)
        fake.note(1, 32 + 6, 127)
        fake.note(1, 32 + 10, 127)
        fake.note(1, 32 + 14, 127)
        assert(fake.last("track.setMute").params.tracks[1] == 3 and fake.last("track.setMute").params.mute == true)
        assert(fake.last("track.setSolo").params.solo == true)
        assert(fake.last("track.setArm").params.track == 3)
        assert(fake.last("track.select").params.track == 3)
        -- Track 6 selected: the page shows tracks 5-8, so column 1 is track 5.
        fake.state("project.selection", fake.selection(6, 4))
        fake.cc(1, 32, 64)
        assert(fake.last("track.setVolume").params.tracks[1] == 5)
        "#,
    );
}

#[test]
fn values_go_back_to_the_module_but_never_against_a_turn() {
    let fake = Fake::new(SCRIPT);
    fake.run(
        r#"
        fake.ports("Intech Grid MIDI Device")
        fake.state("project.launcher", fake.launcher(2))
        local strips = fake.tracks(2)
        fake.state("project.tracks", strips)
        fake.state("project.selection", fake.selection(1, 4))
        -- 0 dB is 115 of 127 on the volume row, the centre 64 on the pan row, the dials' 0.5 64.
        assert(fake.sent_cc(1, 32) == 115, tostring(fake.sent_cc(1, 32)))
        assert(fake.sent_cc(1, 36) == 64)
        assert(fake.sent_cc(0, 32) == 64)
        -- A turn, and the session's echo of it: nothing goes back.
        fake.clear()
        fake.cc(1, 32, 100)
        strips[1].volume_db = -60 + 100 / 127 * 66
        fake.state("project.tracks", strips)
        assert(fake.sent_cc(1, 32) == nil, "the echo of a turn is not written back")
        -- Once the turn settled, a change made elsewhere is.
        for _ = 1, 13 do
            fake.state("project.tracks", strips)
        end
        strips[1].volume_db = -60
        fake.state("project.tracks", strips)
        assert(fake.sent_cc(1, 32) == 0, tostring(fake.sent_cc(1, 32)))
        assert(#fake.quit_reset == 32)
        "#,
    );
}
