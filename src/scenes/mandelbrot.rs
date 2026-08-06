use rand::Rng;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;

// ============================================================================
// Color Palettes
// ============================================================================

#[derive(Clone, Copy)]
struct GradientColor {
    r: f32,
    g: f32,
    b: f32,
}

impl GradientColor {
    const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r: r as f32, g: g as f32, b: b as f32 }
    }

    fn lerp(a: Self, b: Self, t: f32) -> Self {
        Self {
            r: a.r + (b.r - a.r) * t,
            g: a.g + (b.g - a.g) * t,
            b: a.b + (b.b - a.b) * t,
        }
    }

    fn to_color(self) -> Color {
        Color::Rgb(self.r as u8, self.g as u8, self.b as u8)
    }
}

struct Palette {
    colors: &'static [GradientColor],
    name: &'static str,
}

impl Palette {
    fn sample(&self, t: f32) -> GradientColor {
        let t = t.fract().abs();
        let scaled = t * (self.colors.len() - 1) as f32;
        let idx = (scaled as usize).min(self.colors.len() - 2);
        let frac = scaled - idx as f32;
        GradientColor::lerp(self.colors[idx], self.colors[idx + 1], frac)
    }
}

const PALETTE_FIRE: Palette = Palette {
    colors: &[
        GradientColor::new(180, 50, 0), GradientColor::new(220, 80, 0),
        GradientColor::new(255, 130, 20), GradientColor::new(255, 200, 80),
        GradientColor::new(255, 240, 150), GradientColor::new(255, 255, 220),
        GradientColor::new(255, 240, 150), GradientColor::new(255, 200, 80),
        GradientColor::new(255, 130, 20), GradientColor::new(220, 80, 0),
        GradientColor::new(180, 50, 0),
    ],
    name: "Fire",
};

const PALETTE_OCEAN: Palette = Palette {
    colors: &[
        GradientColor::new(20, 60, 140), GradientColor::new(30, 100, 180),
        GradientColor::new(50, 150, 210), GradientColor::new(100, 200, 240),
        GradientColor::new(180, 240, 255), GradientColor::new(240, 255, 255),
        GradientColor::new(180, 240, 255), GradientColor::new(100, 200, 240),
        GradientColor::new(50, 150, 210), GradientColor::new(30, 100, 180),
        GradientColor::new(20, 60, 140),
    ],
    name: "Ocean",
};

const PALETTE_RAINBOW: Palette = Palette {
    colors: &[
        GradientColor::new(255, 80, 80), GradientColor::new(255, 160, 60),
        GradientColor::new(255, 240, 80), GradientColor::new(120, 255, 80),
        GradientColor::new(80, 255, 200), GradientColor::new(80, 200, 255),
        GradientColor::new(120, 120, 255), GradientColor::new(200, 100, 255),
        GradientColor::new(255, 100, 200), GradientColor::new(255, 80, 120),
        GradientColor::new(255, 80, 80),
    ],
    name: "Rainbow",
};

const PALETTE_ELECTRIC: Palette = Palette {
    colors: &[
        GradientColor::new(100, 50, 180), GradientColor::new(150, 80, 220),
        GradientColor::new(200, 120, 255), GradientColor::new(230, 180, 255),
        GradientColor::new(255, 230, 255), GradientColor::new(200, 255, 230),
        GradientColor::new(120, 255, 200), GradientColor::new(80, 220, 160),
        GradientColor::new(60, 180, 130), GradientColor::new(80, 140, 150),
        GradientColor::new(100, 50, 180),
    ],
    name: "Electric",
};

const PALETTE_GOLD: Palette = Palette {
    colors: &[
        GradientColor::new(150, 100, 50), GradientColor::new(190, 140, 60),
        GradientColor::new(230, 180, 80), GradientColor::new(255, 220, 120),
        GradientColor::new(255, 245, 180), GradientColor::new(255, 255, 230),
        GradientColor::new(255, 245, 180), GradientColor::new(255, 220, 120),
        GradientColor::new(230, 180, 80), GradientColor::new(190, 140, 60),
        GradientColor::new(150, 100, 50),
    ],
    name: "Gold",
};

const PALETTES: &[Palette] = &[
    PALETTE_FIRE, PALETTE_OCEAN, PALETTE_RAINBOW, PALETTE_ELECTRIC, PALETTE_GOLD,
];

// ============================================================================
// Fractal Types
// ============================================================================

#[derive(Clone, Copy)]
pub enum FractalType {
    Mandelbrot,
    Julia { cx: f64, cy: f64 },
}

impl FractalType {
    fn name(&self) -> &'static str {
        match self {
            FractalType::Mandelbrot => "Mandelbrot",
            FractalType::Julia { .. } => "Julia",
        }
    }

    /// Calculate escape iterations for a point
    fn iterations(&self, px: f64, py: f64, max_iter: u32) -> (u32, f64) {
        match self {
            FractalType::Mandelbrot => mandelbrot_iter(px, py, max_iter),
            FractalType::Julia { cx, cy } => julia_iter(px, py, *cx, *cy, max_iter),
        }
    }
}

fn mandelbrot_iter(cx: f64, cy: f64, max_iter: u32) -> (u32, f64) {
    let mut x = 0.0_f64;
    let mut y = 0.0_f64;
    let mut x2 = 0.0_f64;
    let mut y2 = 0.0_f64;
    let mut iter = 0u32;
    let bailout = 256.0_f64;

    while x2 + y2 <= bailout && iter < max_iter {
        y = (x + x) * y + cy;
        x = x2 - y2 + cx;
        x2 = x * x;
        y2 = y * y;
        iter += 1;
    }

    smooth_result(iter, x2, y2, max_iter)
}

fn julia_iter(mut x: f64, mut y: f64, cx: f64, cy: f64, max_iter: u32) -> (u32, f64) {
    let mut x2 = x * x;
    let mut y2 = y * y;
    let mut iter = 0u32;
    let bailout = 256.0_f64;

    while x2 + y2 <= bailout && iter < max_iter {
        y = (x + x) * y + cy;
        x = x2 - y2 + cx;
        x2 = x * x;
        y2 = y * y;
        iter += 1;
    }

    smooth_result(iter, x2, y2, max_iter)
}

fn smooth_result(iter: u32, x2: f64, y2: f64, max_iter: u32) -> (u32, f64) {
    if iter == max_iter {
        (iter, 0.0)
    } else {
        let log_zn = (x2 + y2).ln() / 2.0;
        let nu = (log_zn / std::f64::consts::LN_2).ln() / std::f64::consts::LN_2;
        let smooth = iter as f64 + 1.0 - nu;
        (iter, smooth.max(0.0))
    }
}

// ============================================================================
// Smooth Second-Order Camera System with Ease-Out
// ============================================================================

#[derive(Clone, Copy)]
struct SmoothValue {
    value: f64,
    velocity: f64,
}

impl SmoothValue {
    fn new(initial: f64) -> Self {
        Self { value: initial, velocity: 0.0 }
    }

    /// Update using exponential ease-out with velocity damping
    fn update(&mut self, target: f64, dt: f64, ease_speed: f64) {
        let delta = target - self.value;

        // Exponential ease-out: velocity approaches delta proportionally
        // This naturally decelerates as we get closer to target
        let target_velocity = delta * ease_speed;

        // Smooth velocity changes (prevents instant velocity jumps)
        let velocity_ease = (ease_speed * 0.5).min(8.0);
        self.velocity += (target_velocity - self.velocity) * velocity_ease * dt;

        // Apply velocity
        self.value += self.velocity * dt;

        // Snap when very close to prevent endless creeping
        if delta.abs() < 1e-10 && self.velocity.abs() < 1e-10 {
            self.value = target;
            self.velocity = 0.0;
        }
    }
}

struct SmoothCamera {
    x: SmoothValue,
    y: SmoothValue,
    target_x: f64,
    target_y: f64,
    ease_speed: f64,
}

impl SmoothCamera {
    fn new(x: f64, y: f64, ease_speed: f64) -> Self {
        Self {
            x: SmoothValue::new(x),
            y: SmoothValue::new(y),
            target_x: x,
            target_y: y,
            ease_speed,
        }
    }

    fn set_target(&mut self, x: f64, y: f64) {
        self.target_x = x;
        self.target_y = y;
    }

    fn update(&mut self, dt: f64) {
        self.x.update(self.target_x, dt, self.ease_speed);
        self.y.update(self.target_y, dt, self.ease_speed);
    }

    fn position(&self) -> (f64, f64) {
        (self.x.value, self.y.value)
    }
}

// ============================================================================
// Fractal Explorer (shared pan/zoom logic)
// ============================================================================

struct FractalExplorer {
    fractal: FractalType,
    camera: SmoothCamera,
    zoom: f64,
    zoom_speed: f64,
    refocus_zoom: f64,
}

impl FractalExplorer {
    fn new(fractal: FractalType, start_x: f64, start_y: f64) -> Self {
        let mut explorer = Self {
            fractal,
            camera: SmoothCamera::new(start_x, start_y, 2.5),
            zoom: 1.0,
            zoom_speed: 0.15,
            refocus_zoom: 1.0,
        };
        explorer.pick_new_target();
        explorer
    }

    fn update(&mut self, dt: f64) {
        self.camera.update(dt);
        self.zoom *= 1.0 + (self.zoom_speed * dt);

        // Check if we should home (higher thresholds = less frequent refocusing)
        let should_home = if self.zoom / self.refocus_zoom >= 6.0 {
            true
        } else if self.zoom / self.refocus_zoom >= 3.0 {
            !self.has_good_boundary_nearby()
        } else {
            false
        };

        if should_home {
            self.pick_new_target();
            self.refocus_zoom = self.zoom;
        }
    }

    fn has_good_boundary_nearby(&self) -> bool {
        let (cx, cy) = self.camera.position();
        let base_size = 3.5 / self.zoom;
        let view_width = base_size * 2.0;
        let view_height = base_size;

        let mut good_points = 0;
        let samples = 20;

        for i in 0..samples {
            let angle = (i as f64 / samples as f64) * std::f64::consts::TAU;
            let radius = 0.15;

            let test_x = cx + angle.cos() * radius * view_width;
            let test_y = cy + angle.sin() * radius * view_height;

            let (iter, _) = self.fractal.iterations(test_x, test_y, 200);

            if iter > 20 && iter < 180 {
                good_points += 1;
            }
        }

        good_points >= samples / 4
    }

    fn pick_new_target(&mut self) {
        let mut rng = rand::thread_rng();
        let (cx, cy) = self.camera.position();

        let base_size = 3.5 / self.zoom;
        let view_width = base_size * 2.0;
        let view_height = base_size;

        let mut best_point: Option<(f64, f64)> = None;
        let mut best_score = 0u32;

        for _ in 0..80 {
            let rx: f64 = rng.gen_range(-0.25..0.25);
            let ry: f64 = rng.gen_range(-0.25..0.25);

            let test_x = cx + rx * view_width;
            let test_y = cy + ry * view_height;

            let (iter, _) = self.fractal.iterations(test_x, test_y, 300);

            if iter > 30 && iter < 250 {
                let score = if iter > 60 && iter < 200 { iter + 100 } else { iter };
                if score > best_score {
                    best_score = score;
                    best_point = Some((test_x, test_y));
                }
            }
        }

        if let Some((new_x, new_y)) = best_point {
            self.camera.set_target(new_x, new_y);
        } else {
            // Fallback based on fractal type
            let fallback = self.get_fallback_point();
            self.camera.set_target(fallback.0, fallback.1);
            self.camera.x.value = fallback.0;
            self.camera.y.value = fallback.1;
            self.camera.x.velocity = 0.0;
            self.camera.y.velocity = 0.0;
            self.zoom = 1.0;
            self.refocus_zoom = 1.0;
        }
    }

    fn get_fallback_point(&self) -> (f64, f64) {
        let mut rng = rand::thread_rng();
        match self.fractal {
            FractalType::Mandelbrot => {
                let fallbacks = [
                    (-0.7463, 0.1102), (-0.7453, 0.1127), (-0.16, 1.0405),
                    (-1.25066, 0.02012), (0.28, 0.53), (-0.235125, 0.827215),
                ];
                let (ox, oy) = fallbacks[rng.gen_range(0..fallbacks.len())];
                (ox + rng.gen_range(-0.005..0.005), oy + rng.gen_range(-0.005..0.005))
            }
            FractalType::Julia { .. } => {
                // Julia sets are centered at origin, find boundary points
                let angle: f64 = rng.gen_range(0.0..std::f64::consts::TAU);
                let radius: f64 = rng.gen_range(0.5..1.2);
                (angle.cos() * radius, angle.sin() * radius)
            }
        }
    }

    fn iterations_at(&self, px: f64, py: f64, max_iter: u32) -> (u32, f64) {
        self.fractal.iterations(px, py, max_iter)
    }
}

// ============================================================================
// Scene Implementation
// ============================================================================

pub struct MandelbrotScene {
    explorer: FractalExplorer,
    time: f32,
    color_offset: f32,
    current_palette: usize,
    palette_blend: f32,
}

impl Scene for MandelbrotScene {
    fn new() -> Self {
        Self {
            explorer: FractalExplorer::new(FractalType::Mandelbrot, -0.5, 0.0),
            time: 0.0,
            color_offset: 0.0,
            current_palette: 0,
            palette_blend: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        let dt = delta_time as f64;

        self.color_offset += delta_time * 0.2;

        self.palette_blend += delta_time * 0.03;
        if self.palette_blend >= 1.0 {
            self.palette_blend = 0.0;
            self.current_palette = (self.current_palette + 1) % PALETTES.len();
        }

        self.explorer.update(dt);
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let lines = self.render_fractal(area);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "mandelbrot"
    }
}

// Julia scene using the same explorer logic
pub struct JuliaScene {
    explorer: FractalExplorer,
    time: f32,
    color_offset: f32,
    current_palette: usize,
    palette_blend: f32,
    julia_time: f32, // For animating Julia parameter
}

impl Scene for JuliaScene {
    fn new() -> Self {
        // Start with a beautiful Julia set parameter
        let cx = -0.7269;
        let cy = 0.1889;

        Self {
            explorer: FractalExplorer::new(FractalType::Julia { cx, cy }, 0.0, 0.0),
            time: 0.0,
            color_offset: 0.0,
            current_palette: 0,
            palette_blend: 0.0,
            julia_time: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        self.julia_time += delta_time * 0.1;
        let dt = delta_time as f64;

        self.color_offset += delta_time * 0.2;

        self.palette_blend += delta_time * 0.03;
        if self.palette_blend >= 1.0 {
            self.palette_blend = 0.0;
            self.current_palette = (self.current_palette + 1) % PALETTES.len();
        }

        // Slowly animate the Julia parameter along a path
        let t = self.julia_time as f64;
        let cx = -0.7269 + 0.1 * (t * 0.3).sin();
        let cy = 0.1889 + 0.1 * (t * 0.5).cos();
        self.explorer.fractal = FractalType::Julia { cx, cy };

        self.explorer.update(dt);
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let lines = self.render_fractal(area);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "julia"
    }
}

// Shared rendering logic
trait FractalRenderer {
    fn get_explorer(&self) -> &FractalExplorer;
    fn get_color_state(&self) -> (f32, usize, f32);

    fn render_fractal(&self, area: Rect) -> Vec<Line<'_>> {
        let explorer = self.get_explorer();
        let (color_offset, current_palette, palette_blend) = self.get_color_state();

        let width = area.width as usize;
        let height = area.height as usize;

        let (cam_x, cam_y) = explorer.camera.position();
        let base_size = 3.5 / explorer.zoom;
        let aspect = width as f64 / (height as f64 * 2.0);

        let view_width = base_size * aspect;
        let view_height = base_size;

        let x_min = cam_x - view_width / 2.0;
        let y_min = cam_y - view_height / 2.0;

        let max_iter = (80.0 + explorer.zoom.ln().max(0.0) * 30.0).min(800.0) as u32;

        let mut lines = Vec::with_capacity(height);

        let palette1 = &PALETTES[current_palette];
        let palette2 = &PALETTES[(current_palette + 1) % PALETTES.len()];

        for row in 0..height {
            let mut spans = Vec::with_capacity(width);

            for col in 0..width {
                let px = x_min + (col as f64 / width as f64) * view_width;

                let py_top = y_min + (row as f64 * 2.0 / (height as f64 * 2.0)) * view_height;
                let py_bottom = y_min + ((row as f64 * 2.0 + 1.0) / (height as f64 * 2.0)) * view_height;

                let (iter_top, smooth_top) = explorer.iterations_at(px, py_top, max_iter);
                let (iter_bottom, smooth_bottom) = explorer.iterations_at(px, py_bottom, max_iter);

                let color_top = smooth_color(iter_top, smooth_top, max_iter, color_offset, palette1, palette2, palette_blend);
                let color_bottom = smooth_color(iter_bottom, smooth_bottom, max_iter, color_offset, palette1, palette2, palette_blend);

                let style = Style::default().fg(color_top).bg(color_bottom);
                spans.push(Span::styled("▀", style));
            }

            lines.push(Line::from(spans));
        }

        self.add_info_overlay(&mut lines, width, palette1, explorer);

        lines
    }

    fn add_info_overlay<'a>(&self, lines: &mut Vec<Line<'a>>, width: usize, palette: &Palette, explorer: &FractalExplorer) {
        if lines.is_empty() {
            return;
        }

        let zoom_str = if explorer.zoom >= 1e12 {
            format!("{:.1}T", explorer.zoom / 1e12)
        } else if explorer.zoom >= 1e9 {
            format!("{:.1}B", explorer.zoom / 1e9)
        } else if explorer.zoom >= 1e6 {
            format!("{:.1}M", explorer.zoom / 1e6)
        } else if explorer.zoom >= 1e3 {
            format!("{:.1}K", explorer.zoom / 1e3)
        } else {
            format!("{:.0}", explorer.zoom)
        };

        let info = format!(" {} | {} | {}x ", explorer.fractal.name(), palette.name, zoom_str);

        let info_style = Style::default()
            .fg(Color::Rgb(255, 255, 255))
            .bg(Color::Rgb(0, 0, 0));

        let padding = " ".repeat(width.saturating_sub(info.len()));
        let info_line = format!("{}{}", info, padding);

        let mut spans = Vec::new();
        for ch in info_line.chars().take(width) {
            spans.push(Span::styled(ch.to_string(), info_style));
        }
        lines[0] = Line::from(spans);
    }
}

fn smooth_color(
    iter: u32,
    smooth: f64,
    max_iter: u32,
    color_offset: f32,
    palette1: &Palette,
    palette2: &Palette,
    palette_blend: f32,
) -> Color {
    if iter == max_iter {
        Color::Rgb(0, 0, 0)
    } else {
        let t = (smooth * 0.03 + color_offset as f64) as f32;
        let c1 = palette1.sample(t);
        let c2 = palette2.sample(t);
        let blended = GradientColor::lerp(c1, c2, palette_blend);
        blended.to_color()
    }
}

impl FractalRenderer for MandelbrotScene {
    fn get_explorer(&self) -> &FractalExplorer {
        &self.explorer
    }

    fn get_color_state(&self) -> (f32, usize, f32) {
        (self.color_offset, self.current_palette, self.palette_blend)
    }
}

impl FractalRenderer for JuliaScene {
    fn get_explorer(&self) -> &FractalExplorer {
        &self.explorer
    }

    fn get_color_state(&self) -> (f32, usize, f32) {
        (self.color_offset, self.current_palette, self.palette_blend)
    }
}
