// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// `alsaucm -c hw:AYNOdin2 dump text` on the handheld (AYN Odin2, Qualcomm SM8550), recorded
/// 2026-12-02.
pub(crate) const HANDHELD_UCM: &str = r#"Verb.HiFi {
	Comment "HiFi quality Music."
	Device.Speaker {
		Comment "Speaker playback"
		Values {
			CaptureCTL "_ucm0001.hw:AYNOdin2"
			PlaybackCTL "_ucm0001.hw:AYNOdin2"
			PlaybackChannels 2
			PlaybackPCM "_ucm0001.hw:AYNOdin2,0"
			PlaybackPriority 150
			TQ HiFi
		}
	}
	Device.Headphones {
		Comment "Headphones Playback"
		Values {
			CaptureCTL "_ucm0001.hw:AYNOdin2"
			JackControl "Headphone Jack"
			JackHWMute Speaker
			PlaybackCTL "_ucm0001.hw:AYNOdin2"
			PlaybackChannels 2
			PlaybackMixer "_ucm0001.default:AYNOdin2"
			PlaybackMixerElem HP
			PlaybackPCM "_ucm0001.hw:AYNOdin2,1"
			PlaybackPriority 200
			TQ HiFi
		}
	}
	Device.Headset {
		Comment "Headphone Microphone"
		Values {
			CaptureCTL "_ucm0001.hw:AYNOdin2"
			CaptureChannels 1
			CaptureMixerElem ADC2
			CapturePCM "_ucm0001.hw:AYNOdin2,2"
			CapturePriority 200
			JackControl "Mic Jack"
			PlaybackCTL "_ucm0001.hw:AYNOdin2"
			TQ HiFi
		}
	}
	Device.DisplayPort {
		Comment "DisplayPort playback"
		Values {
			CaptureCTL "_ucm0001.hw:AYNOdin2"
			JackControl "DP0 Jack"
			JackHWMute Speaker
			PlaybackCTL "_ucm0001.hw:AYNOdin2"
			PlaybackPCM "_ucm0001.hw:AYNOdin2,1"
			PlaybackPriority 100
			TQ HiFi
		}
	}
}"#;

#[test]
fn the_handhelds_devices_are_its_speaker_headphones_and_headset() {
    let devices = parse_dump(HANDHELD_UCM);
    assert_eq!(name_for(&devices, 0).as_deref(), Some("Speaker"));
    // Headphones (priority 200) and DisplayPort (100) share device 1.
    assert_eq!(name_for(&devices, 1).as_deref(), Some("Headphones"));
    assert_eq!(name_for(&devices, 2).as_deref(), Some("Headset"));
    assert_eq!(name_for(&devices, 3), None);
}

#[test]
fn no_configuration_names_nothing() {
    assert!(parse_dump("").is_empty());
    assert!(parse_dump("ALSA lib parser.c:244:(error_node) UCM is not supported").is_empty());
    assert_eq!(name_for(&[], 0), None);
}

#[test]
fn a_pcm_value_gives_its_device_number() {
    assert_eq!(pcm_device("_ucm0001.hw:AYNOdin2,1"), Some(1));
    assert_eq!(pcm_device("hw:0,2"), Some(2));
    assert_eq!(pcm_device("hw:CARD=PCH,DEV=3"), Some(3));
    assert_eq!(pcm_device("hw:PCH"), None);
}
