// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared texture/mesh painting for native linear, radial and conic gradients.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::geometry::{Geometry, Mapping};
use egui::{Color32, Painter, Pos2, Rect, Vec2};

const SAMPLES: usize = 1024;
const MAX_TEXTURES: usize = 128;
const MAX_SHARED_RAMPS: usize = 128;
const SPATIAL_SAMPLES: usize = 256;

#[derive(Clone, Debug)]
pub(super) struct Gradient {
    key: u64,
    geometry: Geometry,
    repeating: bool,
    native: suhina_style::gradient::Linear,
}

impl Gradient {
    /// What tells one gradient from another: the same key, the same gradient.
    pub(super) fn key(&self) -> u64 {
        self.key
    }

    #[cfg(test)]
    pub(super) fn pixel_samples(&self, basis: f32) -> Vec<Color32> {
        let points = self.positions(basis);
        (0..1024).map(|index| self.sample(&points, index as f32 / 1023.0)).collect()
    }
    #[cfg(test)]
    pub(super) fn geometry_samples(&self, size: Vec2) -> [f32; 5] {
        let mapping = self.geometry.resolve(size);
        [Vec2::ZERO, Vec2::new(size.x, 0.0), size, Vec2::new(0.0, size.y), size * 0.5]
            .map(|point| mapping.position(point))
    }
    pub fn from_native(gradient: suhina_style::gradient::Linear) -> Self {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        "native-gradient".hash(&mut hasher);
        format!("{gradient:?}").hash(&mut hasher);
        Self {
            key: hasher.finish(),
            geometry: Geometry::Native(gradient.direction, gradient.shape),
            repeating: gradient.repeating,
            native: gradient,
        }
    }

    fn positions(&self, basis: f32) -> Vec<f32> {
        self.native.positions(basis)
    }

    fn sample(&self, points: &[f32], position: f32) -> Color32 {
        let [r, g, b, a] = self.native.sample(points, position);
        Color32::from_rgba_unmultiplied(r, g, b, a)
    }
}

#[derive(Clone)]
struct Ramp {
    texture: egui::TextureHandle,
    start: f32,
    length: f32,
}
#[derive(Clone)]
struct SharedRamp {
    image: Arc<egui::ColorImage>,
    start: f32,
    length: f32,
}
type RampKey = (u64, u32, u32);
type SharedRamps = HashMap<RampKey, SharedRamp>;

#[derive(Default)]
struct Textures(HashMap<RampKey, Ramp>);

fn shared_ramp(key: RampKey, gradient: &Gradient, mapping: &Mapping, rect: Rect) -> Option<SharedRamp> {
    static RAMPS: std::sync::OnceLock<Mutex<SharedRamps>> = std::sync::OnceLock::new();
    let cache = RAMPS.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(ramp) = guard.get(&key)
    {
        return Some(ramp.clone());
    }
    let linear = matches!(mapping, Mapping::Linear { .. });
    let basis = mapping.basis();
    let points = gradient.positions(basis);
    let start = if gradient.repeating { points.first().copied().unwrap_or(0.0) } else { 0.0 };
    let length = if gradient.repeating { points.last().copied().unwrap_or(1.0) - start } else { 1.0 };
    if !length.is_finite() || length <= f32::EPSILON {
        return None;
    }
    let samples: Vec<_> = (0..SAMPLES)
        .map(|index| gradient.sample(&points, start + length * index as f32 / (SAMPLES - 1) as f32))
        .collect();
    let image = if linear {
        egui::ColorImage::new([SAMPLES, 1], samples)
    } else {
        // Sample a cached 1D color ramp rather than evaluating expensive CSS
        // color-space conversions separately for every spatial texel.
        let mut pixels = Vec::with_capacity(SPATIAL_SAMPLES * SPATIAL_SAMPLES);
        for y in 0..SPATIAL_SAMPLES {
            for x in 0..SPATIAL_SAMPLES {
                let point = Vec2::new(x as f32, y as f32) / (SPATIAL_SAMPLES - 1) as f32 * rect.size();
                let value = (mapping.position(point) - start) / length;
                let value = if gradient.repeating { value.rem_euclid(1.0) } else { value.clamp(0.0, 1.0) };
                let index = (value * (SAMPLES - 1) as f32).round() as usize;
                pixels.push(samples.get(index).copied().unwrap_or(Color32::TRANSPARENT));
            }
        }
        egui::ColorImage::new([SPATIAL_SAMPLES, SPATIAL_SAMPLES], pixels)
    };
    let ramp = SharedRamp { image: Arc::new(image), start, length };
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= MAX_SHARED_RAMPS && !guard.contains_key(&key) {
            guard.clear();
        }
        guard.insert(key, ramp.clone());
    }
    Some(ramp)
}

fn draw(painter: &Painter, rect: Rect, gradient: &Gradient, radius: f32, opacity: f32) -> bool {
    let _work_trace = crate::kit::frame_trace::WorkSpan::new("CSS gradient paint");
    if !rect.is_finite() || !rect.is_positive() {
        return false;
    }
    let mapping = gradient.geometry.resolve(rect.size());
    let linear = matches!(mapping, Mapping::Linear { .. });
    let basis = mapping.basis();
    if !basis.is_finite() || basis <= 0.0 {
        return false;
    }
    let key = (gradient.key, rect.width().to_bits(), rect.height().to_bits());
    let cache = painter.ctx().data_mut(|data| {
        data.get_temp_mut_or_default::<Arc<Mutex<Textures>>>(egui::Id::unique("css-gradient-textures")).clone()
    });
    let Ok(mut cache) = cache.lock() else {
        return false;
    };
    let ramp = if let Some(ramp) = cache.0.get(&key) {
        ramp.clone()
    } else {
        let Some(shared) = shared_ramp(key, gradient, &mapping, rect) else {
            return false;
        };
        let options = egui::TextureOptions {
            wrap_mode: if linear && gradient.repeating {
                egui::TextureWrapMode::Repeat
            } else {
                egui::TextureWrapMode::ClampToEdge
            },
            ..egui::TextureOptions::LINEAR
        };
        let ramp = Ramp {
            texture: painter.ctx().load_texture(format!("css-gradient-{}", gradient.key), shared.image, options),
            start: shared.start,
            length: shared.length,
        };
        if cache.0.len() >= MAX_TEXTURES {
            cache.0.clear();
        }
        cache.0.insert(key, ramp.clone());
        ramp
    };
    drop(cache);
    let mut mesh = egui::Mesh::with_texture(ramp.texture.id());
    let uv = |point: Pos2| {
        if linear {
            egui::pos2((mapping.position(point - rect.min) - ramp.start) / ramp.length, 0.5)
        } else {
            let uv = (point - rect.min) / rect.size();
            egui::pos2(uv.x, uv.y)
        }
    };
    let color = Color32::WHITE.gamma_multiply(opacity);
    mesh.vertices.push(egui::epaint::Vertex { pos: rect.center(), uv: uv(rect.center()), color });
    let radius = radius.clamp(0.0, (rect.width().min(rect.height()) * 0.5).max(0.0));
    let corners = [
        (rect.left_top() + Vec2::splat(radius), std::f32::consts::PI),
        (rect.right_top() + Vec2::new(-radius, radius), -std::f32::consts::FRAC_PI_2),
        (rect.right_bottom() - Vec2::splat(radius), 0.0),
        (rect.left_bottom() + Vec2::new(radius, -radius), std::f32::consts::FRAC_PI_2),
    ];
    for (center, angle) in corners {
        for index in 0..=8 {
            let angle = angle + index as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
            let pos = center + Vec2::angled(angle) * radius;
            mesh.vertices.push(egui::epaint::Vertex { pos, uv: uv(pos), color });
        }
    }
    let count = mesh.vertices.len().saturating_sub(1) as u32;
    for index in 1..=count {
        mesh.indices.extend_from_slice(&[0, index, if index == count { 1 } else { index + 1 }]);
    }
    painter.add(mesh);
    true
}

/// An element's box in `rect`, as far as it is painted before its contents (CSS's order): its
/// outer shadows, clipped by `outer` (the box of the nearest element around it that hides its
/// overflow) where one is known, its background color, its gradients, its inset shadows and its
/// border. `style` is its element's (`kit::element`); the caller's `radius` and `fill` stand where
/// the sheet sets none. A transparent background paints nothing, rather than a see-through hole in
/// the window. The surface blends with what is under it, whatever its alpha. Returns the radius
/// used, for what the element draws on top and for [`box_end`].
pub(in crate::kit) fn box_begin(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    fill: egui::Color32,
    style: Option<&super::Computed>,
    outer: Option<Rect>,
) -> f32 {
    if !rect.is_positive() || !rect.is_finite() {
        return 0.0;
    }
    let rect = on_pixels(painter, rect);
    let radius = style.filter(|s| s.authored.radius).map_or(radius, |s| s.radius);
    let radius = radius.min(rect.height().min(rect.width()) / 2.0).max(0.0);
    let fill = style.filter(|s| s.authored.background).map_or(fill, |s| s.background);
    let Some(style) = style else {
        if fill.a() > 0 {
            painter.rect_filled(rect, radius, fill);
        }
        return radius;
    };
    let reach = style.shadows.iter().filter(|s| !s.inset).fold(rect, |reach, shadow| reach.union(shadow.bounds(rect)));
    let outside = outer_painter(painter, outer, rect, reach);
    // A see-through surface shows only its glyph, so its shadow (a glow) is round, around the
    // glyph, rather than the square of a box no one sees, unless the sheet gives a radius.
    let glow = if fill.a() == 0 && !style.authored.radius { rect.width().min(rect.height()) / 2.0 } else { radius };
    for shadow in style.shadows.iter().rev().filter(|s| !s.inset) {
        shadow.paint(&outside, rect, glow, style.opacity);
    }
    if fill.a() > 0 {
        painter.rect_filled(rect, radius, fill);
    }
    for gradient in style.gradients.iter().rev().filter(|_| style.image > 0.0) {
        draw(painter, rect, gradient, radius, style.opacity * style.image);
    }
    edge(painter, rect, radius, style);
    radius
}

/// `rect` on whole pixels, when it stays a box there. egui puts a plain fill and a border on whole
/// pixels as it draws them, but not a gradient's mesh: a box at a fraction of a pixel (a device
/// panel's control, scaled) showed its gradient face a pixel past its border on one side.
fn on_pixels(painter: &Painter, rect: Rect) -> Rect {
    let snapped = egui::emath::GuiRounding::round_to_pixels(rect, painter.pixels_per_point());
    if snapped.is_positive() { snapped } else { rect }
}

/// What an element paints once its contents are: its outline, over them.
pub(in crate::kit) fn box_end(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    style: &super::Computed,
    outer: Option<Rect>,
) {
    if !rect.is_positive() || !rect.is_finite() {
        return;
    }
    if let Some((width, color, offset)) = style.outline() {
        let around = rect.expand(offset);
        if around.is_positive() {
            let stroke = egui::Stroke::new(width, color.gamma_multiply(style.opacity));
            let radius = if offset > 0.0 { radius + offset } else { radius };
            if style.value(suhina_style::property::Property::OutlineStyle)
                == suhina_style::value::Value::Keyword("dotted")
            {
                let painter = outer_painter(painter, outer, rect, around.expand(width));
                let shape = dot_shape(style);
                dotted_border(&painter, around.expand(width), radius + width, [width; 4], stroke.color, shape);
                return;
            }
            outer_painter(painter, outer, rect, around.expand(width)).rect_stroke(
                around,
                radius,
                stroke,
                egui::StrokeKind::Outside,
            );
        }
    }
}

/// An element's inset shadows and border. A border of one width all round follows the corners;
/// sides of different widths are drawn straight.
fn edge(painter: &Painter, rect: Rect, radius: f32, style: &super::Computed) {
    for shadow in style.shadows.iter().rev().filter(|s| s.inset) {
        shadow.paint(painter, rect, radius, style.opacity);
    }
    border(painter, rect, radius, style);
}

/// An element's border alone, for one whose background and inset shadows its caller painted.
pub(crate) fn border(painter: &Painter, rect: Rect, radius: f32, style: &super::Computed) {
    if !rect.is_positive() || !rect.is_finite() || style.border_width <= 0.0 || style.border.a() == 0 {
        return;
    }
    let color = style.border.gamma_multiply(style.opacity);
    let [top, right, bottom, left] = style.border_sides;
    match style.value(suhina_style::property::Property::BorderStyle) {
        suhina_style::value::Value::Keyword("none") => return,
        suhina_style::value::Value::Keyword("dotted") => {
            dotted_border(painter, rect, radius, style.border_sides, color, dot_shape(style));
            return;
        }
        _ => {}
    }
    if [top, right, bottom, left].iter().all(|side| *side == top) {
        painter.rect_stroke(rect, radius, egui::Stroke::new(top, color), egui::StrokeKind::Inside);
        return;
    }
    // Top and bottom take the corners; the sides fill between them. Wider than the box, the
    // sides meet without overlapping, so a translucent color is not drawn twice.
    let (x, y) = (rect.x_range(), rect.y_range());
    let top = top.min(rect.height());
    let bottom = bottom.min(rect.height() - top);
    let left = left.min(rect.width());
    let right = right.min(rect.width() - left);
    let sides = [
        Rect::from_x_y_ranges(x, egui::Rangef::new(y.min, y.min + top)),
        Rect::from_x_y_ranges(x, egui::Rangef::new(y.max - bottom, y.max)),
        Rect::from_x_y_ranges(egui::Rangef::new(x.min, x.min + left), egui::Rangef::new(y.min + top, y.max - bottom)),
        Rect::from_x_y_ranges(egui::Rangef::new(x.max - right, x.max), egui::Rangef::new(y.min + top, y.max - bottom)),
    ];
    for side in sides.into_iter().filter(|side| side.is_positive()) {
        painter.rect_filled(side.intersect(rect), 0.0, color);
    }
}

/// The shape of the dots an element draws dotted (`border-dot-shape`): round unless its rule
/// says square.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DotShape {
    /// Circles as wide as the border.
    #[default]
    Round,
    /// Crisp squares on the pixel grid, as the EITR panels draw their dotted lines; a border of
    /// these keeps square corners, its dots in straight rows.
    Square,
}

/// The dot shape `style` asks for (`border-dot-shape`).
pub fn dot_shape(style: &super::Computed) -> DotShape {
    if style.value(suhina_style::property::Property::BorderDotShape) == suhina_style::value::Value::Keyword("square") {
        DotShape::Square
    } else {
        DotShape::Round
    }
}

/// One dot `size` across centred on `center`, in `shape`.
pub fn dot(painter: &Painter, center: egui::Pos2, size: f32, color: Color32, shape: DotShape) {
    match shape {
        DotShape::Round => {
            painter.circle_filled(center, size / 2.0, color);
        }
        DotShape::Square => {
            let square = Rect::from_center_size(center, Vec2::splat(size));
            // On the pixel grid, so each dot is a sharp square rather than a blurred blob.
            let ppp = painter.pixels_per_point();
            let snap = |v: f32| (v * ppp).round() / ppp;
            let square = Rect::from_min_max(
                egui::pos2(snap(square.left()), snap(square.top())),
                egui::pos2(
                    snap(square.right()).max(snap(square.left()) + 1.0 / ppp),
                    snap(square.bottom()).max(snap(square.top()) + 1.0 / ppp),
                ),
            );
            painter.rect_filled(square, 0.0, color);
        }
    }
}

/// A dotted border (`border-style: dotted`): dots as wide as each side's border, a dot's
/// width apart, inside `rect`, in `shape` (`border-dot-shape`). Sides of one width follow the
/// corners (round dots) or keep them square (square dots); sides of different widths are dotted
/// straight, each along its own edge.
pub(crate) fn dotted_border(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    sides: [f32; 4],
    color: Color32,
    shape: DotShape,
) {
    if !rect.is_positive() {
        return;
    }
    let [top, right, bottom, left] = sides.map(|side| side.clamp(0.0, 32.0));
    if top == right && right == bottom && bottom == left {
        if top > 0.0 {
            let radius = if shape == DotShape::Square { 0.0 } else { (radius - top / 2.0).max(0.0) };
            dots_along(painter, &rounded_path(rect.shrink(top / 2.0), radius), top, color, true, shape);
        }
        return;
    }
    let lines = [
        (top, [rect.left_top() + Vec2::new(0.0, top / 2.0), rect.right_top() + Vec2::new(0.0, top / 2.0)]),
        (right, [rect.right_top() - Vec2::new(right / 2.0, 0.0), rect.right_bottom() - Vec2::new(right / 2.0, 0.0)]),
        (
            bottom,
            [rect.left_bottom() - Vec2::new(0.0, bottom / 2.0), rect.right_bottom() - Vec2::new(0.0, bottom / 2.0)],
        ),
        (left, [rect.left_top() + Vec2::new(left / 2.0, 0.0), rect.left_bottom() + Vec2::new(left / 2.0, 0.0)]),
    ];
    for (width, line) in lines {
        if width > 0.0 {
            dots_along(painter, &line, width, color, false, shape);
        }
    }
}

/// The outline of `rect` with corners of `radius`, as a closed list of points (the first is not
/// repeated at the end).
pub(crate) fn rounded_path(rect: Rect, radius: f32) -> Vec<egui::Pos2> {
    // A rect squeezed to nothing (or less) has no room for corners: clamp would panic (min > max).
    let radius = radius.clamp(0.0, (rect.width().min(rect.height()) / 2.0).max(0.0));
    if radius < 0.5 {
        return vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    }
    const STEPS: usize = 8;
    let corners = [
        (egui::Pos2::new(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (egui::Pos2::new(rect.right() - radius, rect.bottom() - radius), 0.0),
        (egui::Pos2::new(rect.left() + radius, rect.bottom() - radius), 90.0),
        (egui::Pos2::new(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let mut points = Vec::with_capacity(4 * (STEPS + 1));
    for (center, start) in corners {
        for step in 0..=STEPS {
            let angle = (start + 90.0 * step as f32 / STEPS as f32).to_radians();
            points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
        }
    }
    points
}

/// Dots `width` across along `path` in `shape`, upright whatever the path's direction (so square
/// dots round a corner stay squares), a dot's width apart: spaced evenly so that a closed
/// path's last gap is as wide as the others, and an open one starts and ends on a dot.
pub(crate) fn dots_along(
    painter: &Painter,
    path: &[egui::Pos2],
    width: f32,
    color: Color32,
    closed: bool,
    shape: DotShape,
) {
    if path.len() < 2 || width.is_nan() || width <= 0.0 || color.a() == 0 {
        return;
    }
    let mut segments: Vec<(egui::Pos2, egui::Pos2)> = path.windows(2).map(|w| (w[0], w[1])).collect();
    if closed && let (Some(first), Some(last)) = (path.first(), path.last()) {
        segments.push((*last, *first));
    }
    let length: f32 = segments.iter().map(|(a, b)| a.distance(*b)).sum();
    if !length.is_finite() || length <= 0.0 {
        return;
    }
    let pitch = width * 2.0;
    // At most 4096 dots on one path, however long it is.
    let count = ((length / pitch).round() as usize).clamp(1, 4096);
    let (count, pitch) = if closed { (count, length / count as f32) } else { (count + 1, length / count as f32) };
    let mut segment = 0;
    let mut walked = 0.0;
    for index in 0..count {
        let at = index as f32 * pitch;
        while let Some((a, b)) = segments.get(segment) {
            let span = a.distance(*b);
            if at <= walked + span || segment + 1 == segments.len() {
                let t = if span > 0.0 { ((at - walked) / span).clamp(0.0, 1.0) } else { 0.0 };
                dot(painter, a.lerp(*b, t), width, color, shape);
                break;
            }
            walked += span;
            segment += 1;
        }
    }
}

/// `painter` clipped by `outer`, the box that clips what is outside an element, for what the
/// element paints around its box `caster` as far as `reach`; `painter` itself where no such box
/// is known.
///
/// `outer` lets the painting pass the painter's own clip (a toolbar section's edge), but only as
/// far as `reach`, and only on a side where `caster` is whole inside that clip: a side that cuts
/// the caster is a viewport's edge (a scroll area scrolled part of the element out of view), and
/// what is beyond it is not the element's to paint over.
fn outer_painter(painter: &Painter, outer: Option<Rect>, caster: Rect, reach: Rect) -> Painter {
    let mut outside = painter.clone();
    if let Some(outer) = outer {
        outside.set_clip_rect(outer.intersect(passable(painter.clip_rect(), caster, reach)));
    }
    outside
}

/// `clip` widened to `reach` on each side where `caster` is inside it.
fn passable(clip: Rect, caster: Rect, reach: Rect) -> Rect {
    let mut wide = clip;
    if caster.min.x >= clip.min.x {
        wide.min.x = clip.min.x.min(reach.min.x);
    }
    if caster.min.y >= clip.min.y {
        wide.min.y = clip.min.y.min(reach.min.y);
    }
    if caster.max.x <= clip.max.x {
        wide.max.x = clip.max.x.max(reach.max.x);
    }
    if caster.max.y <= clip.max.y {
        wide.max.y = clip.max.y.max(reach.max.y);
    }
    wide
}

/// [`box_begin`] and [`box_end`] at once, for a control drawn and done in one go (tests).
#[cfg(test)]
pub(in crate::kit) fn surface_with(
    painter: &Painter,
    rect: Rect,
    radius: f32,
    fill: egui::Color32,
    style: Option<super::Computed>,
) -> f32 {
    let radius = box_begin(painter, rect, radius, fill, style.as_ref(), None);
    if let Some(style) = &style {
        box_end(painter, rect, radius, style, None);
    }
    radius
}

/// The shadows (a glow is a shadow without an offset) of `style`, cast by artwork: drawn into
/// `slot`, a place reserved under the artwork, as tinted copies of its `mesh`. Returns whether
/// there were any.
pub fn artwork_shadows(
    painter: &Painter,
    slot: egui::layers::ShapeIdx,
    mesh: &egui::Mesh,
    style: &super::Computed,
) -> bool {
    let copies: Vec<egui::Shape> = style
        .shadows
        .iter()
        .rev()
        .flat_map(|shadow| shadow.cast_by_artwork(mesh, style.opacity))
        .map(egui::Shape::mesh)
        .collect();
    if copies.is_empty() {
        return false;
    }
    painter.set(slot, egui::Shape::Vec(copies));
    true
}

/// `style`'s gradients without its outer shadows: for a surface whose artwork casts them itself
/// ([`artwork_shadows`]).
pub fn gradients_rounded(painter: &Painter, rect: Rect, radius: f32, mut style: super::Computed) -> bool {
    if !style.authored.radius {
        style.radius = radius;
    }
    style.radius = style.radius.min(rect.width().min(rect.height()) / 2.0).max(0.0);
    let shadows: Vec<_> = style.shadows.iter().filter(|s| s.inset).cloned().collect();
    style.shadows = shadows.into();
    background_with(painter, rect, &style)
}

/// `style`'s shadows and gradients in `rect`, with `radius` where the sheet gives none.
pub fn background_rounded(painter: &Painter, rect: Rect, radius: f32, mut style: super::Computed) -> bool {
    if !style.authored.radius {
        style.radius = radius;
    }
    // A shadow follows the surface's corners, never rounder than the surface can be.
    style.radius = style.radius.min(rect.width().min(rect.height()) / 2.0).max(0.0);
    background_with(painter, rect, &style)
}

pub fn background_with(painter: &Painter, rect: Rect, style: &super::Computed) -> bool {
    let mut painted = false;
    for shadow in style.shadows.iter().rev().filter(|s| !s.inset) {
        painted |= shadow.paint(painter, rect, style.radius, style.opacity);
    }
    for gradient in style.gradients.iter().rev().filter(|_| style.image > 0.0) {
        painted |= draw(painter, rect, gradient, style.radius, style.opacity * style.image);
    }
    for shadow in style.shadows.iter().rev().filter(|s| s.inset) {
        painted |= shadow.paint(painter, rect, style.radius, style.opacity);
    }
    painted
}

/// Meter fills keep their material anchored to the entire scale. The caller clips
/// the painter to the measured portion; shadows are drawn separately around it.
pub fn level_fill(painter: &Painter, scale: Rect, style: &super::Computed) -> bool {
    let mut painted = false;
    if style.authored.background {
        painter.rect_filled(scale, 0.0, style.background.gamma_multiply(style.opacity));
        painted = true;
    }
    for gradient in style.gradients.iter().rev() {
        painted |= draw(painter, scale, gradient, 0.0, style.opacity);
    }
    painted
}

pub fn level_glow(painter: &Painter, lit: Rect, style: &super::Computed) {
    for shadow in style.shadows.iter().rev().filter(|shadow| !shadow.inset) {
        shadow.paint(painter, lit, style.radius, style.opacity);
    }
}
