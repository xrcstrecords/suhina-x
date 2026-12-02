// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// One PCM as `aplay -L` prints it: its id, then its description lines.
type Hint = (&'static str, &'static str);

/// A handheld (Qualcomm SM8550 sound card with two unnamed devices) with a configuration file that
/// replaces `default` and adds a Bluetooth PCM, and a USB synthesizer whose card has no PCM in its
/// current USB mode: `aplay -L` there, recorded 2026-12-02.
const HANDHELD: [Hint; 12] = [
    ("null", "Discard all samples (playback) or generate zero samples (capture)"),
    ("bluealsa", "Bluetooth Audio"),
    ("bluetooth", "Bluetooth audio (connected headphones or speaker)"),
    ("hw:CARD=AYNOdin2,DEV=0", "AYN-Odin2, \nDirect hardware device without any conversions"),
    ("hw:CARD=AYNOdin2,DEV=1", "AYN-Odin2, \nDirect hardware device without any conversions"),
    ("plughw:CARD=AYNOdin2,DEV=0", "AYN-Odin2, \nHardware device with all software conversions"),
    ("plughw:CARD=AYNOdin2,DEV=1", "AYN-Odin2, \nHardware device with all software conversions"),
    ("sysdefault:CARD=AYNOdin2", "AYN-Odin2, \nDefault Audio Device"),
    ("dmix:CARD=AYNOdin2,DEV=0", "AYN-Odin2, \nDirect sample mixing device"),
    ("dmix:CARD=AYNOdin2,DEV=1", "AYN-Odin2, \nDirect sample mixing device"),
    ("sysdefault:CARD=II", "Default Audio Device"),
    // cpal's own default device
    ("default", "Default Audio Device"),
];

/// A desktop with PulseAudio, an onboard codec with analog and digital devices, HDMI, and a USB
/// interface in class-compliant mode.
const DESKTOP: [Hint; 20] = [
    ("null", "Discard all samples (playback) or generate zero samples (capture)"),
    ("pulse", "PulseAudio Sound Server"),
    ("default", "Default ALSA Output (currently PulseAudio Sound Server)"),
    ("hw:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Analog\nDirect hardware device without any conversions"),
    ("hw:CARD=PCH,DEV=1", "HDA Intel PCH, ALC892 Digital\nDirect hardware device without any conversions"),
    ("plughw:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Analog\nHardware device with all software conversions"),
    ("plughw:CARD=PCH,DEV=1", "HDA Intel PCH, ALC892 Digital\nHardware device with all software conversions"),
    ("sysdefault:CARD=PCH", "HDA Intel PCH, ALC892 Analog\nDefault Audio Device"),
    ("front:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Analog\nFront output / input"),
    (
        "surround51:CARD=PCH,DEV=0",
        "HDA Intel PCH, ALC892 Analog\n5.1 Surround output to Front, Center, Rear and Subwoofer speakers",
    ),
    ("iec958:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Digital\nIEC958 (S/PDIF) Digital Audio Output"),
    ("hdmi:CARD=NVidia,DEV=0", "HDA NVidia, HDMI 0\nHDMI Audio Output"),
    ("hdmi:CARD=NVidia,DEV=1", "HDA NVidia, HDMI 1\nHDMI Audio Output"),
    ("dmix:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Analog\nDirect sample mixing device"),
    ("dsnoop:CARD=PCH,DEV=0", "HDA Intel PCH, ALC892 Analog\nDirect sample snooping device"),
    ("hw:CARD=II,DEV=0", "Elektron Digitone II, USB Audio\nDirect hardware device without any conversions"),
    ("plughw:CARD=II,DEV=0", "Elektron Digitone II, USB Audio\nHardware device with all software conversions"),
    ("default:CARD=II", "Elektron Digitone II, USB Audio\nDefault Audio Device"),
    ("sysdefault:CARD=II", "Elektron Digitone II, USB Audio\nDefault Audio Device"),
    ("usbstream:CARD=II", "Elektron Digitone II\nUSB Stream Output"),
];

fn named(hints: &[Hint]) -> Vec<(String, bool)> {
    hints
        .iter()
        .map(|(id, desc)| {
            let name = alsa_name(id, Some(desc));
            (name.name, name.plumbing)
        })
        .collect()
}

fn shown(hints: &[Hint]) -> Vec<String> {
    named(hints).into_iter().filter(|(_, plumbing)| !plumbing).map(|(name, _)| name).collect()
}

#[test]
fn the_handheld_lists_one_entry_per_device_and_bluetooth() {
    assert_eq!(
        shown(&HANDHELD),
        ["Bluetooth Audio", "Bluetooth audio (connected headphones or speaker)", "AYN-Odin2", "AYN-Odin2 (device 1)"]
    );
}

#[test]
fn the_desktop_lists_cards_by_name_servers_and_hdmi() {
    assert_eq!(
        shown(&DESKTOP),
        [
            "PulseAudio Sound Server",
            "HDA Intel PCH (ALC892 Analog)",
            "HDA Intel PCH (ALC892 Digital)",
            "HDA NVidia HDMI",
            "HDA NVidia HDMI (device 1)",
            "Elektron Digitone II",
        ]
    );
}

#[test]
fn every_pcm_has_a_name_of_its_own() {
    for hints in [&HANDHELD[..], &DESKTOP[..]] {
        let names: Vec<String> = named(hints).into_iter().map(|(name, _)| name).collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "{names:?}");
    }
}

#[test]
fn no_name_ends_at_a_comma() {
    for hints in [&HANDHELD[..], &DESKTOP[..]] {
        for (name, _) in named(hints) {
            assert!(!name.trim_end().ends_with(','), "{name}");
        }
    }
}

#[test]
fn plumbing_goes_by_its_pcm_after_its_card() {
    let name = |id: &str, desc: &str| alsa_name(id, Some(desc));
    assert_eq!(
        name("dmix:CARD=AYNOdin2,DEV=0", "AYN-Odin2, \nDirect sample mixing device"),
        AlsaName { name: "AYN-Odin2 (dmix:CARD=AYNOdin2,DEV=0)".into(), plumbing: true }
    );
    assert_eq!(
        name("hw:CARD=II,DEV=0", "Elektron Digitone II, USB Audio\nDirect hardware device without any conversions"),
        AlsaName { name: "Elektron Digitone II (hw:CARD=II,DEV=0)".into(), plumbing: true }
    );
    // A card with no PCM: the description has no card, the argument names it.
    assert_eq!(
        name("sysdefault:CARD=II", "Default Audio Device"),
        AlsaName { name: "II (sysdefault:CARD=II)".into(), plumbing: true }
    );
    assert_eq!(name("null", "Discard all samples").name, "null");
    assert!(name("null", "Discard all samples").plumbing);
}

#[test]
fn default_is_one_name_and_left_to_the_default_row() {
    let default = alsa_name("default", Some("Default Audio Device"));
    assert_eq!(default, AlsaName { name: DEFAULT_NAME.into(), plumbing: true });
    assert_eq!(alsa_name("default", None).name, DEFAULT_NAME);
}

#[test]
fn numeric_pcms_and_missing_descriptions_still_name_the_device() {
    assert_eq!(alsa_name("plughw:1,0", Some("Elektron Digitone II, USB Audio\nHardware")).name, "Elektron Digitone II");
    assert_eq!(alsa_name("plughw:1,2", None).name, "1 (device 2)");
    assert_eq!(alsa_name("plughw:CARD=II,DEV=0", None).name, "II");
    assert_eq!(alsa_name("mydevice", None), AlsaName { name: "mydevice".into(), plumbing: false });
    assert_eq!(alsa_name("mydevice", Some("")).name, "mydevice");
}

#[test]
fn the_old_name_is_the_first_description_line() {
    assert_eq!(legacy_name("hw:CARD=AYNOdin2,DEV=0", Some("AYN-Odin2, \nDirect hardware")), "AYN-Odin2, ");
    assert_eq!(legacy_name("weird", None), "weird");
}
