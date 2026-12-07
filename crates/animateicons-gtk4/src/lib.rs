//! Native [`gtk4`] + Cairo animated vector icon widget for [`animateicons_core`].

#![deny(missing_docs)]

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

pub use animateicons_core::{CompiledIcon, Icon, IconDef, Library};
use gtk4::cairo::{self, LineCap, LineJoin};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{DrawingArea, EventControllerMotion};
use kurbo::PathEl;

/// Creates a native `gtk4::DrawingArea` that animates `icon` on hover using Cairo.
#[must_use]
pub fn animated_icon_widget(
    icon: Icon,
    size_px: i32,
    rgba: (f64, f64, f64, f64),
    looping: Rc<Cell<bool>>,
) -> DrawingArea {
    let area = DrawingArea::new();
    area.set_content_width(size_px);
    area.set_content_height(size_px);

    let Ok(compiled) = icon.def().compile() else {
        return area;
    };
    let compiled = Rc::new(compiled);
    let started_at: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    let loop_origin = Instant::now();

    // Hover trigger via native EventControllerMotion
    let motion = EventControllerMotion::new();
    {
        let started_at = Rc::clone(&started_at);
        let area_weak = area.downgrade();
        motion.connect_enter(move |_, _, _| {
            started_at.set(Some(Instant::now()));
            if let Some(a) = area_weak.upgrade() {
                a.queue_draw();
            }
        });
    }
    area.add_controller(motion);

    // 60 FPS frame clock callback (only queues redraws while active or looping)
    {
        let started_at = Rc::clone(&started_at);
        let compiled = Rc::clone(&compiled);
        let looping = Rc::clone(&looping);
        area.add_tick_callback(move |widget, _| {
            if looping.get() {
                widget.queue_draw();
            } else if let Some(start) = started_at.get() {
                if start.elapsed().as_secs_f32() < compiled.total_duration {
                    widget.queue_draw();
                } else {
                    started_at.set(None);
                    widget.queue_draw();
                }
            }
            glib::ControlFlow::Continue
        });
    }

    // Native Cairo vector draw
    {
        let started_at = Rc::clone(&started_at);
        let compiled = Rc::clone(&compiled);
        let looping = Rc::clone(&looping);
        area.set_draw_func(move |_area, cr, width, height| {
            let (active, elapsed) = if looping.get() {
                let cycle = (compiled.total_duration + 0.35).max(0.1);
                (true, loop_origin.elapsed().as_secs_f32() % cycle)
            } else if let Some(start) = started_at.get() {
                (true, start.elapsed().as_secs_f32())
            } else {
                (false, 0.0)
            };

            draw_cairo(cr, f64::from(width), f64::from(height), &compiled, active, elapsed, rgba);
        });
    }

    area
}

/// Draws a [`CompiledIcon`] onto a Cairo context.
pub fn draw_cairo(
    cr: &cairo::Context,
    width: f64,
    height: f64,
    compiled: &CompiledIcon,
    active: bool,
    elapsed: f32,
    rgba: (f64, f64, f64, f64),
) {
    let side = width.min(height);
    if side <= 0.0 {
        return;
    }

    let scale = side / compiled.view_box;
    let ox = (width - compiled.view_box * scale) * 0.5;
    let oy = (height - compiled.view_box * scale) * 0.5;

    let mut evaluated = Vec::new();
    compiled.evaluate_into(active, elapsed, 1.0, &mut evaluated);

    let _ = cr.save();
    cr.translate(ox, oy);
    cr.scale(scale, scale);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);

    for item in &evaluated {
        cr.new_path();
        for el in item.path.elements() {
            match *el {
                PathEl::MoveTo(p) => cr.move_to(p.x, p.y),
                PathEl::LineTo(p) => cr.line_to(p.x, p.y),
                PathEl::QuadTo(p1, p2) => {
                    if let Ok((x0, y0)) = cr.current_point() {
                        let c1x = x0 + (2.0 / 3.0) * (p1.x - x0);
                        let c1y = y0 + (2.0 / 3.0) * (p1.y - y0);
                        let c2x = p2.x + (2.0 / 3.0) * (p1.x - p2.x);
                        let c2y = p2.y + (2.0 / 3.0) * (p1.y - p2.y);
                        cr.curve_to(c1x, c1y, c2x, c2y, p2.x, p2.y);
                    }
                }
                PathEl::CurveTo(p1, p2, p3) => cr.curve_to(p1.x, p1.y, p2.x, p2.y, p3.x, p3.y),
                PathEl::ClosePath => cr.close_path(),
            }
        }

        cr.set_source_rgba(rgba.0, rgba.1, rgba.2, rgba.3 * f64::from(item.opacity));
        if item.filled && item.stroked {
            let _ = cr.fill_preserve();
            cr.set_line_width(item.stroke_width);
            let _ = cr.stroke();
        } else if item.filled {
            let _ = cr.fill();
        } else if item.stroked {
            cr.set_line_width(item.stroke_width);
            let _ = cr.stroke();
        }
    }

    let _ = cr.restore();
}
