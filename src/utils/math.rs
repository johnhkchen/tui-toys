use std::f32::consts::PI;

/// Calculate sine wave value
pub fn wave(x: f32, time: f32, frequency: f32, amplitude: f32, speed: f32) -> f32 {
    amplitude * (x * frequency + time * speed).sin()
}

/// Simple noise function using sine waves (Perlin-like)
pub fn noise(x: f32, y: f32, time: f32) -> f32 {
    let n = (x * 0.1).sin() * (y * 0.1).cos() + (time * 0.5).sin();
    (n + 1.0) / 2.0 // Normalize to 0-1
}

/// Linear interpolation
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Clamp value between min and max
pub fn clamp(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Map value from one range to another
pub fn map_range(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    (value - in_min) * (out_max - out_min) / (in_max - in_min) + out_min
}

/// Convert degrees to radians
pub fn deg_to_rad(degrees: f32) -> f32 {
    degrees * PI / 180.0
}

/// Convert radians to degrees
pub fn rad_to_deg(radians: f32) -> f32 {
    radians * 180.0 / PI
}
