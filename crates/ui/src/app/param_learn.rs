// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Macro learn (`docs/spec/device-groups.md` › Macro learn). A macro's MAP waits for the next
//! parameter that moves inside its group, in Suhina's own panels or in a plug-in's own window,
//! and maps it. The window keeps what it waits for ([`Learn`]) and publishes it for the panels
//! every frame.

use suhina_engine::model::TrackId;

use super::App;
use crate::detail::detail_view::DeviceAt;
use crate::detail::macro_map::{self, Learn};
use crate::interaction::status::Status;
use crate::kit::widgets::Action;

impl App {
    /// `macro.learn {track, device, macro}`: macro `macro` of the group at `device` waits for the
    /// next parameter that moves inside the group; asked again, it stops waiting. Returns whether
    /// `action` was one.
    pub(super) fn learn_action(&mut self, action: &Action) -> bool {
        let track = action.params["track"].as_u64().and_then(|n| u32::try_from(n).ok()).map(TrackId);
        let device = DeviceAt::parse(&action.params["device"]);
        match action.id {
            "macro.learn" => {
                let number = action.params["macro"].as_u64().and_then(|n| usize::try_from(n).ok());
                let (Some(track), Some(device), Some(number)) = (track, device, number) else { return true };
                if self.learn.learns(track, &device.0, number) {
                    self.learn.learning = None;
                    self.status = Status::Hint(format!("Macro {number}: learn cancelled"));
                } else {
                    self.learn.learning = Some((track, device.0, number));
                    self.status = Status::Hint(self.learn.hint().unwrap_or_default());
                }
                true
            }
            _ => false,
        }
    }

    /// While a macro learns, a `device.setParam` on a parameter inside its group (a knob turned in
    /// Suhina's panel) maps that parameter instead: the `macro.map` to run in its place.
    pub(super) fn learned_from(&mut self, action: &Action) -> Option<Action> {
        if action.id != "device.setParam" {
            return None;
        }
        let track = action.params["track"].as_u64().and_then(|n| u32::try_from(n).ok()).map(TrackId)?;
        let device = DeviceAt::parse(&action.params["device"])?;
        let param = action.params["param"].as_str()?;
        let mapping = self.learn.mapping_for(track, &device.0, param)?;
        self.learn.learning = None;
        Some(Action::new("macro.map", mapping))
    }

    /// The parameters moved in plug-ins' own windows since the last frame: the first inside a
    /// learning macro's group is mapped to it.
    pub(super) fn learn_from_plugins(&mut self) {
        if self.learn == Learn::default() {
            // Nothing listens: the moves are dropped so none is taken in later.
            if let Ok(session) = self.projects.session_mut(None) {
                let _ = session.take_moved_plugin_params();
            }
            return;
        }
        let Ok(session) = self.projects.session_mut(None) else { return };
        let moved = session.take_moved_plugin_params();
        let mut run = Vec::new();
        for (track, path, id) in moved {
            let param = id.to_string();
            if let Some(mapping) = self.learn.mapping_for(track, &path, &param) {
                self.learn.learning = None;
                run.push(Action::new("macro.map", mapping));
            }
        }
        for action in run {
            self.run(&action);
        }
    }

    /// Publishes learn for this frame's panels; a learn whose track or group is gone stops.
    pub(super) fn publish_learn(&mut self, ctx: &egui::Context) {
        let learning = self.session().is_none_or(|session| {
            let project = session.project();
            let alive = |track: TrackId, path: &[usize]| {
                project.channel_of_track(track).and_then(|c| suhina_model_device(&c.devices, path)).is_some()
            };
            self.learn.learning.as_ref().is_none_or(|(t, g, _)| alive(*t, g))
        });
        if !learning {
            self.learn.learning = None;
        }
        macro_map::set_learn(ctx, &self.learn);
    }
}

fn suhina_model_device<'a>(
    devices: &'a [suhina_engine::model::Device],
    path: &[usize],
) -> Option<&'a suhina_engine::model::Device> {
    suhina_engine::model::device_at(devices, path)
}
