//! Easing curves matching CSS / Motion (`motion/react`) timing functions.

/// Interpolation curve applied between consecutive keyframes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Easing {
    /// Constant speed (`cubic-bezier(0, 0, 1, 1)`).
    Linear,
    /// Slow start (`cubic-bezier(0.42, 0, 1, 1)`).
    EaseIn,
    /// Slow end (`cubic-bezier(0, 0, 0.58, 1)`).
    EaseOut,
    /// Slow start and end (`cubic-bezier(0.42, 0, 0.58, 1)`).
    EaseInOut,
    /// Custom CSS cubic Bézier `(x1, y1, x2, y2)`.
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Evaluates the easing curve for normalized progress `t` in `[0.0, 1.0]`.
    #[must_use]
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::EaseIn => cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
            Self::EaseOut => cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
            Self::EaseInOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
            Self::CubicBezier(x1, y1, x2, y2) => cubic_bezier(x1, y1, x2, y2, t),
        }
    }
}

fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }

    // Solve B_x(u) = x using Newton-Raphson with bisection fallback.
    let mut u = x;
    for _ in 0..8 {
        let current_x = sample_curve(x1, x2, u) - x;
        if current_x.abs() < 1e-6 {
            return sample_curve(y1, y2, u);
        }
        let deriv = sample_curve_derivative(x1, x2, u);
        if deriv.abs() < 1e-6 {
            break;
        }
        u -= current_x / deriv;
    }

    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    u = x;
    for _ in 0..16 {
        let current_x = sample_curve(x1, x2, u);
        if (current_x - x).abs() < 1e-6 {
            break;
        }
        if x > current_x {
            lo = u;
        } else {
            hi = u;
        }
        u = 0.5 * (lo + hi);
    }

    sample_curve(y1, y2, u)
}

#[inline]
fn sample_curve(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

#[inline]
fn sample_curve_derivative(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_should_return_input() {
        assert!((Easing::Linear.sample(0.35) - 0.35).abs() < 1e-6);
    }

    #[test]
    fn ease_in_out_should_be_symmetric_at_midpoint() {
        assert!((Easing::EaseInOut.sample(0.5) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn ease_out_should_advance_faster_than_linear_early() {
        assert!(Easing::EaseOut.sample(0.25) > 0.25);
    }

    #[test]
    fn endpoints_should_clamp_to_zero_and_one() {
        assert_eq!(Easing::EaseInOut.sample(-0.5), 0.0);
        assert_eq!(Easing::EaseInOut.sample(1.5), 1.0);
    }
}
