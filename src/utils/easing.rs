/// Easing functions for smooth animations
/// All functions take t in range [0, 1] and return eased value in [0, 1]

/// Linear interpolation (no easing)
pub fn linear(t: f32) -> f32 {
    t
}

/// Quadratic ease in
pub fn ease_in_quad(t: f32) -> f32 {
    t * t
}

/// Quadratic ease out
pub fn ease_out_quad(t: f32) -> f32 {
    t * (2.0 - t)
}

/// Quadratic ease in-out
pub fn ease_in_out_quad(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

/// Sine ease in
pub fn ease_in_sine(t: f32) -> f32 {
    1.0 - (t * std::f32::consts::FRAC_PI_2).cos()
}

/// Sine ease out
pub fn ease_out_sine(t: f32) -> f32 {
    (t * std::f32::consts::FRAC_PI_2).sin()
}

/// Sine ease in-out (smooth, natural motion)
pub fn ease_in_out_sine(t: f32) -> f32 {
    -(std::f32::consts::PI * t).cos() / 2.0 + 0.5
}

/// Cubic ease in-out (very smooth)
pub fn ease_in_out_cubic(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Elastic ease out (bouncy, like a spring)
pub fn ease_out_elastic(t: f32) -> f32 {
    if t == 0.0 {
        return 0.0;
    }
    if t == 1.0 {
        return 1.0;
    }

    let p = 0.3;
    let s = p / 4.0;

    2.0_f32.powf(-10.0 * t) * ((t - s) * (2.0 * std::f32::consts::PI) / p).sin() + 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear() {
        assert_eq!(linear(0.0), 0.0);
        assert_eq!(linear(0.5), 0.5);
        assert_eq!(linear(1.0), 1.0);
    }

    #[test]
    fn test_ease_in_out_sine() {
        assert_eq!(ease_in_out_sine(0.0), 0.0);
        assert!((ease_in_out_sine(0.5) - 0.5).abs() < 0.01);
        assert_eq!(ease_in_out_sine(1.0), 1.0);
    }

    #[test]
    fn test_easing_range() {
        let easings = vec![
            ease_in_quad,
            ease_out_quad,
            ease_in_out_quad,
            ease_in_sine,
            ease_out_sine,
            ease_in_out_sine,
        ];

        for easing in easings {
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let result = easing(t);
                assert!(result >= 0.0 && result <= 1.0, "Easing out of range: {}", result);
            }
        }
    }
}
