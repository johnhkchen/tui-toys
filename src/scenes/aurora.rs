use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;
use std::f32::consts::{PI, TAU};

use crate::scenes::Scene;
use crate::utils::colors::hsv_to_color;

/// Aurora Plasma Kaleidoscope Scene
/// Combines plasma color fields, aurora ribbon modulation, and kaleidoscopic radial symmetry
pub struct AuroraScene {
    time: f32,
    fold_count: u32,       // Kaleidoscope folds (default: 6)
    rotation_offset: f32,  // Slowly rotating kaleidoscope
}

impl AuroraScene {
    /// Simple hash function for pseudo-random values
    fn hash(x: f32, y: f32, seed: f32) -> f32 {
        let n = (x * 127.1 + y * 311.7 + seed * 758.5).sin() * 43758.5453;
        n.fract()
    }

    /// Convert to polar coordinates, fold angle into one slice, mirror alternates
    /// Returns (tx, ty, r, folded_angle, segment_index, is_mirrored)
    fn kaleidoscope_transform(&self, x: f32, y: f32, cx: f32, cy: f32) -> KaleidoscopeResult {
        let dx = x - cx;
        let dy = (y - cy) * 2.0; // Aspect ratio compensation
        let r = (dx * dx + dy * dy).sqrt();
        let theta = dy.atan2(dx) + self.rotation_offset;

        let slice = TAU / self.fold_count as f32;
        let segment = ((theta / slice).floor() as i32).rem_euclid(self.fold_count as i32) as u32;
        let mut folded = theta.rem_euclid(slice);
        let is_mirrored = segment % 2 == 1;
        if is_mirrored {
            folded = slice - folded; // Mirror alternate slices
        }

        KaleidoscopeResult {
            tx: r * folded.cos(),
            ty: r * folded.sin(),
            r,
            angle: folded,
            segment,
            is_mirrored,
        }
    }

    /// Sparkling sequin effect - random glittery points that twinkle
    fn compute_sequins(&self, tx: f32, ty: f32, r: f32) -> f32 {
        let t = self.time;

        // Create a grid of potential sequin locations
        let grid_size = 8.0;
        let gx = (tx / grid_size).floor();
        let gy = (ty / grid_size).floor();

        // Hash to determine if this cell has a sequin
        let has_sequin = Self::hash(gx, gy, 1.0) > 0.7;

        if !has_sequin {
            return 0.0;
        }

        // Sequin position within cell (jittered)
        let sx = (gx + 0.3 + Self::hash(gx, gy, 2.0) * 0.4) * grid_size;
        let sy = (gy + 0.3 + Self::hash(gx, gy, 3.0) * 0.4) * grid_size;

        // Distance to sequin center
        let dist = ((tx - sx).powi(2) + (ty - sy).powi(2)).sqrt();

        // Sequin size (small bright spot)
        let size = 2.0 + Self::hash(gx, gy, 4.0) * 2.0;

        if dist > size {
            return 0.0;
        }

        // Twinkle animation - each sequin has its own phase
        let phase = Self::hash(gx, gy, 5.0) * TAU;
        let twinkle_speed = 3.0 + Self::hash(gx, gy, 6.0) * 4.0;
        let twinkle = ((t * twinkle_speed + phase).sin() * 0.5 + 0.5).powf(2.0);

        // Brightness falls off from center
        let brightness = (1.0 - dist / size).powf(0.5);

        // Sequins are brighter in outer regions
        let radial_boost = (r * 0.01).min(1.0) * 0.5 + 0.5;

        (brightness * twinkle * radial_boost).min(1.0)
    }

    /// Secondary smaller sequins for extra sparkle
    fn compute_micro_sequins(&self, tx: f32, ty: f32, r: f32) -> f32 {
        let t = self.time;

        // Smaller, denser grid
        let grid_size = 4.0;
        let gx = (tx / grid_size).floor();
        let gy = (ty / grid_size).floor();

        // More sequins but dimmer
        let has_sequin = Self::hash(gx + 100.0, gy + 100.0, 1.0) > 0.6;

        if !has_sequin {
            return 0.0;
        }

        let sx = (gx + 0.2 + Self::hash(gx, gy, 12.0) * 0.6) * grid_size;
        let sy = (gy + 0.2 + Self::hash(gx, gy, 13.0) * 0.6) * grid_size;

        let dist = ((tx - sx).powi(2) + (ty - sy).powi(2)).sqrt();
        let size = 1.0 + Self::hash(gx, gy, 14.0) * 1.5;

        if dist > size {
            return 0.0;
        }

        // Faster twinkle for micro sequins
        let phase = Self::hash(gx, gy, 15.0) * TAU;
        let twinkle = ((t * 6.0 + phase).sin() * 0.5 + 0.5).powf(3.0);

        let brightness = (1.0 - dist / size).powf(0.3);

        (brightness * twinkle * 0.6).min(1.0)
    }

    /// Half-and-half pattern - creates contrasting regions within each segment
    fn compute_half_split(&self, angle: f32, r: f32) -> f32 {
        let t = self.time;
        let slice = TAU / self.fold_count as f32;

        // Position within the folded slice (0 to 1)
        let slice_pos = angle / slice;

        // Create diagonal split that shifts over time
        let split_angle = (t * 0.3).sin() * 0.2 + 0.5; // Oscillates around middle
        let split_width = 0.08; // Soft edge width

        // Diagonal split based on radius and angle position
        let diagonal = slice_pos + (r * 0.003);
        let split = ((diagonal - split_angle) / split_width).tanh() * 0.5 + 0.5;

        split
    }

    /// Pulsing concentric rings emanating from center
    fn compute_rings(&self, r: f32) -> f32 {
        let t = self.time;

        let ring1 = ((r * 0.3 - t * 30.0).sin() * 0.5 + 0.5).powf(4.0);
        let ring2 = ((r * 0.15 - t * 20.0).sin() * 0.5 + 0.5).powf(3.0);
        let ring3 = ((r * 0.08 + t * 15.0).sin() * 0.5 + 0.5).powf(2.0);

        (ring1 * 0.4 + ring2 * 0.35 + ring3 * 0.25).min(1.0)
    }

    /// Star burst rays emanating from center
    fn compute_starburst(&self, angle: f32, r: f32) -> f32 {
        let t = self.time;

        let ray_count = 12.0;
        let ray1 = ((angle * ray_count + t * 0.5).sin().abs()).powf(8.0);
        let ray2 = ((angle * ray_count * 2.0 - t * 0.3).sin().abs()).powf(12.0);

        let distance_factor = (1.0 - (r * 0.01).min(0.7)) * (1.0 + (r * 0.05 + t).sin() * 0.2);

        (ray1 * 0.6 + ray2 * 0.4) * distance_factor
    }

    /// Flower petal patterns
    fn compute_petals(&self, angle: f32, r: f32) -> f32 {
        let t = self.time;

        let petal_count = 6.0;
        let petal = (angle * petal_count + t * 0.4).cos().abs();

        let petal_radius = 30.0 + (t * 0.5).sin() * 10.0;
        let in_petal = if r < petal_radius {
            let normalized_r = r / petal_radius;
            petal * (1.0 - normalized_r * 0.5)
        } else {
            let outer_petal = (angle * petal_count * 2.0 - t * 0.3).cos().abs();
            outer_petal * (1.0 / (1.0 + (r - petal_radius) * 0.02))
        };

        in_petal.powf(1.5)
    }

    /// Crystalline/gem facet effect
    fn compute_crystal(&self, tx: f32, ty: f32, r: f32) -> f32 {
        let t = self.time;

        let scale = 0.08;
        let grid_x = (tx * scale).floor();
        let grid_y = (ty * scale * 1.732).floor();

        let facet = ((grid_x + grid_y * 0.5 + t * 2.0).sin() * 0.5 + 0.5).powf(0.5);
        let highlight = ((tx * 0.15 + ty * 0.15 + t * 3.0).sin() * 0.5 + 0.5).powf(6.0);

        let fade = 1.0 / (1.0 + r * 0.008);

        (facet * 0.7 + highlight * 0.3) * fade
    }

    /// Spiral arms pattern
    fn compute_spirals(&self, angle: f32, r: f32) -> f32 {
        let t = self.time;

        let spiral_tightness = 0.15;
        let arm_count = 3.0;

        let spiral1 = ((angle * arm_count + r * spiral_tightness - t * 1.5).sin() * 0.5 + 0.5).powf(3.0);
        let spiral2 = ((angle * arm_count - r * spiral_tightness * 0.7 + t * 1.2).sin() * 0.5 + 0.5).powf(3.0);

        spiral1 * 0.6 + spiral2 * 0.4
    }

    /// Classic plasma interference pattern
    fn compute_plasma(&self, tx: f32, ty: f32, r: f32) -> f32 {
        let t = self.time;

        let v1 = (tx * 0.1 + t * 1.5).sin();
        let v2 = (ty * 0.1 + t * 1.3).sin();
        let v3 = ((tx + ty) * 0.07 + t * 1.1).sin();
        let v4 = (r * 0.05 + t * 0.9).sin();

        (v1 + v2 + v3 + v4 + 4.0) / 8.0
    }

    /// Aurora shimmer ribbons
    fn compute_aurora(&self, tx: f32, ty: f32, r: f32) -> f32 {
        let t = self.time;

        let mut intensity = 0.0;
        for i in 0..3 {
            let phase = i as f32 * PI / 3.0;
            let ribbon = (ty * 0.08 + tx * 0.02 + t * (1.5 + i as f32 * 0.3) + phase).sin();
            let glow = (-ribbon.powi(2) * 3.0).exp();
            let shimmer = (r * 0.03 + t * 4.0 + i as f32).sin() * 0.3 + 0.7;
            intensity += glow * shimmer;
        }

        (intensity / 3.0).clamp(0.0, 1.0)
    }

    /// Breathing/pulsing center glow
    fn compute_center_glow(&self, r: f32) -> f32 {
        let t = self.time;

        let pulse = (t * 2.0).sin() * 0.3 + 0.7;
        let glow = (-r * r * 0.0003).exp() * pulse;
        let core = (-r * r * 0.002).exp();

        (glow * 0.7 + core * 0.3).min(1.0)
    }

    /// Combine all effects into final intensity value
    fn combine_effects(&self, effects: &EffectValues, r: f32) -> f32 {
        let t = self.time;

        let cycle = (t * 0.1).sin() * 0.5 + 0.5;
        let cycle2 = (t * 0.07 + 1.0).sin() * 0.5 + 0.5;

        let geometric = effects.rings * 0.2
            + effects.starburst * 0.15
            + effects.petals * 0.2
            + effects.spirals * 0.15
            + effects.crystal * 0.15
            + effects.half_split * 0.15;

        let organic = effects.plasma * 0.5 + effects.aurora * 0.5;

        let base = geometric * (0.4 + cycle * 0.3) + organic * (0.3 + cycle2 * 0.3);

        // Add center glow
        let with_glow = base * (1.0 - effects.center_glow * 0.3) + effects.center_glow * 0.4;

        // Add sequin sparkles on top
        let with_sequins = with_glow + effects.sequins * 0.5 + effects.micro_sequins * 0.25;

        let distance_mod = 1.0 - (r * 0.003).min(0.4);

        (with_sequins * distance_mod).clamp(0.0, 1.0)
    }

    /// Map intensity to psychedelic color with half-and-half effect
    fn value_to_color(
        &self,
        value: f32,
        r: f32,
        k: &KaleidoscopeResult,
        effects: &EffectValues,
    ) -> Color {
        let t = self.time;

        // Base hue calculation
        let hue_base = t * 25.0;
        let hue_radial = r * 0.8;
        let hue_angular = k.angle * 30.0 / PI;
        let hue_value = value * 100.0;
        let hue_crystal = effects.crystal * 60.0;

        let mut hue = hue_base + hue_radial + hue_angular + hue_value + hue_crystal;

        // HALF-AND-HALF: Shift hue based on segment and split position
        // Alternate segments get complementary color shift
        if k.segment % 2 == 0 {
            hue += 30.0; // Warm shift
        } else {
            hue -= 30.0; // Cool shift
        }

        // Additional split within segment based on half_split value
        if effects.half_split > 0.5 {
            hue += 45.0 * (effects.half_split - 0.5) * 2.0;
        } else {
            hue -= 45.0 * (0.5 - effects.half_split) * 2.0;
        }

        // Mirrored segments get slight saturation/value variation
        let mirror_mod = if k.is_mirrored { 0.05 } else { 0.0 };

        let hue = hue.rem_euclid(360.0);

        // Saturation
        let sat_base = 0.85;
        let sat_mod = effects.aurora * 0.1 + effects.starburst * 0.05 - mirror_mod;
        let sat = sat_base + sat_mod;

        // Value/brightness
        let val_base = 0.15 + value * 0.75;

        // Sequins are extra bright (white/silvery)
        let sequin_boost = (effects.sequins + effects.micro_sequins * 0.5).min(1.0);

        let val_highlight = if effects.starburst > 0.7 || effects.center_glow > 0.5 {
            0.15
        } else {
            0.0
        };

        let val = (val_base + val_highlight + sequin_boost * 0.4).min(1.0);

        // For bright sequins, reduce saturation to make them look silvery/sparkly
        let final_sat = if sequin_boost > 0.3 {
            sat * (1.0 - sequin_boost * 0.7)
        } else {
            sat
        }.clamp(0.0, 1.0);

        hsv_to_color(hue, final_sat, val)
    }

    /// Compute the color for a single pixel
    fn compute_pixel(&self, col: usize, row: usize, width: usize, height: usize) -> Color {
        let x = col as f32;
        let y = row as f32;
        let cx = width as f32 / 2.0;
        let cy = height as f32 / 2.0;

        // Transform through kaleidoscope
        let k = self.kaleidoscope_transform(x, y, cx, cy);

        // Compute all effect layers
        let effects = EffectValues {
            rings: self.compute_rings(k.r),
            starburst: self.compute_starburst(k.angle, k.r),
            petals: self.compute_petals(k.angle, k.r),
            crystal: self.compute_crystal(k.tx, k.ty, k.r),
            spirals: self.compute_spirals(k.angle, k.r),
            plasma: self.compute_plasma(k.tx, k.ty, k.r),
            aurora: self.compute_aurora(k.tx, k.ty, k.r),
            center_glow: self.compute_center_glow(k.r),
            sequins: self.compute_sequins(k.tx, k.ty, k.r),
            micro_sequins: self.compute_micro_sequins(k.tx, k.ty, k.r),
            half_split: self.compute_half_split(k.angle, k.r),
        };

        // Combine all effects
        let combined = self.combine_effects(&effects, k.r);

        // Map to color
        self.value_to_color(combined, k.r, &k, &effects)
    }
}

/// Result of kaleidoscope transformation
struct KaleidoscopeResult {
    tx: f32,           // Transformed x
    ty: f32,           // Transformed y
    r: f32,            // Radius from center
    angle: f32,        // Folded angle within slice
    segment: u32,      // Which segment (0 to fold_count-1)
    is_mirrored: bool, // Whether this segment is mirrored
}

/// Helper struct to pass effect values around
struct EffectValues {
    rings: f32,
    starburst: f32,
    petals: f32,
    crystal: f32,
    spirals: f32,
    plasma: f32,
    aurora: f32,
    center_glow: f32,
    sequins: f32,
    micro_sequins: f32,
    half_split: f32,
}

impl Scene for AuroraScene {
    fn new() -> Self {
        Self {
            time: 0.0,
            fold_count: 6, // Hexagonal symmetry
            rotation_offset: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        // Slowly rotate the kaleidoscope
        self.rotation_offset += delta_time * 0.12;
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let width = area.width as usize;
        let height = area.height as usize;

        // Virtual height is doubled for half-block rendering
        let virtual_height = height * 2;

        let mut lines = Vec::with_capacity(height);

        for row in 0..height {
            let mut spans = Vec::with_capacity(width);

            for col in 0..width {
                // Compute colors for top and bottom halves of the character cell
                let color_top = self.compute_pixel(col, row * 2, width, virtual_height);
                let color_bottom = self.compute_pixel(col, row * 2 + 1, width, virtual_height);

                // Use half-block character: top half is foreground, bottom half is background
                let style = Style::default().fg(color_top).bg(color_bottom);
                spans.push(Span::styled("▀", style));
            }

            lines.push(Line::from(spans));
        }

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "aurora"
    }
}
