//! Compact JSON catalog exporter matching the shared `animateicons-rs` web contract.

use animateicons_core::{Easing, Icon, Library, Node, NodeAnimation, Origin, ShapeKind, Track};
use serde::Serialize;

#[derive(Serialize)]
struct WebIcon<'a> {
    id: &'a str,
    n: &'a str,
    v: String,
    l: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    vb: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sw: Option<f64>,
    d: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    ra: Option<AnimObj>,
    c: Vec<NodeObj<'a>>,
}

#[derive(Serialize)]
struct NodeObj<'a> {
    t: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    d: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    r: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rx: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ry: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    y: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    w: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    h: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    x1: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    y1: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    x2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    y2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    f: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    s: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    da: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    a: Option<AnimObj>,
    #[serde(skip_serializing_if = "Option::is_none")]
    c: Option<Vec<NodeObj<'a>>>,
}

impl<'a> NodeObj<'a> {
    fn empty(t: &'static str) -> Self {
        Self {
            t,
            d: None,
            cx: None,
            cy: None,
            r: None,
            rx: None,
            ry: None,
            x: None,
            y: None,
            w: None,
            h: None,
            x1: None,
            y1: None,
            x2: None,
            y2: None,
            f: None,
            s: None,
            da: None,
            a: None,
            c: None,
        }
    }
}

#[derive(Serialize)]
struct AnimObj {
    #[serde(rename = "box", skip_serializing_if = "Option::is_none")]
    origin_box: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    o: Option<String>,
    tr: Vec<TrackObj>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum EasingVal {
    Named(&'static str),
    Bezier([f32; 4]),
}

#[derive(Serialize)]
struct TrackObj {
    p: &'static str,
    k: Vec<f32>,
    d: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    dl: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    t: Option<Vec<f32>>,
    e: EasingVal,
}

/// Serializes all icons in [`Icon::ALL`] into the compact web catalog JSON schema.
pub fn dump_web_catalog() -> Result<String, serde_json::Error> {
    let items: Vec<WebIcon<'_>> = Icon::ALL.iter().copied().map(build_web_icon).collect();
    serde_json::to_string(&items)
}

fn build_web_icon(icon: Icon) -> WebIcon<'static> {
    let def = icon.def();
    let lib = match icon.library() {
        Library::Lucide => "lucide",
        Library::Huge => "huge",
    };
    let vb = if (def.view_box - 24.0).abs() < 1e-4 {
        None
    } else {
        Some(def.view_box)
    };
    let sw = if (def.stroke_width - 2.0).abs() < 1e-4 {
        None
    } else {
        Some(def.stroke_width)
    };
    let effective_vb = if def.view_box.abs() > 1e-6 {
        def.view_box
    } else {
        24.0
    };

    WebIcon {
        id: def.id,
        n: def.name,
        v: format!("Icon::{icon:?}"),
        l: lib,
        vb,
        sw,
        d: round3(def.total_duration()),
        ra: def.root_anim.map(|anim| convert_anim(anim, effective_vb)),
        c: def
            .children
            .iter()
            .map(|node| convert_node(node, effective_vb))
            .collect(),
    }
}

fn convert_node<'a>(node: &'a Node, vb: f64) -> NodeObj<'a> {
    match node {
        Node::Group { anim, children } => {
            let mut obj = NodeObj::empty("g");
            obj.a = anim.map(|a| convert_anim(a, vb));
            obj.c = Some(
                children
                    .iter()
                    .map(|child| convert_node(child, vb))
                    .collect(),
            );
            obj
        }
        Node::Shape {
            shape,
            filled,
            stroked,
            stroke_dasharray,
            anim,
        } => {
            let mut obj = match *shape {
                ShapeKind::Path(d) => {
                    let mut n = NodeObj::empty("path");
                    n.d = Some(d);
                    n
                }
                ShapeKind::Circle { cx, cy, r } => {
                    let mut n = NodeObj::empty("circle");
                    n.cx = Some(cx);
                    n.cy = Some(cy);
                    n.r = Some(r);
                    n
                }
                ShapeKind::Ellipse { cx, cy, rx, ry } => {
                    let mut n = NodeObj::empty("ellipse");
                    n.cx = Some(cx);
                    n.cy = Some(cy);
                    n.rx = Some(rx);
                    n.ry = Some(ry);
                    n
                }
                ShapeKind::Rect {
                    x,
                    y,
                    width,
                    height,
                    rx,
                    ry,
                } => {
                    let mut n = NodeObj::empty("rect");
                    n.x = Some(x);
                    n.y = Some(y);
                    n.w = Some(width);
                    n.h = Some(height);
                    n.rx = (rx != 0.0).then_some(rx);
                    n.ry = (ry != 0.0).then_some(ry);
                    n
                }
                ShapeKind::Line { x1, y1, x2, y2 } => {
                    let mut n = NodeObj::empty("line");
                    n.x1 = Some(x1);
                    n.y1 = Some(y1);
                    n.x2 = Some(x2);
                    n.y2 = Some(y2);
                    n
                }
            };

            if *filled {
                obj.f = Some(true);
            }
            if !*stroked {
                obj.s = Some(false);
            }
            obj.da = *stroke_dasharray;
            obj.a = anim.map(|a| convert_anim(a, vb));
            obj
        }
    }
}

fn convert_anim(anim: NodeAnimation, vb: f64) -> AnimObj {
    let (origin_box, o) = match anim.origin {
        Origin::Center => (None, None),
        Origin::BBox(fx, fy) => (
            Some("fill"),
            Some(format!("{}% {}%", round2(fx * 100.0), round2(fy * 100.0))),
        ),
        Origin::ViewBox(x, y) => (
            Some("view"),
            Some(format!(
                "{}% {}%",
                round2((x / vb) * 100.0),
                round2((y / vb) * 100.0)
            )),
        ),
    };

    let props: [(&'static str, Option<Track>); 11] = [
        ("x", anim.x),
        ("y", anim.y),
        ("rot", anim.rotate_deg),
        ("s", anim.scale),
        ("sx", anim.scale_x),
        ("sy", anim.scale_y),
        ("skx", anim.skew_x_deg),
        ("sky", anim.skew_y_deg),
        ("op", anim.opacity),
        ("do", anim.stroke_dashoffset),
        ("pl", anim.path_length),
    ];

    let mut tr = Vec::new();
    for (prop_name, maybe_track) in props {
        if let Some(track) = maybe_track {
            tr.push(convert_track(prop_name, track));
        }
    }

    AnimObj { origin_box, o, tr }
}

fn convert_track(prop: &'static str, track: Track) -> TrackObj {
    let easing = match track.easing {
        Easing::Linear => EasingVal::Named("lin"),
        Easing::EaseIn => EasingVal::Named("in"),
        Easing::EaseOut => EasingVal::Named("out"),
        Easing::EaseInOut => EasingVal::Named("io"),
        Easing::CubicBezier(x1, y1, x2, y2) => {
            EasingVal::Bezier([round4(x1), round4(y1), round4(x2), round4(y2)])
        }
    };

    TrackObj {
        p: prop,
        k: track.keyframes.iter().copied().map(round4).collect(),
        d: round4(track.duration),
        dl: (track.delay > 1e-5).then(|| round4(track.delay)),
        t: track.times.map(|ts| ts.iter().copied().map(round4).collect()),
        e: easing,
    }
}

#[inline]
fn round2(v: f64) -> f64 {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { 0.0 } else { r }
}

#[inline]
fn round3(v: f32) -> f32 {
    let r = (v * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

#[inline]
fn round4(v: f32) -> f32 {
    let r = (v * 10_000.0).round() / 10_000.0;
    if r == 0.0 { 0.0 } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_web_catalog_serializes_all_1500_icons() -> Result<(), Box<dyn std::error::Error>> {
        let json = dump_web_catalog()?;
        let parsed: serde_json::Value = serde_json::from_str(&json)?;
        let arr = parsed
            .as_array()
            .ok_or("catalog JSON should be a top-level array")?;
        assert_eq!(arr.len(), 1500);

        let first = arr.first().ok_or("catalog should not be empty")?;
        assert!(first.get("id").is_some());
        assert!(first.get("n").is_some());
        assert!(first.get("v").is_some());
        assert!(first.get("l").is_some());
        assert!(first.get("d").is_some());
        assert!(first.get("c").is_some());
        Ok(())
    }
}
