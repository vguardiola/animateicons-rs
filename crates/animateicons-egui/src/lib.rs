//! `egui` renderer and interactive widget for [`animateicons_core`] (all 1,500 icons).
//!
//! # Example
//! ```no_run
//! use animateicons_egui::{AnimatedIcon, Icon};
//!
//! fn toolbar(ui: &mut egui::Ui) {
//!     if ui.add(AnimatedIcon::new(Icon::LuSettings).size(24.0)).clicked() {
//!         // open settings
//!     }
//! }
//! ```

#![deny(missing_docs)]

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

pub use animateicons_core::{CompiledIcon, Easing, EvaluatedStroke, Icon, IconDef, Library};
use egui::{Color32, IdSalt, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, Widget};
use kurbo::PathEl;

/// Controls when an [`AnimatedIcon`] plays its animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trigger {
    /// Plays once whenever the pointer hovers the icon (matching AnimateIcons web behavior).
    #[default]
    Hover,
    /// Continuously loops the animation.
    Loop,
    /// Plays while `true`, resets to resting pose when `false`.
    Active(bool),
    /// Never animates (always resting pose).
    Static,
}

#[derive(Debug, Clone, Copy, Default)]
struct IconAnimState {
    playing: bool,
    start_time: f64,
    was_hovered: bool,
}

/// Lazily compiles and caches a [`CompiledIcon`] on first use.
#[must_use]
pub fn compiled_icon(icon: Icon) -> Option<Arc<CompiledIcon>> {
    static CACHE: OnceLock<RwLock<HashMap<Icon, Arc<CompiledIcon>>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| RwLock::new(HashMap::new()));

    if let Ok(guard) = lock.read()
        && let Some(found) = guard.get(&icon)
    {
        return Some(Arc::clone(found));
    }

    let compiled = Arc::new(icon.def().compile().ok()?);
    if let Ok(mut guard) = lock.write() {
        guard.insert(icon, Arc::clone(&compiled));
    }
    Some(compiled)
}

/// Interactive `egui` widget that renders and animates an [`Icon`].
pub struct AnimatedIcon {
    icon: Icon,
    size: f32,
    color: Option<Color32>,
    hover_color: Option<Color32>,
    duration_scale: f32,
    stroke_scale: f32,
    trigger: Trigger,
    sense: Sense,
    id_salt: Option<IdSalt>,
}

impl AnimatedIcon {
    /// Creates a new `24×24` hover-triggered animated icon widget.
    #[must_use]
    pub fn new(icon: Icon) -> Self {
        Self {
            icon,
            size: 24.0,
            color: None,
            hover_color: None,
            duration_scale: 1.0,
            stroke_scale: 1.0,
            trigger: Trigger::Hover,
            sense: Sense::click(),
            id_salt: None,
        }
    }

    /// Sets the logical pixel size (width and height).
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(4.0);
        self
    }

    /// Sets the stroke color (defaults to `ui.visuals().text_color()`).
    #[must_use]
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets an optional stroke color while hovered.
    #[must_use]
    pub fn hover_color(mut self, color: Color32) -> Self {
        self.hover_color = Some(color);
        self
    }

    /// Multiplies the animation duration (`0.5` = 2× faster, `2.0` = 2× slower).
    #[must_use]
    pub fn duration_scale(mut self, scale: f32) -> Self {
        self.duration_scale = scale.max(0.05);
        self
    }

    /// Multiplies the SVG stroke width (default `1.0`).
    #[must_use]
    pub fn stroke_scale(mut self, scale: f32) -> Self {
        self.stroke_scale = scale.max(0.25);
        self
    }

    /// Sets how the animation is triggered.
    #[must_use]
    pub fn trigger(mut self, trigger: Trigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Sets the `egui::Sense` (default `Sense::click()`).
    #[must_use]
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }

    /// Sets an explicit salt for the internal animation state ID.
    #[must_use]
    pub fn id_salt(mut self, salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id_salt = Some(IdSalt::new(salt));
        self
    }
}

impl Widget for AnimatedIcon {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), self.sense);

        if ui.is_rect_visible(rect) {
            let now = ui.ctx().input(|i| i.time);
            let state_id = self
                .id_salt
                .map_or(response.id, |salt| response.id.with(salt));

            let Some(compiled) = compiled_icon(self.icon) else {
                return response;
            };

            let total_dur = f64::from(compiled.total_duration * self.duration_scale);
            let mut state = ui
                .ctx()
                .data_mut(|d| d.get_temp::<IconAnimState>(state_id).unwrap_or_default());

            let hovered = response.hovered();
            let (active, elapsed) = match self.trigger {
                Trigger::Static => {
                    state.playing = false;
                    (false, 0.0_f32)
                }
                Trigger::Loop => {
                    if !state.playing {
                        state.playing = true;
                        state.start_time = now;
                    }
                    let cycle = (total_dur + 0.35).max(0.1);
                    let t = (now - state.start_time) % cycle;
                    ui.ctx().request_repaint();
                    (true, t as f32)
                }
                Trigger::Active(is_active) => {
                    if is_active && !state.playing {
                        state.playing = true;
                        state.start_time = now;
                    } else if !is_active {
                        state.playing = false;
                    }
                    if state.playing {
                        let t = now - state.start_time;
                        if t < total_dur {
                            ui.ctx().request_repaint();
                        }
                        (true, t as f32)
                    } else {
                        (false, 0.0)
                    }
                }
                Trigger::Hover => {
                    if hovered && !state.was_hovered {
                        state.playing = true;
                        state.start_time = now;
                    }
                    state.was_hovered = hovered;

                    if state.playing {
                        let t = now - state.start_time;
                        if t < total_dur {
                            ui.ctx().request_repaint();
                            (true, t as f32)
                        } else {
                            state.playing = false;
                            (false, 0.0)
                        }
                    } else {
                        (false, 0.0)
                    }
                }
            };

            ui.ctx().data_mut(|d| d.insert_temp(state_id, state));

            let base_color = self.color.unwrap_or_else(|| ui.visuals().text_color());
            let color = if hovered {
                self.hover_color.unwrap_or(base_color)
            } else {
                base_color
            };

            paint_compiled_icon(
                ui.painter(),
                rect,
                &compiled,
                active,
                elapsed,
                self.duration_scale,
                color,
                self.stroke_scale,
            );
        }

        response
    }
}

/// Paints a [`CompiledIcon`] into `rect` using the provided `egui::Painter`.
#[allow(clippy::too_many_arguments)]
pub fn paint_compiled_icon(
    painter: &Painter,
    rect: Rect,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    duration_scale: f32,
    color: Color32,
    stroke_scale: f32,
) {
    let side = rect.width().min(rect.height());
    if side <= 0.0 {
        return;
    }

    let scale = f64::from(side) / compiled.view_box;
    let offset_x = f64::from(rect.center().x) - compiled.view_box * 0.5 * scale;
    let offset_y = f64::from(rect.center().y) - compiled.view_box * 0.5 * scale;

    let tolerance = (0.2 / scale).clamp(0.005, 0.15);

    let mut evaluated = Vec::new();
    compiled.evaluate_into(active, elapsed, duration_scale, &mut evaluated);

    let mut subpaths: Vec<(Vec<Pos2>, bool)> = Vec::new();

    for item in &evaluated {
        subpaths.clear();
        let mut current: Vec<Pos2> = Vec::new();

        kurbo::flatten(item.path.elements().iter().copied(), tolerance, |el| {
            match el {
                PathEl::MoveTo(p) => {
                    if current.len() >= 2 {
                        subpaths.push((std::mem::take(&mut current), false));
                    } else {
                        current.clear();
                    }
                    current.push(map_pt(p, scale, offset_x, offset_y));
                }
                PathEl::LineTo(p) => {
                    let pt = map_pt(p, scale, offset_x, offset_y);
                    if current.last().is_none_or(|&prev| prev.distance_sq(pt) > 1e-4) {
                        current.push(pt);
                    }
                }
                PathEl::ClosePath => {
                    if current.len() >= 2 {
                        subpaths.push((std::mem::take(&mut current), true));
                    } else {
                        current.clear();
                    }
                }
                PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
            }
        });

        if current.len() >= 2 {
            subpaths.push((current, false));
        }

        let effective_color = color.gamma_multiply(item.opacity);
        let width = (item.stroke_width * scale) as f32 * stroke_scale;
        let egui_stroke = Stroke::new(width, effective_color);
        let cap_radius = width * 0.5;

        for (pts, closed) in subpaths.drain(..) {
            if item.filled && pts.len() >= 3 {
                painter.add(Shape::convex_polygon(
                    pts.clone(),
                    effective_color,
                    Stroke::NONE,
                ));
            }
            if item.stroked {
                if closed {
                    painter.add(Shape::closed_line(pts, egui_stroke));
                } else {
                    let first = pts.first().copied();
                    let last = pts.last().copied();
                    painter.add(Shape::line(pts, egui_stroke));
                    if let Some(p) = first {
                        painter.circle_filled(p, cap_radius, effective_color);
                    }
                    if let Some(p) = last {
                        painter.circle_filled(p, cap_radius, effective_color);
                    }
                }
            }
        }
    }
}

#[inline]
fn map_pt(p: kurbo::Point, scale: f64, ox: f64, oy: f64) -> Pos2 {
    Pos2::new((ox + p.x * scale) as f32, (oy + p.y * scale) as f32)
}
