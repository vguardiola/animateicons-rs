//! Native [`iced`] `Canvas` widget for [`animateicons_core`] (all 1,500 icons).

#![deny(missing_docs)]

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Instant;

pub use animateicons_core::{CompiledIcon, Easing, Icon, IconDef, Library};
use iced::event::Status;
use iced::mouse;
use iced::widget::canvas::{
    Canvas, Event, Frame, Geometry, LineCap, LineJoin, Path, Program, Stroke,
};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme};
use kurbo::PathEl;

/// Lazily compiles and caches a [`CompiledIcon`].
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

/// Interactive Iced canvas program that renders an animated [`Icon`].
pub struct AnimatedIconProgram<Message> {
    icon: Icon,
    size: f32,
    color: Color,
    hover_color: Option<Color>,
    duration_scale: f32,
    stroke_scale: f32,
    looping: bool,
    now: Instant,
    on_click: Option<Message>,
}

/// Internal hover/playback state stored by Iced's `Canvas`.
#[derive(Debug, Default)]
pub struct State {
    hovered: bool,
    playing: bool,
    started_at: Option<Instant>,
}

impl<Message: Clone + 'static> AnimatedIconProgram<Message> {
    /// Creates a new animated icon canvas program.
    #[must_use]
    pub fn new(icon: Icon, now: Instant) -> Self {
        Self {
            icon,
            size: 32.0,
            color: Color::WHITE,
            hover_color: None,
            duration_scale: 1.0,
            stroke_scale: 1.0,
            looping: false,
            now,
            on_click: None,
        }
    }

    /// Sets the logical pixel size.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(4.0);
        self
    }

    /// Sets the resting stroke/fill color.
    #[must_use]
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets an optional hover color.
    #[must_use]
    pub fn hover_color(mut self, color: Color) -> Self {
        self.hover_color = Some(color);
        self
    }

    /// Multiplies the animation duration.
    #[must_use]
    pub fn duration_scale(mut self, scale: f32) -> Self {
        self.duration_scale = scale.max(0.05);
        self
    }

    /// Multiplies the SVG stroke width.
    #[must_use]
    pub fn stroke_scale(mut self, scale: f32) -> Self {
        self.stroke_scale = scale.max(0.25);
        self
    }

    /// Enables continuous looping.
    #[must_use]
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    /// Emits `message` when clicked.
    #[must_use]
    pub fn on_click(mut self, message: Message) -> Self {
        self.on_click = Some(message);
        self
    }

    /// Converts this program into an `iced::Element`.
    #[must_use]
    pub fn view(self) -> Element<'static, Message> {
        let size = self.size;
        Canvas::new(self)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into()
    }
}

impl<Message: Clone> Program<Message> for AnimatedIconProgram<Message> {
    type State = State;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (Status, Option<Message>) {
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let is_over = cursor.is_over(bounds);
                if is_over && !state.hovered {
                    state.playing = true;
                    state.started_at = Some(self.now);
                }
                state.hovered = is_over;
                (Status::Ignored, None)
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if cursor.is_over(bounds) =>
            {
                state.playing = true;
                state.started_at = Some(self.now);
                if let Some(msg) = self.on_click.clone() {
                    return (Status::Captured, Some(msg));
                }
                (Status::Ignored, None)
            }
            _ => (Status::Ignored, None),
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let Some(compiled) = compiled_icon(self.icon) else {
            return vec![frame.into_geometry()];
        };

        let total = compiled.total_duration * self.duration_scale;
        let (active, elapsed) = if self.looping {
            let cycle = (total + 0.35).max(0.1);
            let t = self.now.elapsed().as_secs_f32();
            // Use monotonic start if set, else wrap using total
            let elapsed = state
                .started_at
                .map_or(t, |s| self.now.saturating_duration_since(s).as_secs_f32())
                % cycle;
            (true, elapsed)
        } else if state.playing {
            let elapsed = state
                .started_at
                .map_or(0.0, |s| self.now.saturating_duration_since(s).as_secs_f32());
            if elapsed < total {
                (true, elapsed)
            } else {
                (false, 0.0)
            }
        } else {
            (false, 0.0)
        };

        let base_color = if state.hovered {
            self.hover_color.unwrap_or(self.color)
        } else {
            self.color
        };

        draw_compiled_icon(
            &mut frame,
            &compiled,
            active,
            elapsed,
            self.duration_scale,
            base_color,
            self.stroke_scale,
        );

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) && self.on_click.is_some() {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

/// Draws a [`CompiledIcon`] directly into an `iced::widget::canvas::Frame`.
pub fn draw_compiled_icon(
    frame: &mut Frame,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    duration_scale: f32,
    color: Color,
    stroke_scale: f32,
) {
    let size = frame.size();
    let side = size.width.min(size.height);
    if side <= 0.0 {
        return;
    }

    let scale = side / compiled.view_box as f32;
    let ox = (size.width - compiled.view_box as f32 * scale) * 0.5;
    let oy = (size.height - compiled.view_box as f32 * scale) * 0.5;

    let mut evaluated = Vec::new();
    compiled.evaluate_into(active, elapsed, duration_scale, &mut evaluated);

    for item in &evaluated {
        let path = Path::new(|b| {
            for el in item.path.elements() {
                match *el {
                    PathEl::MoveTo(p) => b.move_to(map_pt(p, scale, ox, oy)),
                    PathEl::LineTo(p) => b.line_to(map_pt(p, scale, ox, oy)),
                    PathEl::QuadTo(p1, p2) => {
                        b.quadratic_curve_to(
                            map_pt(p1, scale, ox, oy),
                            map_pt(p2, scale, ox, oy),
                        );
                    }
                    PathEl::CurveTo(p1, p2, p3) => {
                        b.bezier_curve_to(
                            map_pt(p1, scale, ox, oy),
                            map_pt(p2, scale, ox, oy),
                            map_pt(p3, scale, ox, oy),
                        );
                    }
                    PathEl::ClosePath => b.close(),
                }
            }
        });

        let c = Color {
            a: (color.a * item.opacity).clamp(0.0, 1.0),
            ..color
        };

        if item.filled {
            frame.fill(&path, c);
        }
        if item.stroked {
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(c)
                    .with_width(item.stroke_width as f32 * scale * stroke_scale)
                    .with_line_cap(LineCap::Round)
                    .with_line_join(LineJoin::Round),
            );
        }
    }
}

#[inline]
fn map_pt(p: kurbo::Point, scale: f32, ox: f32, oy: f32) -> Point {
    Point::new(ox + p.x as f32 * scale, oy + p.y as f32 * scale)
}
