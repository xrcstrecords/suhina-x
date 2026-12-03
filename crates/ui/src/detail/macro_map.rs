// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A device's parameters and the macros of the device groups it sits in
//! (`docs/spec/device-groups.md` › The device panel): right-clicking a parameter's control offers
//! **Map to macro ▸ Macro 1 … 8** of the group holding the device, a mapped parameter is marked
//! and offers its unmapping instead, and a mapped parameter's own drags send nothing, since it
//! follows its macro (`device.setParam` refuses it).
//!
//! The chain publishes each device's [`MacroTargets`] for the frame before it draws the device's
//! panel, and the controls read them by the track and the device's place, so the canvases and
//! the parameter list need no new arguments.

use std::sync::Arc;

use egui::{Color32, Id, Pos2, Rect};
use serde_json::{Value, json};
use suhina_engine::model::TrackId;

use crate::detail::detail_view::DeviceAt;
use crate::kit::menu;
use crate::kit::widgets::Action;

/// One parameter a macro maps.
#[derive(Debug, Clone, PartialEq)]
pub struct Mapped {
    /// The parameter's id, as `device.setParam` names it.
    pub param: String,
    /// The group whose macro it is, as the commands name it.
    pub group: Value,
    /// The device's path relative to that group, as `macro.unmap` takes it.
    pub target: String,
    /// The macro, 1 … 8, and its name.
    pub number: usize,
    pub name: String,
}

/// What a device's controls know of the macros around it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MacroTargets {
    /// The nearest group holding the device: its path as the commands name it, the device's path
    /// relative to it, and its eight macros' names. `None` for a device on the track itself.
    pub group: Option<(Value, String, Vec<String>)>,
    /// The device's parameters a macro maps, of this group or one around it.
    pub mapped: Vec<Mapped>,
    /// For a plug-in: the parameters it shows, in order (its configured parameters,
    /// `device.setShownParams`), empty while it shows them all. `None` for any other device.
    pub shown: Option<Vec<String>>,
}

impl MacroTargets {
    /// The mapping of parameter `param`, if a macro maps it.
    pub fn mapping(&self, param: &str) -> Option<&Mapped> {
        self.mapped.iter().find(|m| m.param == param)
    }

    /// Whether there is anything to offer or mark: the device sits in a group.
    pub fn any(&self) -> bool {
        self.group.is_some() || !self.mapped.is_empty() || self.shown.as_ref().is_some_and(|s| !s.is_empty())
    }

    /// The shown list with `param` moved `by` places (-1 left, 1 right), or taken out (`by` 0);
    /// `None` when it is not in the list or cannot move that way.
    pub fn shown_edited(&self, param: &str, by: isize) -> Option<Vec<String>> {
        let mut shown = self.shown.clone()?;
        let at = shown.iter().position(|p| p == param)?;
        if by == 0 {
            shown.remove(at);
            return Some(shown);
        }
        let to = at.checked_add_signed(by).filter(|to| *to < shown.len())?;
        shown.swap(at, to);
        Some(shown)
    }
}

fn key(track: TrackId, at: &DeviceAt) -> Id {
    Id::unique(("macro-targets", track.0, at))
}

/// Keeps `targets` for the device at `at` on `track` for the controls its panel draws.
pub(crate) fn publish(ctx: &egui::Context, track: TrackId, at: &DeviceAt, targets: &MacroTargets) {
    let id = key(track, at);
    if !targets.any() {
        ctx.data_mut(|d| d.remove::<Arc<MacroTargets>>(id));
        return;
    }
    let same = ctx.data(|d| d.get_temp::<Arc<MacroTargets>>(id)).is_some_and(|kept| *kept == *targets);
    if !same {
        ctx.data_mut(|d| d.insert_temp(id, Arc::new(targets.clone())));
    }
}

/// What the chain published for the device at `at` on `track`.
pub(crate) fn of(ctx: &egui::Context, track: TrackId, at: &DeviceAt) -> Option<Arc<MacroTargets>> {
    ctx.data(|d| d.get_temp::<Arc<MacroTargets>>(key(track, at)))
}

/// Marks a mapped parameter's control in `bounds`: a dot in its top right corner, in `accent`.
pub(crate) fn mark(painter: &egui::Painter, bounds: Rect, accent: Color32) {
    let radius = 2.5;
    let at = Pos2::new(bounds.right() - radius - 1.0, bounds.top() + radius + 1.0);
    painter.circle_filled(at, radius, accent);
}

/// Takes out of `actions[from..]` what would set a parameter of the device at `at` on `track`
/// that a macro maps: such a parameter follows its macro, and `device.setParam` and
/// `device.setParams` refuse it, so a control that moves it with others (an EQ band's frequency
/// and gain, say) sends the others alone. Returns whether it took anything out.
pub(crate) fn hold(ctx: &egui::Context, track: TrackId, at: &DeviceAt, actions: &mut Vec<Action>, from: usize) -> bool {
    let Some(targets) = of(ctx, track, at) else { return false };
    hold_mapped(&targets, track, at, actions, from)
}

fn hold_mapped(targets: &MacroTargets, track: TrackId, at: &DeviceAt, actions: &mut Vec<Action>, from: usize) -> bool {
    if targets.mapped.is_empty() || from >= actions.len() {
        return false;
    }
    let device = at.value();
    let mine = |a: &Action| a.params["track"] == json!(track.0) && a.params["device"] == device;
    let mapped = |id: &Value| id.as_str().is_some_and(|id| targets.mapping(id).is_some());
    let mut held = false;
    let mut kept = actions.split_off(from);
    kept.retain_mut(|action| {
        if !mine(action) {
            return true;
        }
        match action.id {
            "device.setParam" if mapped(&action.params["param"]) => {
                held = true;
                false
            }
            "device.setParams" => {
                let ids = action.params["ids"].as_array().cloned().unwrap_or_default();
                let values = action.params["values"].as_array().cloned().unwrap_or_default();
                let (ids, values): (Vec<Value>, Vec<Value>) =
                    ids.into_iter().zip(values).filter(|(id, _)| !mapped(id)).unzip();
                if ids.len() == action.params["ids"].as_array().map_or(0, Vec::len) {
                    return true;
                }
                held = true;
                action.params["ids"] = Value::Array(ids);
                action.params["values"] = Value::Array(values);
                action.params["ids"].as_array().is_some_and(|ids| !ids.is_empty())
            }
            _ => true,
        }
    });
    actions.extend(kept);
    held
}

/// Whether a macro maps any of `params` of the device at `at` on `track`.
pub(crate) fn maps_any<'a>(
    ctx: &egui::Context,
    track: TrackId,
    at: &DeviceAt,
    params: impl IntoIterator<Item = &'a str>,
) -> bool {
    of(ctx, track, at).is_some_and(|targets| params.into_iter().any(|id| targets.mapping(id).is_some()))
}

/// The menu a right-click (a long press on a touch screen) on a control opens, for each of the
/// parameters it moves, `params`, by id and name: **Map to macro ▸ Macro 1 … 8**, or for a
/// mapped one **Unmap from** its macro; for a plug-in's configured parameter, **Remove from
/// shown** and **Move left** / **Move right**. A control that moves several (an X/Y pad) names
/// the parameter in each entry, so each of them can be mapped and unmapped on its own.
pub(crate) fn menu(
    response: &egui::Response,
    track: TrackId,
    at: &DeviceAt,
    targets: &MacroTargets,
    params: &[(&str, &str)],
    actions: &mut Vec<Action>,
) {
    if !targets.any() || params.is_empty() {
        return;
    }
    response.context_menu(|ui| match params {
        [(param, _)] => menu_items(ui, track, at, targets, param, actions),
        _ => named_menu_items(ui, track, targets, params, actions),
    });
}

/// The entries of [`menu`] for a control that moves several parameters: Map and Unmap for each,
/// naming it.
fn named_menu_items(
    ui: &mut egui::Ui,
    track: TrackId,
    targets: &MacroTargets,
    params: &[(&str, &str)],
    actions: &mut Vec<Action>,
) {
    for (param, name) in params {
        if let Some(mapped) = targets.mapping(param) {
            if menu::entry(ui, &format!("Unmap {name} from {}", mapped.name), None, true).clicked() {
                actions.push(Action::new(
                    "macro.unmap",
                    json!({ "track": track.0, "device": mapped.group, "macro": mapped.number, "target": mapped.target, "param": param }),
                ));
                ui.close();
            }
        } else if let Some((group, target, names)) = &targets.group {
            menu::submenu(ui, &format!("Map {name} to macro"), false, |ui| {
                for (index, macro_name) in names.iter().enumerate() {
                    if menu::item(ui, macro_name, false).clicked() {
                        actions.push(Action::new(
                            "macro.map",
                            json!({ "track": track.0, "device": group, "macro": index + 1, "target": target, "param": param }),
                        ));
                        ui.close();
                    }
                }
            });
        }
    }
}

/// The entries of [`menu`], in `ui`.
pub(crate) fn menu_items(
    ui: &mut egui::Ui,
    track: TrackId,
    at: &DeviceAt,
    targets: &MacroTargets,
    param: &str,
    actions: &mut Vec<Action>,
) {
    if let Some(mapped) = targets.mapping(param) {
        if menu::entry(ui, &format!("Unmap from {}", mapped.name), None, true).clicked() {
            actions.push(Action::new(
                "macro.unmap",
                json!({ "track": track.0, "device": mapped.group, "macro": mapped.number, "target": mapped.target, "param": param }),
            ));
            ui.close();
        }
    } else if let Some((group, target, names)) = &targets.group {
        menu::submenu(ui, "Map to macro", false, |ui| {
            for (index, name) in names.iter().enumerate() {
                if menu::item(ui, name, false).clicked() {
                    actions.push(Action::new(
                        "macro.map",
                        json!({ "track": track.0, "device": group, "macro": index + 1, "target": target, "param": param }),
                    ));
                    ui.close();
                }
            }
        });
    }
    if targets.shown_edited(param, 0).is_some() {
        for (word, by) in [("Remove from shown", 0), ("Move left", -1), ("Move right", 1)] {
            let edited = targets.shown_edited(param, by);
            if menu::entry(ui, word, None, edited.is_some()).clicked()
                && let Some(ids) = edited
            {
                actions.push(Action::new(
                    "device.setShownParams",
                    json!({ "track": track.0, "device": at.value(), "ids": ids }),
                ));
                ui.close();
            }
        }
    }
}

/// What macro learn and a plug-in's Configure are doing, for the panels to light their MAP and
/// CONFIGURE (`docs/spec/device-groups.md` › Macro learn, › Configure). The window keeps it and
/// publishes it each frame ([`set_learn`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Learn {
    /// The macro waiting for a parameter to move: the track, the group's path, the macro (1 … 8).
    pub learning: Option<(TrackId, Vec<usize>, usize)>,
    /// The plug-in whose touched parameters join its shown list: the track and its path.
    pub configuring: Option<(TrackId, Vec<usize>)>,
}

impl Learn {
    /// Whether macro `number` of the group at `group` on `track` is waiting for a parameter.
    pub fn learns(&self, track: TrackId, group: &[usize], number: usize) -> bool {
        self.learning.as_ref().is_some_and(|(t, g, n)| *t == track && g == group && *n == number)
    }

    /// Whether the plug-in at `at` on `track` is being configured.
    pub fn configures(&self, track: TrackId, at: &[usize]) -> bool {
        self.configuring.as_ref().is_some_and(|(t, d)| *t == track && d == at)
    }

    /// The line that says what learn waits for, while it waits.
    pub fn hint(&self) -> Option<String> {
        let (_, _, number) = self.learning.as_ref()?;
        Some(format!("Move a parameter to map to Macro {number} (tap MAP again to cancel)"))
    }

    /// The mapping a move of `param` of the device at `device` on `track` makes while a macro
    /// learns: `macro.map`'s parameters. `None` when nothing learns, or the device is not inside
    /// the learning group.
    pub fn mapping_for(&self, track: TrackId, device: &[usize], param: &str) -> Option<serde_json::Value> {
        let (t, group, number) = self.learning.as_ref()?;
        if *t != track || device.len() <= group.len() || !device.starts_with(group) {
            return None;
        }
        let target = device[group.len()..].iter().map(ToString::to_string).collect::<Vec<_>>().join("/");
        Some(
            json!({ "track": track.0, "device": DeviceAt(group.clone()).value(), "macro": number, "target": target, "param": param }),
        )
    }
}

fn learn_id() -> Id {
    Id::unique("macro-learn")
}

/// Publishes what learn and Configure are doing for this frame's panels.
pub(crate) fn set_learn(ctx: &egui::Context, learn: &Learn) {
    ctx.data_mut(|d| d.insert_temp(learn_id(), Arc::new(learn.clone())));
}

/// What learn and Configure are doing ([`set_learn`]).
pub(crate) fn learn(ctx: &egui::Context) -> Arc<Learn> {
    ctx.data(|d| d.get_temp::<Arc<Learn>>(learn_id())).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learn_maps_a_parameter_inside_its_group_only() {
        let learn = Learn { learning: Some((TrackId(1), vec![0], 3)), configuring: None };
        // A device in the group's branch 0, at any depth, relative to the group.
        let mapping = learn.mapping_for(TrackId(1), &[0, 0, 1], "drive").unwrap();
        assert_eq!(mapping["target"], "0/1");
        assert_eq!(mapping["macro"], 3);
        assert_eq!(mapping["device"], 0);
        assert!(learn.mapping_for(TrackId(1), &[0, 1, 0, 2, 0], "x").is_some());
        // The group itself, another device, another track: nothing.
        assert!(learn.mapping_for(TrackId(1), &[0], "macro.1").is_none());
        assert!(learn.mapping_for(TrackId(1), &[1], "drive").is_none());
        assert!(learn.mapping_for(TrackId(2), &[0, 0, 1], "drive").is_none());
        assert!(learn.hint().unwrap().contains("Macro 3"));
        assert!(Learn::default().mapping_for(TrackId(1), &[0, 0, 0], "drive").is_none());
    }

    #[test]
    fn a_shown_parameter_moves_and_goes() {
        let targets = MacroTargets { shown: Some(vec!["1".into(), "2".into(), "3".into()]), ..Default::default() };
        assert_eq!(targets.shown_edited("2", 0).unwrap(), ["1", "3"]);
        assert_eq!(targets.shown_edited("2", -1).unwrap(), ["2", "1", "3"]);
        assert_eq!(targets.shown_edited("3", 1), None, "the last moves no further right");
        assert_eq!(targets.shown_edited("9", 0), None);
        assert!(targets.any());
    }

    fn targets() -> MacroTargets {
        MacroTargets {
            group: Some((json!(0), "0/0".into(), vec!["Macro 1".into()])),
            mapped: vec![Mapped {
                param: "a1Frequency".into(),
                group: json!(0),
                target: "0/0".into(),
                number: 1,
                name: "Macro 1".into(),
            }],
            shown: None,
        }
    }

    #[test]
    fn a_control_that_moves_a_mapped_parameter_with_others_sends_the_others() {
        let at = DeviceAt(vec![0, 0, 0]);
        let device = at.value();
        let mut actions = vec![
            Action::new("device.setParam", json!({ "track": 1, "device": device, "param": "a1Frequency", "value": 1 })),
            Action::new("device.setParam", json!({ "track": 1, "device": device, "param": "a1Gain", "value": 2 })),
            Action::new(
                "device.setParams",
                json!({ "track": 1, "device": device, "ids": ["a1Frequency", "a1Gain"], "values": [1, 2] }),
            ),
            Action::new(
                "device.setParams",
                json!({ "track": 1, "device": device, "ids": ["a1Frequency"], "values": [1] }),
            ),
            // Another device's parameter of the same id is free.
            Action::new("device.setParam", json!({ "track": 1, "device": 0, "param": "a1Frequency", "value": 1 })),
        ];
        assert!(hold_mapped(&targets(), TrackId(1), &at, &mut actions, 0));
        let sent: Vec<(&str, String)> = actions.iter().map(|a| (a.id, a.params.to_string())).collect();
        assert_eq!(sent.len(), 3, "{sent:?}");
        assert_eq!(actions[0].params["param"], "a1Gain");
        assert_eq!(actions[1].params["ids"], json!(["a1Gain"]));
        assert_eq!(actions[1].params["values"], json!([2]));
        assert_eq!(actions[2].params["device"], 0);
        // What came before `from` is left alone.
        let mut before = vec![Action::new(
            "device.setParam",
            json!({ "track": 1, "device": device, "param": "a1Frequency", "value": 1 }),
        )];
        assert!(!hold_mapped(&targets(), TrackId(1), &at, &mut before, 1));
        assert_eq!(before.len(), 1);
    }
}
