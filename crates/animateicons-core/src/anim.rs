//! Keyframe tracks, transform origins, and pose evaluation.

use kurbo::{Affine, Point, Rect};

use crate::easing::Easing;

/// Transform origin for rotation and scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// Center of the element's bounding box (`50% 50%`).
    Center,
    /// Relative position `(fx, fy)` inside the element's bounding box (`0.0..=1.0`).
    BBox(f64, f64),
    /// Absolute point `(x, y)` in SVG `viewBox` coordinates (e.g. `12.0, 12.0`).
    ViewBox(f64, f64),
}

impl Origin {
    /// Resolves this origin into a concrete point in `viewBox` coordinates.
    #[must_use]
    pub fn resolve(self, bbox: Rect) -> Point {
        match self {
            Self::Center => bbox.center(),
            Self::BBox(fx, fy) => Point::new(
                bbox.x0 + bbox.width() * fx,
                bbox.y0 + bbox.height() * fy,
            ),
            Self::ViewBox(x, y) => Point::new(x, y),
        }
    }
}

/// A single animated scalar property defined by keyframes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Track {
    /// Keyframe values in order (at least 1 value).
    pub keyframes: &'static [f32],
    /// Optional normalized timestamps (`0.0..=1.0`) matching `keyframes`.
    /// When `None`, keyframes are spaced evenly.
    pub times: Option<&'static [f32]>,
    /// Base duration in seconds (at `duration_scale = 1.0`).
    pub duration: f32,
    /// Base delay in seconds before this track starts.
    pub delay: f32,
    /// Easing curve applied to each keyframe segment.
    pub easing: Easing,
}

impl Track {
    /// Creates a track with evenly spaced keyframes and zero delay.
    #[must_use]
    pub const fn new(keyframes: &'static [f32], duration: f32, easing: Easing) -> Self {
        Self {
            keyframes,
            times: None,
            duration,
            delay: 0.0,
            easing,
        }
    }

    /// Attaches explicit normalized keyframe timestamps (`0.0..=1.0`).
    #[must_use]
    pub const fn with_times(mut self, times: &'static [f32]) -> Self {
        self.times = Some(times);
        self
    }

    /// Attaches a base delay in seconds.
    #[must_use]
    pub const fn with_delay(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
    }

    /// Total time in seconds from `t = 0` until this track finishes.
    #[must_use]
    pub fn end_time(&self) -> f32 {
        self.delay + self.duration
    }

    /// Evaluates the track at `elapsed` seconds, scaled by `duration_scale`.
    #[must_use]
    pub fn evaluate(&self, elapsed: f32, duration_scale: f32) -> f32 {
        let len = self.keyframes.len();
        if len == 0 {
            return 0.0;
        }
        if len == 1 {
            return self.keyframes[0];
        }

        let scale = duration_scale.max(0.01);
        let delay = self.delay * scale;
        let duration = self.duration * scale;

        if elapsed <= delay {
            return self.keyframes[0];
        }
        if duration <= f32::EPSILON || elapsed >= delay + duration {
            return self.keyframes[len - 1];
        }

        let progress = ((elapsed - delay) / duration).clamp(0.0, 1.0);
        let seg_count = len - 1;

        for i in 0..seg_count {
            let t0 = self.keyframe_time(i, seg_count);
            let t1 = self.keyframe_time(i + 1, seg_count);
            if progress <= t1 || i + 1 == seg_count {
                let span = t1 - t0;
                let local_t = if span <= f32::EPSILON {
                    1.0
                } else {
                    ((progress - t0) / span).clamp(0.0, 1.0)
                };
                let eased = self.easing.sample(local_t);
                let v0 = self.keyframes[i];
                let v1 = self.keyframes[i + 1];
                return v0 + (v1 - v0) * eased;
            }
        }

        self.keyframes[len - 1]
    }

    #[inline]
    fn keyframe_time(&self, idx: usize, seg_count: usize) -> f32 {
        if let Some(times) = self.times
            && let Some(&t) = times.get(idx)
        {
            return t;
        }
        idx as f32 / seg_count as f32
    }
}

/// Complete animation specification for an SVG node (root, `<g>`, or shape).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeAnimation {
    /// Transform origin used for rotation, skew, and scaling.
    pub origin: Origin,
    /// Horizontal translation in `viewBox` units.
    pub x: Option<Track>,
    /// Vertical translation in `viewBox` units.
    pub y: Option<Track>,
    /// Clockwise rotation in degrees.
    pub rotate_deg: Option<Track>,
    /// Uniform scale factor.
    pub scale: Option<Track>,
    /// Horizontal scale factor (multiplies with `scale` if both are present).
    pub scale_x: Option<Track>,
    /// Vertical scale factor (multiplies with `scale` if both are present).
    pub scale_y: Option<Track>,
    /// Horizontal skew angle in degrees.
    pub skew_x_deg: Option<Track>,
    /// Vertical skew angle in degrees.
    pub skew_y_deg: Option<Track>,
    /// Opacity multiplier in `0.0..=1.0`.
    pub opacity: Option<Track>,
    /// Animated `stroke-dashoffset` in `viewBox` units.
    pub stroke_dashoffset: Option<Track>,
    /// Animated normalized `pathLength` reveal in `0.0..=1.0`.
    pub path_length: Option<Track>,
}

impl NodeAnimation {
    /// Creates an empty animation with `Origin::Center`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            origin: Origin::Center,
            x: None,
            y: None,
            rotate_deg: None,
            scale: None,
            scale_x: None,
            scale_y: None,
            skew_x_deg: None,
            skew_y_deg: None,
            opacity: None,
            stroke_dashoffset: None,
            path_length: None,
        }
    }

    /// Sets the transform origin.
    #[must_use]
    pub const fn with_origin(mut self, origin: Origin) -> Self {
        self.origin = origin;
        self
    }

    /// Sets the horizontal translation track.
    #[must_use]
    pub const fn with_x(mut self, track: Track) -> Self {
        self.x = Some(track);
        self
    }

    /// Sets the vertical translation track.
    #[must_use]
    pub const fn with_y(mut self, track: Track) -> Self {
        self.y = Some(track);
        self
    }

    /// Sets the rotation track (degrees).
    #[must_use]
    pub const fn with_rotate(mut self, track: Track) -> Self {
        self.rotate_deg = Some(track);
        self
    }

    /// Sets the uniform scale track.
    #[must_use]
    pub const fn with_scale(mut self, track: Track) -> Self {
        self.scale = Some(track);
        self
    }

    /// Sets the horizontal scale track.
    #[must_use]
    pub const fn with_scale_x(mut self, track: Track) -> Self {
        self.scale_x = Some(track);
        self
    }

    /// Sets the vertical scale track.
    #[must_use]
    pub const fn with_scale_y(mut self, track: Track) -> Self {
        self.scale_y = Some(track);
        self
    }

    /// Sets the horizontal skew track (degrees).
    #[must_use]
    pub const fn with_skew_x(mut self, track: Track) -> Self {
        self.skew_x_deg = Some(track);
        self
    }

    /// Sets the vertical skew track (degrees).
    #[must_use]
    pub const fn with_skew_y(mut self, track: Track) -> Self {
        self.skew_y_deg = Some(track);
        self
    }

    /// Sets the opacity track.
    #[must_use]
    pub const fn with_opacity(mut self, track: Track) -> Self {
        self.opacity = Some(track);
        self
    }

    /// Sets the `stroke-dashoffset` track.
    #[must_use]
    pub const fn with_stroke_dashoffset(mut self, track: Track) -> Self {
        self.stroke_dashoffset = Some(track);
        self
    }

    /// Sets the normalized `pathLength` track (`0.0..=1.0`).
    #[must_use]
    pub const fn with_path_length(mut self, track: Track) -> Self {
        self.path_length = Some(track);
        self
    }

    /// Returns the maximum end time (seconds) across all tracks on this node.
    #[must_use]
    pub fn max_duration(&self) -> f32 {
        let tracks = [
            self.x,
            self.y,
            self.rotate_deg,
            self.scale,
            self.scale_x,
            self.scale_y,
            self.skew_x_deg,
            self.skew_y_deg,
            self.opacity,
            self.stroke_dashoffset,
            self.path_length,
        ];
        tracks
            .into_iter()
            .flatten()
            .map(|t| t.end_time())
            .fold(0.0_f32, f32::max)
    }

    /// Evaluates this node's pose at `elapsed` seconds.
    #[must_use]
    pub fn evaluate(&self, elapsed: f32, duration_scale: f32) -> EvaluatedPose {
        let uniform = self
            .scale
            .map_or(1.0, |t| f64::from(t.evaluate(elapsed, duration_scale)));
        let sx = uniform
            * self
                .scale_x
                .map_or(1.0, |t| f64::from(t.evaluate(elapsed, duration_scale)));
        let sy = uniform
            * self
                .scale_y
                .map_or(1.0, |t| f64::from(t.evaluate(elapsed, duration_scale)));

        EvaluatedPose {
            x: self
                .x
                .map_or(0.0, |t| f64::from(t.evaluate(elapsed, duration_scale))),
            y: self
                .y
                .map_or(0.0, |t| f64::from(t.evaluate(elapsed, duration_scale))),
            rotate_deg: self
                .rotate_deg
                .map_or(0.0, |t| f64::from(t.evaluate(elapsed, duration_scale))),
            scale_x: sx,
            scale_y: sy,
            skew_x_deg: self
                .skew_x_deg
                .map_or(0.0, |t| f64::from(t.evaluate(elapsed, duration_scale))),
            skew_y_deg: self
                .skew_y_deg
                .map_or(0.0, |t| f64::from(t.evaluate(elapsed, duration_scale))),
            opacity: self
                .opacity
                .map_or(1.0, |t| t.evaluate(elapsed, duration_scale).clamp(0.0, 1.0)),
            stroke_dashoffset: self
                .stroke_dashoffset
                .map(|t| f64::from(t.evaluate(elapsed, duration_scale))),
            path_length: self
                .path_length
                .map(|t| f64::from(t.evaluate(elapsed, duration_scale).clamp(0.0, 1.0))),
        }
    }
}

impl Default for NodeAnimation {
    fn default() -> Self {
        Self::new()
    }
}

/// Evaluated transform, opacity, and dash/path-length parameters for a node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvaluatedPose {
    /// X translation in `viewBox` units.
    pub x: f64,
    /// Y translation in `viewBox` units.
    pub y: f64,
    /// Clockwise rotation in degrees.
    pub rotate_deg: f64,
    /// Horizontal scale factor.
    pub scale_x: f64,
    /// Vertical scale factor.
    pub scale_y: f64,
    /// Horizontal skew in degrees.
    pub skew_x_deg: f64,
    /// Vertical skew in degrees.
    pub skew_y_deg: f64,
    /// Opacity in `0.0..=1.0`.
    pub opacity: f32,
    /// Optional `stroke-dashoffset`.
    pub stroke_dashoffset: Option<f64>,
    /// Optional normalized `pathLength` in `0.0..=1.0`.
    pub path_length: Option<f64>,
}

impl EvaluatedPose {
    /// Neutral (resting) pose.
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        rotate_deg: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
        skew_x_deg: 0.0,
        skew_y_deg: 0.0,
        opacity: 1.0,
        stroke_dashoffset: None,
        path_length: None,
    };

    /// Converts this pose into a 2D affine matrix around `origin`.
    #[must_use]
    pub fn to_affine(&self, origin: Point) -> Affine {
        let o = origin.to_vec2();
        let skew = if self.skew_x_deg.abs() > 1e-6 || self.skew_y_deg.abs() > 1e-6 {
            Affine::new([
                1.0,
                self.skew_y_deg.to_radians().tan(),
                self.skew_x_deg.to_radians().tan(),
                1.0,
                0.0,
                0.0,
            ])
        } else {
            Affine::IDENTITY
        };
        Affine::translate((self.x, self.y))
            * Affine::translate(o)
            * Affine::rotate(self.rotate_deg.to_radians())
            * skew
            * Affine::scale_non_uniform(self.scale_x, self.scale_y)
            * Affine::translate(-o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_should_interpolate_custom_times() {
        const KF: [f32; 3] = [0.0, 10.0, 0.0];
        const TIMES: [f32; 3] = [0.0, 0.25, 1.0];
        let track = Track::new(&KF, 1.0, Easing::Linear).with_times(&TIMES);

        assert!((track.evaluate(0.25, 1.0) - 10.0).abs() < 1e-5);
        assert!((track.evaluate(0.625, 1.0) - 5.0).abs() < 1e-5);
    }

    #[test]
    fn track_should_respect_delay() {
        const KF: [f32; 2] = [25.0, 0.0];
        let track = Track::new(&KF, 0.5, Easing::Linear).with_delay(0.3);

        assert!((track.evaluate(0.2, 1.0) - 25.0).abs() < 1e-5);
        assert!((track.evaluate(0.55, 1.0) - 12.5).abs() < 1e-5);
        assert!((track.evaluate(1.0, 1.0) - 0.0).abs() < 1e-5);
    }
}
