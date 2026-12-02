// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names a sound card's use case configuration (ALSA UCM) gives its devices
//! (docs/spec/ui-settings.md › Audio device names on Linux). ALSA's own descriptions leave many
//! devices unnamed: a handheld's speaker and headphones are "AYN-Odin2" devices 0 and 1, while its
//! UCM file calls them "Speaker" and "Headphones". `alsaucm -c hw:<card> dump text` prints them,
//! asked once per card while Suhina runs; without `alsaucm` or a UCM file a card's devices keep
//! their numbers.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))] // asked on Linux only; parsed and tested everywhere

/// The UCM name of `card`'s PCM device `device`, if its configuration names one.
#[cfg(target_os = "linux")]
pub(crate) fn device_name(card: &str, device: u32) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CARDS: OnceLock<Mutex<HashMap<String, Vec<UcmDevice>>>> = OnceLock::new();
    let mut cards = CARDS.get_or_init(Default::default).lock().ok()?;
    let devices = cards.entry(card.to_string()).or_insert_with(|| ask_alsaucm(card));
    name_for(devices, device)
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn device_name(_card: &str, _device: u32) -> Option<String> {
    None
}

#[cfg(target_os = "linux")]
fn ask_alsaucm(card: &str) -> Vec<UcmDevice> {
    if !card.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-')) {
        return Vec::new();
    }
    std::process::Command::new("alsaucm")
        .args(["-c", &format!("hw:{card}"), "dump", "text"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| parse_dump(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default()
}

/// One device of a UCM verb: its name, and the PCM device it plays or records on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UcmDevice {
    pub name: String,
    pub device: u32,
    pub playback: bool,
    pub priority: i64,
}

/// The devices in `alsaucm dump text`'s output: each `Device.<name> { … }` block with a
/// `PlaybackPCM` or `CapturePCM` value ("_ucm0001.hw:AYNOdin2,1").
pub(crate) fn parse_dump(text: &str) -> Vec<UcmDevice> {
    let mut devices = Vec::new();
    // The device block being read: its name, its PCMs (playback or not, device) and priority.
    type Block = (String, Vec<(bool, u32)>, i64);
    let mut current: Option<Block> = None;
    let mut depth = 0usize;
    let mut device_depth = 0usize;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix("Device.").and_then(|rest| rest.strip_suffix('{')) {
            current = Some((name.trim().trim_matches('"').to_string(), Vec::new(), 0));
            device_depth = depth;
        } else if let Some((_, pcms, priority)) = current.as_mut() {
            let mut words = line.splitn(2, char::is_whitespace);
            let key = words.next().unwrap_or_default();
            let value = words.next().unwrap_or_default().trim().trim_matches('"');
            match key {
                "PlaybackPCM" | "CapturePCM" => {
                    if let Some(device) = pcm_device(value) {
                        pcms.push((key == "PlaybackPCM", device));
                    }
                }
                "PlaybackPriority" | "CapturePriority" => {
                    *priority = (*priority).max(value.parse().unwrap_or(0));
                }
                _ => {}
            }
        }
        if line.ends_with('{') {
            depth += 1;
        } else if line == "}" {
            depth = depth.saturating_sub(1);
            if depth == device_depth
                && let Some((name, pcms, priority)) = current.take()
            {
                devices.extend(pcms.into_iter().map(|(playback, device)| UcmDevice {
                    name: name.clone(),
                    device,
                    playback,
                    priority,
                }));
            }
        }
    }
    devices
}

/// The device number of a UCM PCM value: "_ucm0001.hw:AYNOdin2,1" and "hw:0,1" are device 1.
fn pcm_device(value: &str) -> Option<u32> {
    let args = value.rsplit_once(':')?.1;
    let device = args.split(',').nth(1)?;
    device.trim().trim_start_matches("DEV=").parse().ok()
}

/// The name for PCM device `device`: the playback device of the highest priority on it (the
/// handheld's headphones and DisplayPort share device 1), else a capture device.
pub(crate) fn name_for(devices: &[UcmDevice], device: u32) -> Option<String> {
    let on = |playback: bool| {
        devices
            .iter()
            .filter(|d| d.device == device && d.playback == playback)
            .reduce(|best, d| if d.priority > best.priority { d } else { best })
    };
    on(true).or_else(|| on(false)).map(|d| d.name.clone())
}

#[cfg(test)]
#[path = "alsa_ucm_tests.rs"]
pub(crate) mod tests;
