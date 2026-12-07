//! SVG scene graph representation, compilation into `kurbo::BezPath`, and frame evaluation.

use kurbo::{Affine, BezPath, Circle, Ellipse, Line, Rect, RoundedRect, Shape as KurboShape};

use crate::Error;
use crate::anim::{EvaluatedPose, NodeAnimation};

/// Static geometric primitive from an SVG icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShapeKind {
    /// SVG `<path d="..." />`.
    Path(&'static str),
    /// SVG `<circle cx="..." cy="..." r="..." />`.
    Circle {
        /// Center X in `viewBox` coordinates.
        cx: f64,
        /// Center Y in `viewBox` coordinates.
        cy: f64,
        /// Radius in `viewBox` units.
        r: f64,
    },
    /// SVG `<ellipse cx="..." cy="..." rx="..." ry="..." />`.
    Ellipse {
        /// Center X in `viewBox` coordinates.
        cx: f64,
        /// Center Y in `viewBox` coordinates.
        cy: f64,
        /// Horizontal radius.
        rx: f64,
        /// Vertical radius.
        ry: f64,
    },
    /// SVG `<rect x="..." y="..." width="..." height="..." rx="..." ry="..." />`.
    Rect {
        /// Left X in `viewBox` coordinates.
        x: f64,
        /// Top Y in `viewBox` coordinates.
        y: f64,
        /// Width in `viewBox` units.
        width: f64,
        /// Height in `viewBox` units.
        height: f64,
        /// Corner X radius.
        rx: f64,
        /// Corner Y radius.
        ry: f64,
    },
    /// SVG `<line x1="..." y1="..." x2="..." y2="..." />`.
    Line {
        /// Start X.
        x1: f64,
        /// Start Y.
        y1: f64,
        /// End X.
        x2: f64,
        /// End Y.
        y2: f64,
    },
}

impl ShapeKind {
    /// Converts this primitive into a `kurbo::BezPath`.
    pub fn to_bez_path(self) -> Result<BezPath, Error> {
        match self {
            Self::Path(d) => BezPath::from_svg(d).map_err(|err| Error::InvalidSvgPath {
                path: d,
                reason: err.to_string(),
            }),
            Self::Circle { cx, cy, r } => Ok(Circle::new((cx, cy), r).to_path(0.05)),
            Self::Ellipse { cx, cy, rx, ry } => {
                Ok(Ellipse::new((cx, cy), (rx, ry), 0.0).to_path(0.05))
            }
            Self::Rect {
                x,
                y,
                width,
                height,
                rx,
                ry,
            } => {
                let r = rx.max(ry);
                let rect = Rect::new(x, y, x + width, y + height);
                if r > 0.0 {
                    Ok(RoundedRect::from_rect(rect, r).to_path(0.05))
                } else {
                    Ok(rect.to_path(0.05))
                }
            }
            Self::Line { x1, y1, x2, y2 } => Ok(Line::new((x1, y1), (x2, y2)).to_path(0.05)),
        }
    }
}

/// Node in an icon's static SVG tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Node {
    /// Leaf vector shape with optional fill, dash array, and animation.
    Shape {
        /// Geometric primitive.
        shape: ShapeKind,
        /// Whether the shape is filled with `currentColor`.
        filled: bool,
        /// Whether the shape is stroked with `currentColor`.
        stroked: bool,
        /// Optional `stroke-dasharray` length (for stroke-reveal animations).
        stroke_dasharray: Option<f64>,
        /// Optional per-shape animation.
        anim: Option<NodeAnimation>,
    },
    /// Grouping container (`<g>`) whose transform & opacity cascade to children.
    Group {
        /// Optional group animation.
        anim: Option<NodeAnimation>,
        /// Child nodes.
        children: &'static [Node],
    },
}

impl Node {
    /// Convenience constructor for a static stroked `<path>`.
    #[must_use]
    pub const fn path(d: &'static str) -> Self {
        Self::Shape {
            shape: ShapeKind::Path(d),
            filled: false,
            stroked: true,
            stroke_dasharray: None,
            anim: None,
        }
    }

    /// Convenience constructor for an animated stroked `<path>`.
    #[must_use]
    pub const fn animated_path(d: &'static str, anim: NodeAnimation) -> Self {
        Self::Shape {
            shape: ShapeKind::Path(d),
            filled: false,
            stroked: true,
            stroke_dasharray: None,
            anim: Some(anim),
        }
    }

    /// Convenience constructor for an animated stroked `<path>` with `stroke-dasharray`.
    #[must_use]
    pub const fn dashed_path(d: &'static str, dasharray: f64, anim: NodeAnimation) -> Self {
        Self::Shape {
            shape: ShapeKind::Path(d),
            filled: false,
            stroked: true,
            stroke_dasharray: Some(dasharray),
            anim: Some(anim),
        }
    }

    fn max_duration(&self) -> f32 {
        match self {
            Self::Shape { anim, .. } => anim.map_or(0.0, |a| a.max_duration()),
            Self::Group { anim, children } => {
                let own = anim.map_or(0.0, |a| a.max_duration());
                children
                    .iter()
                    .map(Self::max_duration)
                    .fold(own, f32::max)
            }
        }
    }
}

/// Complete declarative definition of an animated SVG icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconDef {
    /// AnimateIcons registry identifier (e.g. `"lu-bell-ring"`).
    pub id: &'static str,
    /// Human-readable icon name (e.g. `"bell-ring"`).
    pub name: &'static str,
    /// Square `viewBox` size (typically `24.0`).
    pub view_box: f64,
    /// Base SVG stroke width in `viewBox` units (typically `2.0` for Lucide, `1.5` for Huge).
    pub stroke_width: f64,
    /// Optional animation applied to the root `<svg>`.
    pub root_anim: Option<NodeAnimation>,
    /// Top-level SVG children.
    pub children: &'static [Node],
}

impl IconDef {
    /// Returns the total animation duration in seconds (at `duration_scale = 1.0`).
    #[must_use]
    pub fn total_duration(&self) -> f32 {
        let root = self.root_anim.map_or(0.0, |a| a.max_duration());
        let dur = self
            .children
            .iter()
            .map(Node::max_duration)
            .fold(root, f32::max);
        if dur > 0.0 { dur } else { 0.6 }
    }

    /// Compiles all SVG paths and precomputes bounding boxes for fast per-frame evaluation.
    pub fn compile(&self) -> Result<CompiledIcon, Error> {
        let mut children = Vec::with_capacity(self.children.len());
        for node in self.children {
            children.push(CompiledNode::compile(node)?);
        }

        let view_box_rect = Rect::new(0.0, 0.0, self.view_box, self.view_box);
        Ok(CompiledIcon {
            id: self.id,
            name: self.name,
            view_box: self.view_box,
            stroke_width: self.stroke_width,
            total_duration: self.total_duration(),
            root_anim: self.root_anim,
            root_bbox: view_box_rect,
            children,
        })
    }
}

enum CompiledNode {
    Shape {
        path: BezPath,
        bbox: Rect,
        arc_len: f64,
        filled: bool,
        stroked: bool,
        stroke_dasharray: Option<f64>,
        anim: Option<NodeAnimation>,
    },
    Group {
        bbox: Rect,
        anim: Option<NodeAnimation>,
        children: Vec<CompiledNode>,
    },
}

impl CompiledNode {
    fn compile(node: &Node) -> Result<Self, Error> {
        match *node {
            Node::Shape {
                shape,
                filled,
                stroked,
                stroke_dasharray,
                anim,
            } => {
                let path = shape.to_bez_path()?;
                let bbox = path.bounding_box();
                let arc_len = if anim.is_some_and(|a| a.path_length.is_some()) {
                    path.perimeter(0.05)
                } else {
                    0.0
                };
                Ok(Self::Shape {
                    path,
                    bbox,
                    arc_len,
                    filled,
                    stroked,
                    stroke_dasharray,
                    anim,
                })
            }
            Node::Group { anim, children } => {
                let mut compiled = Vec::with_capacity(children.len());
                let mut bbox: Option<Rect> = None;
                for child in children {
                    let c = Self::compile(child)?;
                    let cb = c.bbox();
                    bbox = Some(match bbox {
                        Some(acc) => acc.union(cb),
                        None => cb,
                    });
                    compiled.push(c);
                }
                Ok(Self::Group {
                    bbox: bbox.unwrap_or(Rect::ZERO),
                    anim,
                    children: compiled,
                })
            }
        }
    }

    fn bbox(&self) -> Rect {
        match self {
            Self::Shape { bbox, .. } | Self::Group { bbox, .. } => *bbox,
        }
    }
}

/// A single evaluated vector primitive ready to be rendered by any GUI backend.
#[derive(Debug, Clone)]
pub struct EvaluatedStroke {
    /// Path already transformed into `viewBox` coordinates (and trimmed/dashed if applicable).
    pub path: BezPath,
    /// Effective opacity in `0.0..=1.0`.
    pub opacity: f32,
    /// Stroke width in `viewBox` units.
    pub stroke_width: f64,
    /// Whether this path should be filled.
    pub filled: bool,
    /// Whether this path should be stroked.
    pub stroked: bool,
}

/// Pre-compiled icon ready for zero-parse per-frame evaluation.
pub struct CompiledIcon {
    /// Registry ID.
    pub id: &'static str,
    /// Icon name.
    pub name: &'static str,
    /// Square `viewBox` size.
    pub view_box: f64,
    /// Base stroke width.
    pub stroke_width: f64,
    /// Base total duration in seconds.
    pub total_duration: f32,
    root_anim: Option<NodeAnimation>,
    root_bbox: Rect,
    children: Vec<CompiledNode>,
}

impl CompiledIcon {
    /// Evaluates the icon into `out` at `elapsed` seconds (or resting pose when `active == false`).
    pub fn evaluate_into(
        &self,
        active: bool,
        elapsed: f32,
        duration_scale: f32,
        out: &mut Vec<EvaluatedStroke>,
    ) {
        out.clear();

        let (root_affine, root_opacity) = match (active, self.root_anim) {
            (true, Some(anim)) => {
                let pose = anim.evaluate(elapsed, duration_scale);
                let origin = anim.origin.resolve(self.root_bbox);
                (pose.to_affine(origin), pose.opacity)
            }
            _ => (Affine::IDENTITY, 1.0),
        };

        for child in &self.children {
            self.eval_node(
                child,
                active,
                elapsed,
                duration_scale,
                root_affine,
                root_opacity,
                out,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn eval_node(
        &self,
        node: &CompiledNode,
        active: bool,
        elapsed: f32,
        duration_scale: f32,
        parent_affine: Affine,
        parent_opacity: f32,
        out: &mut Vec<EvaluatedStroke>,
    ) {
        match node {
            CompiledNode::Group {
                bbox,
                anim,
                children,
            } => {
                let (local_affine, local_opacity) = match (active, anim) {
                    (true, Some(anim)) => {
                        let pose = anim.evaluate(elapsed, duration_scale);
                        let origin = anim.origin.resolve(*bbox);
                        (pose.to_affine(origin), pose.opacity)
                    }
                    _ => (Affine::IDENTITY, 1.0),
                };

                let combined_affine = parent_affine * local_affine;
                let combined_opacity = parent_opacity * local_opacity;

                for child in children {
                    self.eval_node(
                        child,
                        active,
                        elapsed,
                        duration_scale,
                        combined_affine,
                        combined_opacity,
                        out,
                    );
                }
            }
            CompiledNode::Shape {
                path,
                bbox,
                arc_len,
                filled,
                stroked,
                stroke_dasharray,
                anim,
            } => {
                let pose = match (active, anim) {
                    (true, Some(anim)) => anim.evaluate(elapsed, duration_scale),
                    _ => EvaluatedPose::IDENTITY,
                };
                let opacity = parent_opacity * pose.opacity;
                if opacity <= 0.001 {
                    return;
                }

                let local_affine = match (active, anim) {
                    (true, Some(anim)) => {
                        let origin = anim.origin.resolve(*bbox);
                        pose.to_affine(origin)
                    }
                    _ => Affine::IDENTITY,
                };

                let combined = parent_affine * local_affine;
                let mut final_path = if let Some(pl) = pose.path_length {
                    if pl <= 1e-3 {
                        return;
                    } else if pl < 0.999 && *arc_len > 1e-3 {
                        let visible = (*arc_len) * pl;
                        let gap = (*arc_len) * 2.0;
                        kurbo::dash(path.elements().iter().copied(), 0.0, &[visible, gap])
                            .collect::<BezPath>()
                    } else {
                        path.clone()
                    }
                } else {
                    match (*stroke_dasharray, pose.stroke_dashoffset) {
                        (Some(dash), Some(offset)) if dash > 0.0 && offset.abs() > 1e-3 => {
                            if offset >= dash - 1e-3 {
                                return;
                            }
                            kurbo::dash(path.elements().iter().copied(), offset, &[dash, dash])
                                .collect::<BezPath>()
                        }
                        _ => path.clone(),
                    }
                };

                final_path.apply_affine(combined);

                out.push(EvaluatedStroke {
                    path: final_path,
                    opacity,
                    stroke_width: self.stroke_width,
                    filled: *filled,
                    stroked: *stroked,
                });
            }
        }
    }
}
