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
}

impl MacroTargets {
    /// The mapping of parameter `param`, if a macro maps it.
    pub fn mapping(&self, param: &str) -> Option<&Mapped> {
        self.mapped.iter().find(|m| m.param == param)
    }

    /// Whether there is anything to offer or mark: the device sits in a group.
    pub fn any(&self) -> bool {
        self.group.is_some() || !self.mapped.is_empty()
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

/// The menu a right-click (a long press on a touch screen) on parameter `param`'s control
/// opens: **Map to macro ▸ Macro 1 … 8**, or for a mapped one **Unmap from** its macro.
pub(crate) fn menu(
    response: &egui::Response,
    track: TrackId,
    targets: &MacroTargets,
    param: &str,
    actions: &mut Vec<Action>,
) {
    if !targets.any() {
        return;
    }
    response.context_menu(|ui| menu_items(ui, track, targets, param, actions));
}

/// The entries of [`menu`], in `ui`.
pub(crate) fn menu_items(
    ui: &mut egui::Ui,
    track: TrackId,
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
}

/// What macro learn is doing, for the panels to light their MAP
/// (`docs/spec/device-groups.md` › Macro learn). The window keeps it and
/// publishes it each frame ([`set_learn`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Learn {
    /// The macro waiting for a parameter to move: the track, the group's path, the macro (1 … 8).
    pub learning: Option<(TrackId, Vec<usize>, usize)>,
}

impl Learn {
    /// Whether macro `number` of the group at `group` on `track` is waiting for a parameter.
    pub fn learns(&self, track: TrackId, group: &[usize], number: usize) -> bool {
        self.learning.as_ref().is_some_and(|(t, g, n)| *t == track && g == group && *n == number)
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
        let learn = Learn { learning: Some((TrackId(1), vec![0], 3)) };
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
}
