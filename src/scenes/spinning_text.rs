use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;

// ============================================================================
// 3D Vector Math
// ============================================================================

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn rotate_y(&self, angle: f32) -> Vec3 {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Vec3 {
            x: self.x * cos_a + self.z * sin_a,
            y: self.y,
            z: -self.x * sin_a + self.z * cos_a,
        }
    }

    fn rotate_x(&self, angle: f32) -> Vec3 {
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        Vec3 {
            x: self.x,
            y: self.y * cos_a - self.z * sin_a,
            z: self.y * sin_a + self.z * cos_a,
        }
    }

    fn normalize(&self) -> Vec3 {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len > 0.0001 {
            Vec3 {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
            }
        } else {
            *self
        }
    }

    fn dot(&self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

// ============================================================================
// Voxel and Face Types
// ============================================================================

#[derive(Clone, Copy, PartialEq)]
enum FaceType {
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl FaceType {
    fn normal(&self) -> Vec3 {
        match self {
            FaceType::Front => Vec3::new(0.0, 0.0, 1.0),
            FaceType::Back => Vec3::new(0.0, 0.0, -1.0),
            FaceType::Left => Vec3::new(-1.0, 0.0, 0.0),
            FaceType::Right => Vec3::new(1.0, 0.0, 0.0),
            FaceType::Top => Vec3::new(0.0, -1.0, 0.0),
            FaceType::Bottom => Vec3::new(0.0, 1.0, 0.0),
        }
    }
}

#[derive(Clone, Copy)]
struct Face {
    center: Vec3,
    face_type: FaceType,
}

// ============================================================================
// Letter Bitmaps (5x7)
// ============================================================================

const LETTER_W: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 1, 0, 1],
    [1, 0, 1, 0, 1],
    [1, 0, 1, 0, 1],
    [1, 1, 0, 1, 1],
    [1, 0, 0, 0, 1],
];

const LETTER_O: [[u8; 5]; 7] = [
    [0, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [0, 1, 1, 1, 0],
];

const LETTER_C: [[u8; 5]; 7] = [
    [0, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 1],
    [0, 1, 1, 1, 0],
];

const LETTER_L: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
];

const LETTER_SPACE: [[u8; 5]; 7] = [
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0],
];

const LETTER_A: [[u8; 5]; 7] = [
    [0, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
];

const LETTER_B: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
];

const LETTER_D: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
];

const LETTER_E: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
];

const LETTER_F: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
];

const LETTER_G: [[u8; 5]; 7] = [
    [0, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 0],
    [1, 0, 1, 1, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [0, 1, 1, 1, 0],
];

const LETTER_H: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
];

const LETTER_I: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 1],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [1, 1, 1, 1, 1],
];

const LETTER_K: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 1, 0],
    [1, 0, 1, 0, 0],
    [1, 1, 0, 0, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 0, 1, 0],
    [1, 0, 0, 0, 1],
];

const LETTER_M: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 1, 0, 1, 1],
    [1, 0, 1, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
];

const LETTER_N: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 1, 0, 0, 1],
    [1, 0, 1, 0, 1],
    [1, 0, 0, 1, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
];

const LETTER_P: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
];

const LETTER_R: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
    [1, 0, 1, 0, 0],
    [1, 0, 0, 1, 0],
    [1, 0, 0, 0, 1],
];

const LETTER_S: [[u8; 5]; 7] = [
    [0, 1, 1, 1, 1],
    [1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0],
    [0, 1, 1, 1, 0],
    [0, 0, 0, 0, 1],
    [0, 0, 0, 0, 1],
    [1, 1, 1, 1, 0],
];

const LETTER_T: [[u8; 5]; 7] = [
    [1, 1, 1, 1, 1],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
];

const LETTER_U: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [0, 1, 1, 1, 0],
];

const LETTER_Y: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [0, 1, 0, 1, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 0, 0],
];

fn get_letter_bitmap(c: char) -> &'static [[u8; 5]; 7] {
    match c.to_ascii_uppercase() {
        'A' => &LETTER_A,
        'B' => &LETTER_B,
        'C' => &LETTER_C,
        'D' => &LETTER_D,
        'E' => &LETTER_E,
        'F' => &LETTER_F,
        'G' => &LETTER_G,
        'H' => &LETTER_H,
        'I' => &LETTER_I,
        'K' => &LETTER_K,
        'L' => &LETTER_L,
        'M' => &LETTER_M,
        'N' => &LETTER_N,
        'O' => &LETTER_O,
        'P' => &LETTER_P,
        'R' => &LETTER_R,
        'S' => &LETTER_S,
        'T' => &LETTER_T,
        'U' => &LETTER_U,
        'W' => &LETTER_W,
        'Y' => &LETTER_Y,
        _ => &LETTER_SPACE,
    }
}

// Cheerful phrases for the coder (kept short to fit on screen)
const PHRASES: &[&str] = &[
    "NICE",
    "COOL",
    "GREAT",
    "AWESOME",
    "SICK",
    "YES",
    "EPIC",
    "LEGEND",
    "BASED",
    "GODLIKE",
    "PRO",
    "SMART",
    "SLICK",
    "SMOOTH",
    "PERFECT",
    "RADICAL",
    "TUBULAR",
    "GNARLY",
    "BOSS",
    "ACE",
];

// ============================================================================
// 3D Text Geometry
// ============================================================================

struct Text3D {
    faces: Vec<Face>,
}

impl Text3D {
    fn new(text: &str, depth: f32) -> Self {
        let mut faces = Vec::new();
        let letter_height = 7.0;
        let letter_spacing = 6.0;

        // Calculate total width for centering
        let total_width = text.len() as f32 * letter_spacing - 1.0;
        let offset_x = -total_width / 2.0;
        let offset_y = letter_height / 2.0;

        // First, collect all voxel positions into a set for neighbor checking
        use std::collections::HashSet;
        let mut voxel_positions: HashSet<(i32, i32)> = HashSet::new();

        for (char_idx, c) in text.chars().enumerate() {
            let bitmap = get_letter_bitmap(c);
            let char_offset_x = char_idx as i32 * 6; // Use integer grid

            for (row, bitmap_row) in bitmap.iter().enumerate() {
                for (col, &pixel) in bitmap_row.iter().enumerate() {
                    if pixel == 1 {
                        let grid_x = char_offset_x + col as i32;
                        let grid_y = row as i32;
                        voxel_positions.insert((grid_x, grid_y));
                    }
                }
            }
        }

        // Now generate faces only for exterior edges (neighbor-aware culling)
        for (char_idx, c) in text.chars().enumerate() {
            let bitmap = get_letter_bitmap(c);
            let char_offset_x = offset_x + char_idx as f32 * letter_spacing;
            let grid_char_offset = char_idx as i32 * 6;

            for (row, bitmap_row) in bitmap.iter().enumerate() {
                for (col, &pixel) in bitmap_row.iter().enumerate() {
                    if pixel == 1 {
                        let x = char_offset_x + col as f32;
                        let y = offset_y - row as f32;
                        let grid_x = grid_char_offset + col as i32;
                        let grid_y = row as i32;

                        // Check neighbors and only add faces where there's no adjacent voxel
                        let has_left = voxel_positions.contains(&(grid_x - 1, grid_y));
                        let has_right = voxel_positions.contains(&(grid_x + 1, grid_y));
                        let has_top = voxel_positions.contains(&(grid_x, grid_y - 1));
                        let has_bottom = voxel_positions.contains(&(grid_x, grid_y + 1));

                        Self::add_voxel_faces_culled(
                            &mut faces, x, y, 0.0, depth,
                            has_left, has_right, has_top, has_bottom
                        );
                    }
                }
            }
        }

        Self { faces }
    }

    fn add_voxel_faces_culled(
        faces: &mut Vec<Face>,
        x: f32, y: f32, z: f32, depth: f32,
        has_left: bool, has_right: bool, has_top: bool, has_bottom: bool
    ) {
        let half_depth = depth / 2.0;

        // Front and back faces always rendered (no Z neighbors)
        faces.push(Face {
            center: Vec3::new(x, y, z + half_depth),
            face_type: FaceType::Front,
        });

        faces.push(Face {
            center: Vec3::new(x, y, z - half_depth),
            face_type: FaceType::Back,
        });

        // Only render side faces if no neighbor in that direction
        if !has_left {
            faces.push(Face {
                center: Vec3::new(x - 0.5, y, z),
                face_type: FaceType::Left,
            });
        }

        if !has_right {
            faces.push(Face {
                center: Vec3::new(x + 0.5, y, z),
                face_type: FaceType::Right,
            });
        }

        // Note: grid_y increases downward, but world y increases upward
        // So "top" in grid is "bottom" neighbor, "bottom" in grid is "top" neighbor
        if !has_top {
            faces.push(Face {
                center: Vec3::new(x, y + 0.5, z),
                face_type: FaceType::Top,
            });
        }

        if !has_bottom {
            faces.push(Face {
                center: Vec3::new(x, y - 0.5, z),
                face_type: FaceType::Bottom,
            });
        }
    }
}

// ============================================================================
// Rendering
// ============================================================================

struct RenderBuffer {
    width: usize,
    height: usize, // Virtual height (2x terminal height for half-blocks)
    z_buffer: Vec<f32>,
    color_buffer: Vec<Option<Color>>,
}

impl RenderBuffer {
    fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        Self {
            width,
            height,
            z_buffer: vec![f32::INFINITY; size],
            color_buffer: vec![None; size],
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, z: f32, color: Color) {
        if x >= self.width || y >= self.height {
            return;
        }
        let idx = y * self.width + x;
        if z < self.z_buffer[idx] {
            self.z_buffer[idx] = z;
            self.color_buffer[idx] = Some(color);
        }
    }

    fn get_pixel(&self, x: usize, y: usize) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.color_buffer[y * self.width + x]
    }
}

fn project(pos: Vec3, focal: f32, center_x: f32, center_y: f32) -> (f32, f32, f32) {
    let z_offset = pos.z + 50.0; // Move everything away from camera
    let scale = focal / z_offset.max(1.0);
    (
        pos.x * scale + center_x,
        -pos.y * scale * 0.5 + center_y, // Negative Y to flip (terminal Y increases downward)
        pos.z,
    )
}

fn shade_face(face_type: FaceType, y_rotation: f32, x_tilt: f32, base_z: f32, time: f32) -> Color {
    // Light direction - bright front lighting for maximum pop
    let light_dir = Vec3::new(0.2, -0.4, 0.9).normalize();

    // Rotate the face normal (Y rotation then X tilt)
    let normal = face_type.normal().rotate_y(y_rotation).rotate_x(x_tilt).normalize();

    // Strong directional lighting with high contrast
    let ndotl = normal.dot(light_dir);
    let diffuse = (ndotl * 0.5 + 0.5).powf(0.7); // Remap and boost

    // Slight shimmer effect
    let shimmer = 1.0 + (time * 8.0 + base_z).sin() * 0.05;

    // Final brightness - high base, strong contrast
    let brightness = (diffuse * shimmer).clamp(0.5, 1.0);

    // SEGA Sonic inspired - BRIGHT golden yellow, high saturation
    let (base_r, base_g, base_b) = match face_type {
        // Front/back faces: Brilliant gold
        FaceType::Front | FaceType::Back => (255, 230, 50),
        // Side faces: Hot orange-gold
        FaceType::Left | FaceType::Right => (255, 200, 20),
        // Top: White-hot highlight
        FaceType::Top => (255, 255, 150),
        // Bottom: Rich gold
        FaceType::Bottom => (255, 180, 0),
    };

    Color::Rgb(
        (base_r as f32 * brightness) as u8,
        (base_g as f32 * brightness) as u8,
        (base_b as f32 * brightness) as u8,
    )
}

// ============================================================================
// Particle System
// ============================================================================

// 3D Particle types - all particles exist in world space and rotate with scene
#[derive(Clone, Copy, PartialEq)]
enum ParticleType {
    Firework,       // Firework projectile going up
    FireworkBurst,  // Firework explosion
    FireworkTrail,  // Trailing sparks behind firework
    Ember,          // Rising ember from fire ring
    Spark,          // Quick bright spark
    PyroFlash,      // Rock band pyro burst
    FlameJet,       // Vertical flame jet
    Sparkler,       // Intense concentrated sparkler stream
}

// Procedurally generated firework color scheme
#[derive(Clone, Copy)]
struct FireworkColorScheme {
    primary: (f32, f32, f32),   // RGB 0-1
    secondary: (f32, f32, f32), // RGB 0-1
    accent: (f32, f32, f32),    // RGB 0-1
}

impl FireworkColorScheme {
    fn generate(seed: f32) -> Self {
        // Generate vibrant complementary colors based on seed
        let hue = (seed * 137.508) % 360.0; // Golden angle for nice distribution

        // Primary color - full saturation
        let primary = Self::hsv_to_rgb(hue, 0.9, 1.0);
        // Secondary - complementary or triadic
        let secondary = Self::hsv_to_rgb((hue + 120.0) % 360.0, 0.85, 1.0);
        // Accent - white-hot or gold
        let accent = if (seed * 3.7) % 1.0 > 0.5 {
            (1.0, 0.95, 0.8) // White-hot
        } else {
            Self::hsv_to_rgb((hue + 30.0) % 360.0, 0.7, 1.0) // Near-primary
        };

        Self { primary, secondary, accent }
    }

    fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;

        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        (r + m, g + m, b + m)
    }

    fn lerp_color(&self, t: f32, time: f32) -> (f32, f32, f32) {
        // Cycle between primary, secondary, accent based on t and time
        let cycle = (t * 2.0 + time * 0.3) % 1.0;
        if cycle < 0.4 {
            self.primary
        } else if cycle < 0.7 {
            // Blend primary to secondary
            let blend = (cycle - 0.4) / 0.3;
            (
                self.primary.0 * (1.0 - blend) + self.secondary.0 * blend,
                self.primary.1 * (1.0 - blend) + self.secondary.1 * blend,
                self.primary.2 * (1.0 - blend) + self.secondary.2 * blend,
            )
        } else {
            // Blend to accent
            let blend = (cycle - 0.7) / 0.3;
            (
                self.secondary.0 * (1.0 - blend) + self.accent.0 * blend,
                self.secondary.1 * (1.0 - blend) + self.accent.1 * blend,
                self.secondary.2 * (1.0 - blend) + self.accent.2 * blend,
            )
        }
    }
}

#[derive(Clone)]
struct Particle3D {
    pos: Vec3,        // World position
    vel: Vec3,        // World velocity
    life: f32,
    max_life: f32,
    particle_type: ParticleType,
    color_phase: f32,
    color_scheme: Option<FireworkColorScheme>,
    trail_angle: f32, // For spiral trails
}

impl Particle3D {
    fn new_firework(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 1.8,
            max_life: 1.8,
            particle_type: ParticleType::Firework,
            color_phase: phase,
            color_scheme: Some(FireworkColorScheme::generate(phase)),
            trail_angle: phase * 6.28,
        }
    }

    fn new_burst(pos: Vec3, vel: Vec3, phase: f32, scheme: FireworkColorScheme) -> Self {
        Self {
            pos,
            vel,
            life: 1.5,
            max_life: 1.5,
            particle_type: ParticleType::FireworkBurst,
            color_phase: phase,
            color_scheme: Some(scheme),
            trail_angle: phase * 6.28,
        }
    }

    fn new_trail(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 0.4,
            max_life: 0.4,
            particle_type: ParticleType::FireworkTrail,
            color_phase: phase,
            color_scheme: None,
            trail_angle: 0.0,
        }
    }

    fn new_ember(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 1.8 + phase * 0.5,
            max_life: 1.8 + phase * 0.5,
            particle_type: ParticleType::Ember,
            color_phase: phase,
            color_scheme: None,
            trail_angle: 0.0,
        }
    }

    fn new_spark(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 0.3,
            max_life: 0.3,
            particle_type: ParticleType::Spark,
            color_phase: phase,
            color_scheme: None,
            trail_angle: 0.0,
        }
    }

    fn new_pyro_flash(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 0.25,
            max_life: 0.25,
            particle_type: ParticleType::PyroFlash,
            color_phase: phase,
            color_scheme: None,
            trail_angle: 0.0,
        }
    }

    fn new_flame_jet(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 0.6,
            max_life: 0.6,
            particle_type: ParticleType::FlameJet,
            color_phase: phase,
            color_scheme: None,
            trail_angle: 0.0,
        }
    }

    fn new_sparkler(pos: Vec3, vel: Vec3, phase: f32) -> Self {
        Self {
            pos,
            vel,
            life: 0.6,   // Longer life for visible trails
            max_life: 0.6,
            particle_type: ParticleType::Sparkler,
            color_phase: phase,
            color_scheme: None,
            trail_angle: phase * 6.28,
        }
    }

    fn update(&mut self, dt: f32) {
        self.pos.x += self.vel.x * dt;
        self.pos.y += self.vel.y * dt;
        self.pos.z += self.vel.z * dt;

        match self.particle_type {
            ParticleType::Firework => {
                self.vel.y -= 7.0 * dt;
                // Spiral trail motion
                self.trail_angle += dt * 15.0;
            }
            ParticleType::FireworkBurst => {
                self.vel.y -= 10.0 * dt;
                self.vel.x *= 0.97;
                self.vel.y *= 0.97;
                self.vel.z *= 0.97;
                self.trail_angle += dt * 8.0;
            }
            ParticleType::FireworkTrail => {
                self.vel.y -= 5.0 * dt;
                self.vel.x *= 0.92;
                self.vel.z *= 0.92;
            }
            ParticleType::Ember => {
                // Slow rise with drift
                self.vel.y -= 1.0 * dt; // Slight deceleration
                self.vel.x *= 0.99;
                self.vel.z *= 0.99;
            }
            ParticleType::Spark => {
                self.vel.y -= 15.0 * dt;
            }
            ParticleType::PyroFlash => {
                // Expand outward
                self.vel.x *= 0.85;
                self.vel.y *= 0.85;
                self.vel.z *= 0.85;
            }
            ParticleType::FlameJet => {
                self.vel.y -= 3.0 * dt;
                self.vel.x *= 0.95;
                self.vel.z *= 0.95;
            }
            ParticleType::Sparkler => {
                // High velocity, minimal gravity, slight drag
                self.vel.y -= 20.0 * dt;  // Strong gravity for arc
                self.vel.x *= 0.98;
                self.vel.z *= 0.98;
                self.trail_angle += dt * 25.0;  // Fast spin
            }
        }

        self.life -= dt;
    }

    fn is_alive(&self) -> bool {
        self.life > 0.0
    }

    fn should_explode(&self) -> bool {
        self.particle_type == ParticleType::Firework && self.vel.y < 1.5
    }

    fn get_color(&self, time: f32) -> Color {
        let t = (self.life / self.max_life).clamp(0.0, 1.0);

        match self.particle_type {
            ParticleType::Firework => {
                // Bright ascending rocket
                let flicker = (time * 30.0 + self.color_phase * 10.0).sin() * 0.15 + 0.85;
                let white_hot = t.powf(0.3);
                Color::Rgb(
                    255,
                    (200.0 * flicker + 55.0 * white_hot) as u8,
                    (150.0 * white_hot * flicker) as u8,
                )
            }
            ParticleType::FireworkBurst => {
                let brightness = t.powf(0.35);
                if let Some(scheme) = &self.color_scheme {
                    let (r, g, b) = scheme.lerp_color(t, time + self.color_phase);
                    // Add sparkle
                    let sparkle = (time * 40.0 + self.color_phase * 20.0).sin() * 0.15 + 0.85;
                    Color::Rgb(
                        (r * 255.0 * brightness * sparkle) as u8,
                        (g * 255.0 * brightness * sparkle) as u8,
                        (b * 255.0 * brightness * sparkle) as u8,
                    )
                } else {
                    Color::Rgb(
                        (255.0 * brightness) as u8,
                        (200.0 * brightness) as u8,
                        (100.0 * brightness) as u8,
                    )
                }
            }
            ParticleType::FireworkTrail => {
                let brightness = t.powf(0.5);
                Color::Rgb(
                    (255.0 * brightness) as u8,
                    (180.0 * brightness * t) as u8,
                    (80.0 * brightness * t * t) as u8,
                )
            }
            ParticleType::Ember => {
                let brightness = t.powf(0.4);
                let flicker = (time * 20.0 + self.color_phase * 5.0).sin() * 0.1 + 0.9;
                // Orange to red fade
                Color::Rgb(
                    (255.0 * brightness * flicker) as u8,
                    (150.0 * brightness * t * flicker) as u8,
                    (50.0 * brightness * t * t) as u8,
                )
            }
            ParticleType::Spark => {
                // Bright white-yellow flash
                let brightness = t.powf(0.2); // Fast fade
                Color::Rgb(
                    255,
                    (255.0 * brightness) as u8,
                    (200.0 * brightness) as u8,
                )
            }
            ParticleType::PyroFlash => {
                // Intense white burst that fades to orange
                let brightness = t.powf(0.15);
                Color::Rgb(
                    255,
                    (255.0 * brightness.powf(0.5)) as u8,
                    (255.0 * brightness.powf(1.5)) as u8,
                )
            }
            ParticleType::FlameJet => {
                let brightness = t.powf(0.3);
                let white_core = t.powf(2.0);
                Color::Rgb(
                    255,
                    (180.0 * brightness + 75.0 * white_core) as u8,
                    (80.0 * brightness + 175.0 * white_core) as u8,
                )
            }
            ParticleType::Sparkler => {
                // Sparkler: white/blue/purple during life, white flash at end fading to black
                let flicker = (time * 100.0 + self.color_phase * 40.0).sin() * 0.1 + 0.9;

                // End-of-life white flash then fade to black (last 20% of life)
                if t < 0.2 {
                    // Final flash: bright white that rapidly fades to black
                    let flash_t = t / 0.2;  // 0 at death, 1 at start of flash
                    let flash_brightness = flash_t.powf(0.3);  // Quick fade to black

                    // White flash
                    let intensity = flash_brightness * 255.0;
                    Color::Rgb(
                        intensity as u8,
                        intensity as u8,
                        intensity as u8,
                    )
                } else {
                    // Main sparkler life: white/blue/purple
                    let adjusted_t = (t - 0.2) / 0.8;  // Normalize remaining life
                    let brightness = adjusted_t.powf(0.1);  // Stay bright
                    let color_cycle = (time * 4.0 + self.color_phase * 2.0).sin();

                    if color_cycle > 0.4 {
                        // Brilliant white
                        Color::Rgb(
                            255,
                            (255.0 * brightness * flicker) as u8,
                            (255.0 * brightness * flicker) as u8,
                        )
                    } else if color_cycle > -0.2 {
                        // Vibrant electric blue
                        Color::Rgb(
                            (180.0 * brightness * flicker) as u8,
                            (220.0 * brightness * flicker) as u8,
                            255,
                        )
                    } else {
                        // Vivid purple/magenta
                        Color::Rgb(
                            (220.0 * brightness * flicker) as u8,
                            (140.0 * brightness * flicker) as u8,
                            255,
                        )
                    }
                }
            }
        }
    }
}

struct ParticleSystem3D {
    particles: Vec<Particle3D>,
    firework_timer: f32,
    ember_timer: f32,
    pyro_timer: f32,
    pyro_beat_phase: f32,
    sparkler_timer: f32,
    ring_radius: f32,
}

impl ParticleSystem3D {
    fn new(ring_radius: f32) -> Self {
        Self {
            particles: Vec::with_capacity(1500),
            firework_timer: 0.0,
            ember_timer: 0.0,
            pyro_timer: 0.0,
            pyro_beat_phase: 0.0,
            sparkler_timer: 0.0,
            ring_radius,
        }
    }

    fn update(&mut self, dt: f32, time: f32, beat_intensity: f32) {
        use std::f32::consts::PI;

        // Update existing particles
        let mut explosions: Vec<(Vec3, f32, FireworkColorScheme)> = Vec::new();
        let mut trail_spawns: Vec<(Vec3, Vec3, f32)> = Vec::new();

        for particle in &mut self.particles {
            // Spawn trails from fireworks and bursts
            if particle.particle_type == ParticleType::Firework && particle.life > 0.2 {
                let trail_vel = Vec3::new(
                    particle.vel.x * 0.1 + particle.trail_angle.cos() * 1.5,
                    particle.vel.y * 0.05 - 2.0,
                    particle.vel.z * 0.1 + particle.trail_angle.sin() * 1.5,
                );
                trail_spawns.push((particle.pos, trail_vel, particle.color_phase));
            }

            particle.update(dt);

            if particle.should_explode() {
                if let Some(scheme) = particle.color_scheme {
                    explosions.push((particle.pos, particle.color_phase, scheme));
                }
                particle.life = 0.0;
            }
        }

        // Spawn trail particles (limit to avoid explosion)
        for (i, (pos, vel, phase)) in trail_spawns.iter().enumerate() {
            if i % 3 == 0 && self.particles.len() < 1200 {
                self.particles.push(Particle3D::new_trail(*pos, *vel, *phase));
            }
        }

        // Spawn explosions with color schemes
        for (pos, phase, scheme) in explosions {
            self.spawn_explosion(pos, phase, scheme);
        }

        self.particles.retain(|p| p.is_alive());

        // Spawn fireworks from the ring (reduced frequency, farther out)
        self.firework_timer += dt;
        if self.firework_timer >= 0.7 {
            self.firework_timer = 0.0;

            // Pick a spot on the outer ring (25% farther)
            let outer_radius = self.ring_radius * 1.25;
            let angle = (time * 1.9 + (time * 5.3).sin() * 2.5) % (PI * 2.0);
            let spawn_pos = Vec3::new(
                angle.cos() * outer_radius,
                -6.0,
                angle.sin() * outer_radius,
            );

            let vel = Vec3::new(
                -angle.cos() * 1.5 + (time * 4.0).sin() * 0.8,
                16.0 + (time * 2.5).cos().abs() * 6.0,
                -angle.sin() * 1.5,
            );

            self.particles.push(Particle3D::new_firework(spawn_pos, vel, time));
        }

        // Spawn embers from the ring (coordinated with rotation)
        self.ember_timer += dt;
        if self.ember_timer >= 0.08 {
            self.ember_timer = 0.0;

            // Spawn from 4 cardinal points that rotate with the scene
            for i in 0..4 {
                let base_angle = (i as f32 / 4.0) * PI * 2.0;
                let spawn_pos = Vec3::new(
                    base_angle.cos() * self.ring_radius,
                    -6.0 + (time * 3.0 + base_angle).sin() * 0.5,
                    base_angle.sin() * self.ring_radius,
                );

                let vel = Vec3::new(
                    (time * 5.0 + base_angle).sin() * 1.5,
                    4.0 + (time * 7.0 + base_angle * 2.0).cos().abs() * 3.0,
                    (time * 4.0 + base_angle).cos() * 1.5,
                );

                if self.particles.len() < 1200 {
                    self.particles.push(Particle3D::new_ember(spawn_pos, vel, time + base_angle));
                }
            }
        }

        // Rock band pyro effects - sync with beat
        self.pyro_beat_phase += dt;
        let beat_period = 0.5; // 120 BPM

        if self.pyro_beat_phase >= beat_period {
            self.pyro_beat_phase = 0.0;

            // Pyro flash on strong beats
            if ((time / beat_period) as i32) % 4 == 0 {
                self.spawn_pyro_flash(time);
            }

            // Flame jets on every other beat
            if ((time / beat_period) as i32) % 2 == 0 {
                self.spawn_flame_jets(time);
            }
        }

        // Extra pyro on high beat intensity
        if beat_intensity > 0.8 && self.pyro_timer <= 0.0 {
            self.spawn_pyro_flash(time);
            self.pyro_timer = 0.3;
        }
        self.pyro_timer = (self.pyro_timer - dt).max(0.0);

        // Sparklers - run continuously
        self.sparkler_timer += dt;
        if self.sparkler_timer >= 0.03 {  // Spawn every 30ms for continuous stream
            self.sparkler_timer = 0.0;
            self.spawn_sparklers(time);
        }
    }

    fn spawn_sparklers(&mut self, time: f32) {
        use std::f32::consts::PI;

        // Spawn from 6 concentrated points - continuous streams with stray variability
        let outer_radius = self.ring_radius * 1.25;
        for i in 0..6 {
            let base_angle = (i as f32 / 6.0) * PI * 2.0 + time * 0.3;
            let spawn_pos = Vec3::new(
                base_angle.cos() * outer_radius,
                -6.0,
                base_angle.sin() * outer_radius,
            );

            // Main stream with natural sparkler variability
            for j in 0..15 {
                // Pseudo-random variation using time and index for sparkler character
                let chaos1 = ((time * 127.3 + j as f32 * 31.7 + i as f32 * 73.1).sin() * 43758.5453).fract();
                let chaos2 = ((time * 89.7 + j as f32 * 47.3 + i as f32 * 19.9).cos() * 28461.2137).fract();
                let chaos3 = ((time * 173.1 + j as f32 * 67.9 + i as f32 * 41.3).sin() * 63829.1749).fract();

                // Most particles in core stream, some stray wildly
                let is_stray = chaos1 > 0.7;  // 30% are strays
                let stray_mult = if is_stray { 3.0 + chaos2 * 4.0 } else { 1.0 };

                // Base spread with natural variation
                let base_spread = 0.3 + chaos1 * 0.2;
                let spread_angle = (j as f32 * 0.6 + time * 60.0).sin() * base_spread * stray_mult;
                let spread_z = (j as f32 * 0.8 + time * 50.0).cos() * base_spread * stray_mult;

                // Velocity with sparkler-like randomness
                let vel_variation = 0.8 + chaos3 * 0.4;
                let stray_vel_boost = if is_stray { 0.7 + chaos2 * 0.6 } else { 1.0 };

                let vel = Vec3::new(
                    spread_angle * 5.0 * stray_vel_boost + (chaos1 - 0.5) * 4.0,
                    (28.0 + chaos2 * 10.0) * vel_variation * stray_vel_boost,
                    spread_z * 5.0 * stray_vel_boost + (chaos3 - 0.5) * 4.0,
                );

                if self.particles.len() < 1200 {
                    self.particles.push(Particle3D::new_sparkler(
                        spawn_pos,
                        vel,
                        time + j as f32 * 0.02 + i as f32 * 0.1 + chaos1 * 0.5
                    ));
                }
            }
        }
    }

    fn spawn_flame_jets(&mut self, time: f32) {
        use std::f32::consts::PI;

        // Spawn from 6 points around the ring
        let outer_radius = self.ring_radius * 1.25;
        for i in 0..6 {
            let angle = (i as f32 / 6.0) * PI * 2.0 + time * 0.2;
            let spawn_pos = Vec3::new(
                angle.cos() * outer_radius,
                -6.0,
                angle.sin() * outer_radius,
            );

            // Vertical flame jet
            for j in 0..8 {
                let spread = (j as f32 - 3.5) * 0.3;
                let vel = Vec3::new(
                    spread + (time * 10.0).sin() * 0.5,
                    15.0 + j as f32 * 1.5,
                    spread + (time * 8.0).cos() * 0.5,
                );

                if self.particles.len() < 1200 {
                    self.particles.push(Particle3D::new_flame_jet(spawn_pos, vel, time + j as f32 * 0.1));
                }
            }
        }
    }

    fn spawn_pyro_flash(&mut self, time: f32) {
        use std::f32::consts::PI;

        // Explosive flash from 4 points
        let outer_radius = self.ring_radius * 1.25;
        for i in 0..4 {
            let angle = (i as f32 / 4.0) * PI * 2.0;
            let spawn_pos = Vec3::new(
                angle.cos() * outer_radius,
                -4.0,
                angle.sin() * outer_radius,
            );

            // Radial burst
            for j in 0..12 {
                let burst_angle = (j as f32 / 12.0) * PI * 2.0;
                let vel = Vec3::new(
                    burst_angle.cos() * 8.0,
                    5.0 + (j % 3) as f32 * 2.0,
                    burst_angle.sin() * 8.0,
                );

                if self.particles.len() < 1200 {
                    self.particles.push(Particle3D::new_pyro_flash(spawn_pos, vel, time + j as f32 * 0.05));
                }
            }

            // Sparks
            for j in 0..6 {
                let vel = Vec3::new(
                    (time * 20.0 + j as f32).sin() * 6.0,
                    10.0 + j as f32 * 3.0,
                    (time * 15.0 + j as f32).cos() * 6.0,
                );

                if self.particles.len() < 1200 {
                    self.particles.push(Particle3D::new_spark(spawn_pos, vel, time));
                }
            }
        }
    }

    fn spawn_explosion(&mut self, pos: Vec3, phase: f32, scheme: FireworkColorScheme) {
        use std::f32::consts::PI;

        // Spherical burst with trails
        let count = 35;
        for i in 0..count {
            let theta = (i as f32 / count as f32) * PI * 2.0;
            let phi_base = ((i * 7) as f32 / count as f32) * PI;

            // Create spiral pattern
            let spiral_offset = (i as f32 * 0.3) % (PI * 2.0);
            let phi = phi_base + spiral_offset * 0.2;

            let speed = 5.0 + (i % 5) as f32 * 2.5;
            let vel = Vec3::new(
                theta.cos() * phi.sin() * speed,
                phi.cos() * speed * 0.9,
                theta.sin() * phi.sin() * speed,
            );

            if self.particles.len() < 1200 {
                self.particles.push(Particle3D::new_burst(pos, vel, phase + i as f32 * 0.12, scheme));
            }
        }

        // Add central flash
        for j in 0..8 {
            let vel = Vec3::new(
                (phase * 10.0 + j as f32).sin() * 3.0,
                (j as f32 - 4.0) * 2.0,
                (phase * 8.0 + j as f32).cos() * 3.0,
            );
            if self.particles.len() < 1200 {
                self.particles.push(Particle3D::new_pyro_flash(pos, vel, phase));
            }
        }
    }

    fn spawn_celebration(&mut self, time: f32) {
        use std::f32::consts::PI;

        // Burst multiple fireworks from around the outer ring
        let outer_radius = self.ring_radius * 1.25;
        for i in 0..6 {
            let angle = (i as f32 / 6.0) * PI * 2.0;
            let spawn_pos = Vec3::new(
                angle.cos() * outer_radius,
                -6.0,
                angle.sin() * outer_radius,
            );
            let vel = Vec3::new(
                (angle + PI).cos() * 2.5,
                18.0 + i as f32 * 2.5,
                (angle + PI).sin() * 2.5,
            );
            self.particles.push(Particle3D::new_firework(spawn_pos, vel, time + i as f32 * 0.5));
        }

        // Big pyro burst
        self.spawn_pyro_flash(time);
        self.spawn_flame_jets(time);

        // Intense sparkler burst for celebration
        for _ in 0..3 {
            self.spawn_sparklers(time);
        }
    }

    fn clear_particles(&mut self) {
        // Clear all existing particles for fresh start on new phrase
        self.particles.clear();
    }
}

// ============================================================================
// Scene Implementation
// ============================================================================

pub struct SpinningTextScene {
    text_3d: Text3D,
    rotation: f32,
    time: f32,
    phrase_index: usize,
    spins_completed: u32,
    last_rotation_mod: f32,
    particles: ParticleSystem3D,
    text_width: f32,
    scale_pulse: f32,
    ring_radius: f32,
    // Bass thumping animation state
    beat_time: f32,           // Time within current beat
    beat_intensity: f32,      // Current beat intensity (0-1)
    beat_period: f32,         // Beat period (seconds)
    letter_offsets: Vec<f32>, // Per-letter bounce offset phase
}

impl Scene for SpinningTextScene {
    fn new() -> Self {
        let phrase = PHRASES[0];
        let text_width = phrase.len() as f32 * 6.0;
        let ring_radius = text_width * 0.7 + 5.0;
        // Generate per-letter phase offsets for wave effect
        let letter_offsets: Vec<f32> = (0..phrase.len())
            .map(|i| i as f32 * 0.15)
            .collect();
        Self {
            text_3d: Text3D::new(phrase, 0.8),
            rotation: 0.0,
            time: 0.0,
            phrase_index: 0,
            spins_completed: 0,
            last_rotation_mod: 0.0,
            particles: ParticleSystem3D::new(ring_radius),
            text_width,
            scale_pulse: 1.0,
            ring_radius,
            beat_time: 0.0,
            beat_intensity: 0.0,
            beat_period: 0.5, // 120 BPM
            letter_offsets,
        }
    }

    fn update(&mut self, delta_time: f32) {
        use std::f32::consts::PI;

        self.time += delta_time;

        // Track complete spins (every 2π radians)
        let current_mod = self.rotation % (2.0 * PI);
        if current_mod < self.last_rotation_mod {
            self.spins_completed += 1;
            // Change phrase every 3 spins
            if self.spins_completed >= 3 {
                self.change_phrase();
            }
        }
        self.last_rotation_mod = current_mod;

        // Rotation speed: ~1.5 radians/sec (energetic Sonic vibe)
        self.rotation += delta_time * 1.5;

        // Bass beat tracking - creates thumping rhythm
        self.beat_time += delta_time;
        if self.beat_time >= self.beat_period {
            self.beat_time -= self.beat_period;
            self.beat_intensity = 1.0; // Reset intensity on beat
        }

        // Beat intensity decay - fast attack, slower decay for punchy feel
        // Exponential decay with a sharp initial punch
        let decay_rate = 6.0;
        self.beat_intensity = (self.beat_intensity - delta_time * decay_rate).max(0.0);

        // Add sub-beat accent every other beat for more complex rhythm
        let sub_beat = (self.beat_time / self.beat_period * 2.0) % 1.0;
        let sub_accent = if sub_beat < 0.1 { (1.0 - sub_beat / 0.1) * 0.3 } else { 0.0 };

        // Combined beat intensity for animations
        let combined_beat = self.beat_intensity + sub_accent;

        // Scale pulse effect synced to beat
        self.scale_pulse = 1.0 + combined_beat * 0.08 + (self.time * 4.0).sin() * 0.02;

        // Update 3D particles with beat intensity
        self.particles.update(delta_time, self.time, combined_beat);
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let width = area.width as usize;
        let height = area.height as usize;
        let virtual_height = height * 2; // Half-block doubles vertical resolution

        // Create render buffer
        let mut buffer = RenderBuffer::new(width, virtual_height);

        // Projection parameters for 3D
        let focal = 60.0;
        let center_x = width as f32 / 2.0;
        let center_y = virtual_height as f32 / 2.0;
        let x_tilt = -0.45;

        // Render 3D fire ring around the text
        self.render_fire_ring(&mut buffer, width, virtual_height, focal, center_x, center_y, x_tilt);

        // Render 3D particles (fireworks) - they rotate with the scene
        for particle in &self.particles.particles {
            // Rotate particle position with the scene
            let rotated = particle.pos.rotate_y(self.rotation).rotate_x(x_tilt);
            let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);

            let px = screen_x as usize;
            let py = screen_y as usize;

            if px < width && py < virtual_height {
                let color = particle.get_color(self.time);
                buffer.set_pixel(px, py, z, color);

                // Add glow for burst particles
                if particle.particle_type == ParticleType::FireworkBurst {
                    for (dx, dy) in &[(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                        let gx = (screen_x as i32 + dx) as usize;
                        let gy = (screen_y as i32 + dy) as usize;
                        if gx < width && gy < virtual_height {
                            buffer.set_pixel(gx, gy, z + 0.1, color);
                        }
                    }
                }
            }
        }

        // Calculate beat bounce for text (bass thump effect)
        let beat_bounce = self.beat_intensity.powf(0.5) * 2.5;
        let sub_beat = (self.beat_time / self.beat_period * 2.0) % 1.0;
        let sub_bounce = if sub_beat < 0.15 { (1.0 - sub_beat / 0.15).powf(2.0) * 0.8 } else { 0.0 };

        // Render all 3D text faces with per-letter bounce
        for face in &self.text_3d.faces {
            // Calculate which letter this face belongs to based on x position
            let letter_width = 6.0;
            let half_text = self.text_width / 2.0;
            let letter_idx = ((face.center.x + half_text) / letter_width).floor() as usize;
            let letter_idx = letter_idx.min(self.letter_offsets.len().saturating_sub(1));

            // Per-letter phase offset creates wave effect
            let letter_phase = self.letter_offsets.get(letter_idx).copied().unwrap_or(0.0);

            // Calculate this letter's bounce (wave propagates through letters)
            let wave_delay = letter_phase * 0.5;
            let letter_beat_time = (self.beat_time - wave_delay).max(0.0);
            let letter_bounce = if letter_beat_time < 0.15 {
                let t = letter_beat_time / 0.15;
                // Punchy bounce with overshoot
                let bounce_curve = if t < 0.5 {
                    t * 2.0 // Rise
                } else {
                    1.0 - (t - 0.5) * 1.5 // Fall with overshoot
                };
                bounce_curve.max(0.0) * (beat_bounce + sub_bounce)
            } else {
                0.0
            };

            // Apply scale pulse and letter bounce
            let y_offset = letter_bounce;
            let letter_scale = 1.0 + letter_bounce * 0.05; // Slight scale on bounce

            let scaled_center = Vec3::new(
                face.center.x * self.scale_pulse * letter_scale,
                (face.center.y + y_offset) * self.scale_pulse * letter_scale,
                face.center.z,
            );

            // Rotate the face center (Y rotation for spin, then X tilt for isometric)
            let rotated = scaled_center.rotate_y(self.rotation).rotate_x(x_tilt);

            // Check if face is visible (backface culling)
            let rotated_normal = face.face_type.normal().rotate_y(self.rotation).rotate_x(x_tilt);
            let view_dir = Vec3::new(0.0, 0.0, 1.0); // Looking into the screen
            if rotated_normal.dot(view_dir) <= 0.0 {
                continue; // Face is pointing away from camera
            }

            // Project to screen coordinates
            let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);

            // Get shaded color with beat-synced brightness boost
            let mut color = shade_face(face.face_type, self.rotation, x_tilt, rotated.z, self.time);

            // Add brightness pulse on beat
            if letter_bounce > 0.1 {
                if let Color::Rgb(r, g, b) = color {
                    let boost = 1.0 + letter_bounce * 0.15;
                    color = Color::Rgb(
                        (r as f32 * boost).min(255.0) as u8,
                        (g as f32 * boost).min(255.0) as u8,
                        (b as f32 * boost).min(255.0) as u8,
                    );
                }
            }

            // Rasterize as a single pixel (thinner strokes)
            let px = screen_x as usize;
            let py = screen_y as usize;

            if px < width && py < virtual_height {
                buffer.set_pixel(px, py, z, color);
            }
        }

        // Convert buffer to half-block lines
        let lines = self.buffer_to_lines(&buffer, width, height);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "spinning_text"
    }

    fn on_interact(&mut self) -> bool {
        self.change_phrase();
        true
    }
}

impl SpinningTextScene {
    fn change_phrase(&mut self) {
        self.phrase_index = (self.phrase_index + 1) % PHRASES.len();
        let phrase = PHRASES[self.phrase_index];
        self.text_3d = Text3D::new(phrase, 0.8);
        self.text_width = phrase.len() as f32 * 6.0;
        self.ring_radius = self.text_width * 0.7 + 5.0;
        self.particles.ring_radius = self.ring_radius;
        self.spins_completed = 0;

        // Regenerate letter offsets for wave animation
        self.letter_offsets = (0..phrase.len())
            .map(|i| i as f32 * 0.15)
            .collect();

        // Trigger a big beat on phrase change
        self.beat_intensity = 1.0;
        self.beat_time = 0.0;

        // Clear old particles and spawn fresh celebration
        self.particles.clear_particles();
        self.particles.spawn_celebration(self.time);
    }

    // Calculate fade factor for fire elements based on z-depth AND screen position
    // Only fades fire when it's overlapping the text's screen region
    fn calc_depth_fade(&self, rotated_z: f32, screen_x: f32, screen_y: f32, center_x: f32, center_y: f32) -> f32 {
        // Check if fire is in the text's approximate screen region
        // Text occupies roughly center ± text_width/2 horizontally and center ± 4 vertically
        let text_half_width = self.text_width * 2.5;  // Screen space approximation
        let text_half_height = 12.0;  // Screen space approximation

        let dx = (screen_x - center_x).abs();
        let dy = (screen_y - center_y).abs();

        // If fire is outside text's screen region, no fade needed
        if dx > text_half_width || dy > text_half_height {
            return 1.0;
        }

        // Fire is in text region - fade based on z depth
        // Text is at z≈0, fade when z is close to 0
        let fade_distance = 8.0;   // Z distance where fade starts
        let min_opacity = 0.12;    // Minimum opacity when directly overlapping text

        let z_abs = rotated_z.abs();
        if z_abs > fade_distance {
            1.0
        } else {
            // Also factor in how centered the fire is (more centered = more fade)
            let center_factor = 1.0 - (dx / text_half_width).max(dy / text_half_height);
            let z_factor = z_abs / fade_distance;

            let fade = min_opacity + (1.0 - min_opacity) * (z_factor * 0.7 + (1.0 - center_factor) * 0.3);
            fade.clamp(min_opacity, 1.0)
        }
    }

    // Blend a fire color with background based on opacity
    fn blend_with_bg(&self, r: u8, g: u8, b: u8, opacity: f32) -> Color {
        // Background color: RGB(8, 10, 35)
        let bg_r = 8.0;
        let bg_g = 10.0;
        let bg_b = 35.0;

        Color::Rgb(
            (r as f32 * opacity + bg_r * (1.0 - opacity)) as u8,
            (g as f32 * opacity + bg_g * (1.0 - opacity)) as u8,
            (b as f32 * opacity + bg_b * (1.0 - opacity)) as u8,
        )
    }

    fn render_fire_ring(&self, buffer: &mut RenderBuffer, width: usize, height: usize,
                         focal: f32, center_x: f32, center_y: f32, x_tilt: f32) {
        use std::f32::consts::PI;

        let time = self.time;
        // Emitters are now 25% farther out
        let outer_ring_radius = self.ring_radius * 1.25;
        let ring_y = -6.0;
        // Fewer emitters (reduced from 100 to 60)
        let num_points = 60;

        // Beat-synced intensity boost for fire
        let beat_fire_boost = 1.0 + self.beat_intensity * 0.3;

        // Draw the fire ring as points around a circle in 3D space
        for i in 0..num_points {
            let base_angle = (i as f32 / num_points as f32) * PI * 2.0;

            // Fewer layers (reduced from 5 to 3) but thicker
            for layer in 0..3 {
                let layer_offset = layer as f32 * 0.3;
                let radius_var = outer_ring_radius + (layer as f32 - 1.0) * 1.0;

                let ring_x = base_angle.cos() * radius_var;
                let ring_z = base_angle.sin() * radius_var;
                let ring_y_pos = ring_y + (layer as f32 - 1.0) * 0.5;

                // Enhanced flickering with beat sync
                let flicker_y = ((time * 18.0 + base_angle * 4.0 + layer_offset * 10.0).sin() * 1.0
                    + self.beat_intensity * 1.5)
                    * (1.0 + layer as f32 * 0.25);
                let flicker_r = (time * 12.0 + base_angle * 3.0).cos() * 0.4;

                let pos = Vec3::new(
                    ring_x + flicker_r,
                    ring_y_pos + flicker_y,
                    ring_z,
                );

                let rotated = pos.rotate_y(self.rotation).rotate_x(x_tilt);
                let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);
                let px = screen_x as usize;
                let py = screen_y as usize;

                if px < width && py < height {
                    // Calculate depth-based fade (only in text region)
                    let depth_fade = self.calc_depth_fade(rotated.z, screen_x, screen_y, center_x, center_y);

                    let heat = ((time * 15.0 + base_angle * 6.0).sin() * 0.5 + 0.5) * beat_fire_boost;
                    let intensity = (time * 25.0 + base_angle * 8.0 + layer_offset * 5.0).cos() * 0.2 + 0.8;
                    let white_hot = ((time * 30.0 + base_angle * 10.0).sin() * 0.5 + 0.5) * 0.35;

                    let r = 255;
                    let g = ((150.0 + 105.0 * heat * intensity + 100.0 * white_hot) * beat_fire_boost).min(255.0) as u8;
                    let b = ((50.0 + 150.0 * white_hot + 50.0 * heat) * beat_fire_boost).min(255.0) as u8;

                    let color = self.blend_with_bg(r, g, b, depth_fade);
                    buffer.set_pixel(px, py, z, color);

                    // Glow around emitters (also faded)
                    if layer == 0 || layer == 2 {
                        for (dx, dy) in &[(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1)] {
                            let gx = (px as i32 + dx) as usize;
                            let gy = (py as i32 + dy) as usize;
                            if gx < width && gy < height {
                                let dim = 0.55;
                                let gr = (r as f32 * dim) as u8;
                                let gg = (g as f32 * dim) as u8;
                                let gb = (b as f32 * dim * 0.4) as u8;
                                let glow_color = self.blend_with_bg(gr, gg, gb, depth_fade);
                                buffer.set_pixel(gx, gy, z + 0.1, glow_color);
                            }
                        }
                    }
                }
            }
        }

        // Fire pillars at cardinal points (rock band pyro style)
        let num_pillars = 8;
        for pillar in 0..num_pillars {
            let pillar_angle = (pillar as f32 / num_pillars as f32) * PI * 2.0;
            let pillar_x = pillar_angle.cos() * outer_ring_radius;
            let pillar_z = pillar_angle.sin() * outer_ring_radius;

            // Multiple flame particles rising from pillar
            for flame_idx in 0..6 {
                let flame_phase = (time * 5.0 + pillar_angle * 2.0 + flame_idx as f32 * 0.16) % 1.0;
                let flame_height = flame_phase * 8.0 * beat_fire_boost;
                let intensity = (1.0 - flame_phase).powf(0.35) * beat_fire_boost;

                let wobble = (time * 12.0 + pillar_angle * 3.0 + flame_idx as f32).sin() * 0.6 * flame_phase;

                let pos = Vec3::new(
                    pillar_x + wobble,
                    ring_y + flame_height,
                    pillar_z + wobble * 0.5,
                );

                let rotated = pos.rotate_y(self.rotation).rotate_x(x_tilt);
                let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);
                let px = screen_x as usize;
                let py = screen_y as usize;

                if px < width && py < height && intensity > 0.1 {
                    // Calculate depth-based fade (only in text region)
                    let depth_fade = self.calc_depth_fade(rotated.z, screen_x, screen_y, center_x, center_y);

                    let white_core = (1.0 - flame_phase).powf(1.5);
                    let r = 255;
                    let g = (220.0 * intensity * (1.0 - flame_phase * 0.2) + 35.0 * white_core) as u8;
                    let b = (100.0 * intensity * (1.0 - flame_phase * 0.5) + 155.0 * white_core) as u8;

                    let color = self.blend_with_bg(r, g, b, depth_fade);
                    buffer.set_pixel(px, py, z - 0.3, color);
                }
            }
        }

        // Reduced rising flames (20 instead of 40)
        let num_flames = 20;
        for i in 0..num_flames {
            let base_angle = (i as f32 / num_flames as f32) * PI * 2.0;

            for phase_offset in 0..2 {
                let flame_phase = (time * 3.5 + base_angle * 2.0 + phase_offset as f32 * 0.5) % 1.0;

                let ring_x = base_angle.cos() * outer_ring_radius;
                let ring_z = base_angle.sin() * outer_ring_radius;

                let flame_height = flame_phase * 5.0 * beat_fire_boost;
                let flame_y = ring_y + flame_height;
                let intensity = (1.0 - flame_phase).powf(0.4);

                let wobble_x = (time * 10.0 + base_angle * 5.0).sin() * 0.6 * flame_phase;
                let wobble_z = (time * 8.0 + base_angle * 4.0).cos() * 0.6 * flame_phase;

                let pos = Vec3::new(ring_x + wobble_x, flame_y, ring_z + wobble_z);
                let rotated = pos.rotate_y(self.rotation).rotate_x(x_tilt);
                let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);

                let px = screen_x as usize;
                let py = screen_y as usize;

                if px < width && py < height && intensity > 0.15 {
                    // Calculate depth-based fade (only in text region)
                    let depth_fade = self.calc_depth_fade(rotated.z, screen_x, screen_y, center_x, center_y);

                    let white = (1.0 - flame_phase) * 0.45;
                    let r = 255;
                    let g = (200.0 * intensity * (1.0 - flame_phase * 0.3) + 55.0 * white) as u8;
                    let b = (80.0 * intensity * (1.0 - flame_phase * 0.7) + 100.0 * white) as u8;

                    let color = self.blend_with_bg(r, g, b, depth_fade);
                    buffer.set_pixel(px, py, z - 0.5, color);
                }
            }
        }

        // Heat shimmer/distortion effect above the fire
        self.render_heat_shimmer(buffer, width, height, focal, center_x, center_y, x_tilt, outer_ring_radius);
    }

    fn render_heat_shimmer(&self, buffer: &mut RenderBuffer, width: usize, height: usize,
                            focal: f32, center_x: f32, center_y: f32, x_tilt: f32, ring_radius: f32) {
        use std::f32::consts::PI;

        let time = self.time;
        let shimmer_points = 30;

        // Shimmer particles that rise and distort the air
        for i in 0..shimmer_points {
            let base_angle = (i as f32 / shimmer_points as f32) * PI * 2.0;

            for phase in 0..3 {
                let shimmer_phase = (time * 2.0 + base_angle * 1.5 + phase as f32 * 0.33) % 1.0;
                let shimmer_height = shimmer_phase * 10.0 + 2.0; // Start above fire

                // More pronounced wobble for heat distortion look
                let wobble_x = (time * 8.0 + base_angle * 4.0 + shimmer_height * 0.5).sin() * 1.2;
                let wobble_z = (time * 6.0 + base_angle * 3.0 + shimmer_height * 0.4).cos() * 0.8;

                let pos = Vec3::new(
                    base_angle.cos() * ring_radius + wobble_x,
                    -6.0 + shimmer_height,
                    base_angle.sin() * ring_radius + wobble_z,
                );

                let rotated = pos.rotate_y(self.rotation).rotate_x(x_tilt);
                let (screen_x, screen_y, z) = project(rotated, focal, center_x, center_y);
                let px = screen_x as usize;
                let py = screen_y as usize;

                // Shimmer is subtle, semi-transparent looking
                let alpha = (1.0 - shimmer_phase).powf(0.6) * 0.3;
                if px < width && py < height && alpha > 0.05 {
                    // Very subtle warm tint
                    let warm_r = (40.0 * alpha) as u8;
                    let warm_g = (25.0 * alpha) as u8;
                    let warm_b = (15.0 * alpha) as u8;

                    // Only render shimmer if there's no solid object in front
                    if buffer.z_buffer[py * width + px] > z {
                        // Blend with background - creates wavy air effect
                        let existing = buffer.get_pixel(px, py);
                        if let Some(Color::Rgb(er, eg, eb)) = existing {
                            let blend = alpha;
                            buffer.set_pixel(px, py, z + 5.0, Color::Rgb(
                                ((er as f32 * (1.0 - blend) + (er as f32 + warm_r as f32 * 3.0) * blend)).min(255.0) as u8,
                                ((eg as f32 * (1.0 - blend) + (eg as f32 + warm_g as f32 * 2.0) * blend)).min(255.0) as u8,
                                ((eb as f32 * (1.0 - blend) + (eb as f32 + warm_b as f32) * blend)).min(255.0) as u8,
                            ));
                        }
                    }
                }
            }
        }
    }

    fn buffer_to_lines<'a>(&self, buffer: &RenderBuffer, width: usize, height: usize) -> Vec<Line<'a>> {
        let mut lines = Vec::with_capacity(height);
        let bg_color = Color::Rgb(8, 10, 35); // Darker SEGA blue for contrast

        for row in 0..height {
            let mut spans = Vec::with_capacity(width);

            for col in 0..width {
                let top_row = row * 2;
                let bottom_row = row * 2 + 1;

                let top_color = buffer.get_pixel(col, top_row).unwrap_or(bg_color);
                let bottom_color = buffer.get_pixel(col, bottom_row).unwrap_or(bg_color);

                // Use half-block character: ▀ (upper half block)
                // Foreground = top color, Background = bottom color
                let style = Style::default().fg(top_color).bg(bottom_color);
                spans.push(Span::styled("▀", style));
            }

            lines.push(Line::from(spans));
        }

        lines
    }
}
