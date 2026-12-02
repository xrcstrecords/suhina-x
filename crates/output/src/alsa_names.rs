// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The names ALSA's devices go by in the device lists (docs/spec/ui-settings.md › Audio device
//! names on Linux). ALSA lists every PCM it knows: each sound card's `hw`, `plughw`, `dmix`,
//! `dsnoop`, `sysdefault`, `front`, `surround…` and `iec958` variants, `null`, and the PCMs of
//! sound servers and configuration files. Its descriptions say "card, device" on the first line,
//! and a card with unnamed devices reads "AYN-Odin2," on every one of them, so the list showed one
//! name many times and a choice could open another PCM than the one picked.
//!
//! Here every PCM gets a name of its own. A sound card shows once per device, as its `plughw` PCM,
//! which opens the hardware directly and converts the format and channel count Suhina asks for
//! into what the card takes (a USB interface often takes only packed 24-bit). Sound servers and
//! PCMs a configuration file names (`pulse`, `pipewire`, `jack`, `bluealsa`, …) show by their
//! description. The rest is plumbing: it is named after its PCM and listed only when Settings ›
//! Audio › All ALSA devices is on. Pure text in, text out, so the tests run on every platform.

/// A name for an ALSA PCM, and whether it is plumbing the device list leaves out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AlsaName {
    pub name: String,
    pub plumbing: bool,
}

/// What the list calls ALSA's `default` PCM. The Settings row for the default device reads
/// "Default" alone when the default is this one.
pub(crate) const DEFAULT_NAME: &str = "Default";

/// PCM device names that say nothing a card's name does not: a USB interface's first PCM is
/// "USB Audio" on every card.
const GENERIC_DEVICE_NAMES: [&str; 2] = ["USB Audio", "USB-Audio"];

/// The name for the PCM `pcm_id` with the description ALSA gives it (its first line is
/// "card, device" for a card's PCMs, or what a configuration file says).
pub(crate) fn alsa_name(pcm_id: &str, description: Option<&str>) -> AlsaName {
    alsa_name_with(pcm_id, description, &crate::alsa_ucm::device_name)
}

/// [`alsa_name`], with `ucm` naming a card's device (card id, device number) when ALSA's
/// descriptions do not: the card's use case configuration calls the handheld's devices 0 and 1
/// "Speaker" and "Headphones".
pub(crate) fn alsa_name_with(
    pcm_id: &str,
    description: Option<&str>,
    ucm: &dyn Fn(&str, u32) -> Option<String>,
) -> AlsaName {
    let first = description.and_then(|d| d.lines().next()).map(str::trim).unwrap_or_default();
    let (kind, args) = pcm_id.split_once(':').unwrap_or((pcm_id, ""));
    let mut card = card_and_device(first, args);
    if card.device_name.is_none()
        && let (Some(id), Some(device)) = (card_id(args), card.device)
    {
        card.device_name = ucm(&id, device);
    }
    match kind {
        _ if !args.is_empty() && kind == "plughw" => shown(card_device_name(&card)),
        _ if !args.is_empty() && kind == "hdmi" => shown(hdmi_name(&card)),
        _ if !args.is_empty() => plumbing(pcm_id, card.card.as_deref()),
        "default" => AlsaName { name: DEFAULT_NAME.to_string(), plumbing: true },
        "null" | "sysdefault" | "hw" | "plughw" | "dmix" | "dsnoop" | "front" | "iec958" | "spdif" => {
            plumbing(pcm_id, None)
        }
        _ => {
            let text = first.trim_end_matches(',').trim();
            shown(if text.is_empty() { pcm_id.to_string() } else { text.to_string() })
        }
    }
}

/// The name an ALSA device went by before [`alsa_name`]: its description's first line, or its
/// PCM. A setting saved then still finds its device.
pub(crate) fn legacy_name(pcm_id: &str, description: Option<&str>) -> String {
    description.and_then(|d| d.lines().next()).unwrap_or(pcm_id).to_string()
}

/// The card a PCM's arguments name (`CARD=AYNOdin2` or the first positional one).
fn card_id(args: &str) -> Option<String> {
    let first = args.split(',').map(str::trim).find(|p| !p.is_empty())?;
    let value = match first.split_once('=') {
        Some((k, v)) if k.trim().eq_ignore_ascii_case("CARD") => v,
        Some(_) => return None,
        None => first,
    };
    Some(value.trim().trim_matches('"').to_string()).filter(|v| !v.is_empty())
}

/// A sound card and one of its devices as a PCM's description and arguments say them.
#[derive(Debug, Default)]
struct CardDevice {
    card: Option<String>,
    /// The device's own name, when it has one worth showing.
    device_name: Option<String>,
    /// The device number, when the PCM names one.
    device: Option<u32>,
}

fn card_and_device(first_line: &str, args: &str) -> CardDevice {
    // A card's PCMs read "card, device"; one line without a comma is not a card's name (ALSA
    // says "Default Audio Device" for a card that has no PCM), so the CARD argument names it.
    let (card, device_name) = match first_line.split_once(',') {
        Some((card, device)) => (card.trim(), device.trim()),
        None => ("", ""),
    };
    let arg = |key: &str, position: usize| {
        let mut positional = 0;
        for part in args.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            match part.split_once('=') {
                Some((k, v)) if k.trim().eq_ignore_ascii_case(key) => {
                    return Some(v.trim().trim_matches('"').to_string());
                }
                Some(_) => {}
                None => {
                    if positional == position {
                        return Some(part.trim_matches('"').to_string());
                    }
                    positional += 1;
                }
            }
        }
        None
    };
    let card = if card.is_empty() { arg("CARD", 0) } else { Some(card.to_string()) };
    let device_name = Some(device_name)
        .filter(|name| !name.is_empty())
        .filter(|name| !GENERIC_DEVICE_NAMES.iter().any(|g| g.eq_ignore_ascii_case(name)))
        .filter(|name| card.as_deref().is_none_or(|card| !card.eq_ignore_ascii_case(name)))
        .map(str::to_string);
    CardDevice { card, device_name, device: arg("DEV", 1).and_then(|d| d.parse().ok()) }
}

/// "Elektron Digitone II", "HDA Intel PCH (ALC892 Analog)", "AYN-Odin2 (device 1)": the card, and
/// its device when the card has a name for it or it is not the first.
fn card_device_name(card: &CardDevice) -> String {
    let name = card.card.clone().unwrap_or_else(|| "Sound card".to_string());
    match (&card.device_name, card.device) {
        (Some(device), _) => format!("{name} ({device})"),
        (None, Some(n)) if n > 0 => format!("{name} (device {n})"),
        _ => name,
    }
}

fn hdmi_name(card: &CardDevice) -> String {
    let name = card.card.clone().unwrap_or_else(|| "Sound card".to_string());
    match card.device {
        Some(n) if n > 0 => format!("{name} HDMI (device {n})"),
        _ => format!("{name} HDMI"),
    }
}

fn shown(name: String) -> AlsaName {
    AlsaName { name, plumbing: false }
}

/// Plumbing goes by its PCM, after its card when that is known: "AYN-Odin2 (dmix:CARD=AYNOdin2,DEV=0)".
fn plumbing(pcm_id: &str, card: Option<&str>) -> AlsaName {
    let name = match card {
        Some(card) if !card.is_empty() => format!("{card} ({pcm_id})"),
        _ => pcm_id.to_string(),
    };
    AlsaName { name, plumbing: true }
}

#[cfg(test)]
#[path = "alsa_names_tests.rs"]
mod tests;
