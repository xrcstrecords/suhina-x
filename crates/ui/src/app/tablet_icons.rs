// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The icons of tablet mode's menu page (`docs/spec/tablet-mode.md` › Menu): one for each page of
//! Settings and each menu of the menu bar. They are strokes drawn in the `menu-icon` element's
//! `color` (the tile's words where the theme sets none), at the stroke width of its
//! `border-width`, so a theme gives them their look; the shapes are Suhina's own.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// What an icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Folder,
    Speaker,
    Midi,
    Plug,
    Knob,
    Import,
    Lanes,
    Grid,
    Notes,
    Search,
    Keyboard,
    Sliders,
    Palette,
    Agent,
    Document,
    Pencil,
    Eye,
    Stack,
    Gear,
}

/// Draws `icon` in the square `rect`, its strokes `width` wide in `ink`.
pub(super) fn draw(painter: &Painter, rect: Rect, icon: Icon, ink: Color32, width: f32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) / 2.0;
    let stroke = Stroke::new(width, ink);
    // A point in the icon's own units, -1 to 1 across.
    let at = |x: f32, y: f32| c + Vec2::new(x * r, y * r);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(Shape::line(points, stroke));
    };
    let closed = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(Shape::closed_line(points, stroke));
    };
    let boxed = |x0: f32, y0: f32, x1: f32, y1: f32| {
        painter.rect_stroke(Rect::from_min_max(at(x0, y0), at(x1, y1)), r * 0.08, stroke, egui::StrokeKind::Middle);
    };
    let dot = |x: f32, y: f32, size: f32| painter.circle_filled(at(x, y), r * size, ink);
    let ring = |x: f32, y: f32, size: f32| painter.circle_stroke(at(x, y), r * size, stroke);
    match icon {
        Icon::Folder => closed(&[(-0.9, -0.6), (-0.3, -0.6), (-0.15, -0.4), (0.9, -0.4), (0.9, 0.7), (-0.9, 0.7)]),
        Icon::Speaker => {
            closed(&[(-0.85, -0.3), (-0.45, -0.3), (0.05, -0.75), (0.05, 0.75), (-0.45, 0.3), (-0.85, 0.3)]);
            painter.add(arc(at(0.05, 0.0), r * 0.4, -0.9, 0.9, stroke));
            painter.add(arc(at(0.05, 0.0), r * 0.75, -0.9, 0.9, stroke));
        }
        Icon::Midi => {
            ring(0.0, 0.0, 0.85);
            for (x, y) in [(-0.5, 0.05), (-0.35, -0.38), (0.0, -0.55), (0.35, -0.38), (0.5, 0.05)] {
                dot(x, y, 0.09);
            }
            boxed(-0.15, 0.55, 0.15, 0.75);
        }
        Icon::Plug => {
            boxed(-0.5, -0.25, 0.5, 0.35);
            line(&[(-0.25, -0.25), (-0.25, -0.75)]);
            line(&[(0.25, -0.25), (0.25, -0.75)]);
            line(&[(0.0, 0.35), (0.0, 0.85)]);
        }
        Icon::Knob => {
            ring(0.0, 0.0, 0.7);
            line(&[(0.0, 0.0), (0.35, -0.55)]);
            for step in 0..7 {
                let a = std::f32::consts::PI * (0.75 + 1.5 * step as f32 / 6.0);
                dot(a.cos() * 0.92, a.sin() * 0.92, 0.06);
            }
        }
        Icon::Import => {
            line(&[(0.0, -0.85), (0.0, 0.25)]);
            line(&[(-0.35, -0.1), (0.0, 0.25), (0.35, -0.1)]);
            line(&[(-0.85, 0.2), (-0.85, 0.75), (0.85, 0.75), (0.85, 0.2)]);
        }
        Icon::Lanes => {
            boxed(-0.9, -0.65, -0.1, -0.35);
            boxed(-0.4, -0.15, 0.6, 0.15);
            boxed(0.0, 0.35, 0.9, 0.65);
        }
        Icon::Grid => {
            for y in [-0.75, -0.05] {
                for x in [-0.75, -0.05] {
                    boxed(x, y, x + 0.55, y + 0.55);
                }
            }
            dot(0.22, 0.22, 0.16);
        }
        Icon::Notes => {
            boxed(-0.9, -0.8, 0.9, 0.8);
            for (x0, x1, y) in [(-0.7, -0.2, 0.35), (-0.1, 0.4, -0.05), (0.3, 0.75, -0.45)] {
                painter.line_segment([at(x0, y), at(x1, y)], Stroke::new(width * 2.2, ink));
            }
        }
        Icon::Search => {
            ring(-0.15, -0.15, 0.55);
            line(&[(0.25, 0.25), (0.8, 0.8)]);
        }
        Icon::Keyboard => {
            boxed(-0.9, -0.5, 0.9, 0.5);
            for x in [-0.45, 0.0, 0.45] {
                line(&[(x, -0.5), (x, 0.5)]);
            }
            for x in [-0.22, 0.22, 0.67] {
                painter.line_segment([at(x, -0.5), at(x, 0.05)], Stroke::new(width * 2.4, ink));
            }
        }
        Icon::Sliders => {
            for (x, y) in [(-0.55, 0.3), (0.0, -0.35), (0.55, 0.1)] {
                line(&[(x, -0.85), (x, 0.85)]);
                boxed(x - 0.2, y - 0.1, x + 0.2, y + 0.1);
            }
        }
        Icon::Palette => {
            ring(0.0, 0.0, 0.85);
            for (x, y) in [(-0.4, -0.25), (0.05, -0.5), (0.45, -0.2), (0.35, 0.3)] {
                dot(x, y, 0.13);
            }
            ring(-0.3, 0.35, 0.18);
        }
        Icon::Agent => {
            boxed(-0.6, -0.4, 0.6, 0.6);
            line(&[(0.0, -0.4), (0.0, -0.75)]);
            dot(0.0, -0.8, 0.09);
            dot(-0.25, 0.05, 0.1);
            dot(0.25, 0.05, 0.1);
            line(&[(-0.25, 0.35), (0.25, 0.35)]);
        }
        Icon::Document => {
            closed(&[(-0.6, -0.85), (0.25, -0.85), (0.6, -0.5), (0.6, 0.85), (-0.6, 0.85)]);
            for y in [-0.2, 0.15, 0.5] {
                line(&[(-0.35, y), (0.35, y)]);
            }
        }
        Icon::Pencil => {
            closed(&[(-0.75, 0.75), (-0.65, 0.35), (0.45, -0.75), (0.75, -0.45), (-0.35, 0.65)]);
            line(&[(0.25, -0.55), (0.55, -0.25)]);
        }
        Icon::Eye => {
            painter.add(arc(at(0.0, 0.55), r * 1.0, -2.5, -0.64, stroke));
            painter.add(arc(at(0.0, -0.55), r * 1.0, 0.64, 2.5, stroke));
            ring(0.0, 0.0, 0.25);
        }
        Icon::Stack => {
            boxed(-0.85, -0.25, 0.45, 0.75);
            line(&[(-0.6, -0.5), (0.7, -0.5), (0.7, 0.5)]);
            line(&[(-0.35, -0.75), (0.9, -0.75), (0.9, 0.25)]);
        }
        Icon::Gear => {
            ring(0.0, 0.0, 0.5);
            ring(0.0, 0.0, 0.18);
            for step in 0..8 {
                let a = std::f32::consts::TAU * step as f32 / 8.0;
                line(&[(a.cos() * 0.55, a.sin() * 0.55), (a.cos() * 0.85, a.sin() * 0.85)]);
            }
        }
    }
}

/// An arc round `center` from angle `from` to `to` (radians, 0 pointing right, growing clockwise
/// on the screen).
fn arc(center: Pos2, radius: f32, from: f32, to: f32, stroke: Stroke) -> Shape {
    let steps = 24;
    let points = (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            center + Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect();
    Shape::line(points, stroke)
}
