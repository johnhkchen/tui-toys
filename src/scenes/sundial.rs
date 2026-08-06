use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;
use crate::utils::colors::gradient_color;
use crate::utils::solar::{calculate_shadow, calculate_sun_position, SunPosition};

/// Time warp: 10 real seconds = 1 simulated hour
/// This means 360x speed (3600 seconds / 10 seconds)
const TIME_WARP: f32 = 360.0;

/// Starting hour of day (6 AM)
const START_HOUR: f32 = 6.0;

/// Latitude for sun calculations (San Francisco ~37.7°N)
const LATITUDE: f32 = 37.7;

/// Day of year (around summer solstice for nice long days)
const DAY_OF_YEAR: u32 = 172;

/// Height of gnomon in character units
const GNOMON_HEIGHT: f32 = 8.0;

pub struct SundialScene {
    time: f32,
    hour_of_day: f32,
}

impl Scene for SundialScene {
    fn new() -> Self {
        Self {
            time: 0.0,
            hour_of_day: START_HOUR,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;

        // Advance simulated time: 10 real seconds = 1 hour
        self.hour_of_day += delta_time * TIME_WARP / 3600.0;

        // Wrap around at 24 hours
        if self.hour_of_day >= 24.0 {
            self.hour_of_day -= 24.0;
        }
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let lines = self.render_scene(area);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "sundial"
    }
}

impl SundialScene {
    fn render_scene(&self, area: Rect) -> Vec<Line> {
        let width = area.width as usize;
        let height = area.height as usize;

        // Calculate sun position
        let sun = calculate_sun_position(self.hour_of_day, DAY_OF_YEAR, LATITUDE);

        // Create grid for compositing
        let mut grid: Vec<Vec<Option<(char, Color)>>> = vec![vec![None; width]; height];

        // Calculate colors based on time of day
        let (sky_color, ground_color, _ambient) = self.time_of_day_colors(&sun);

        // Fill background
        for y in 0..height {
            for x in 0..width {
                let is_ground = y > height / 2;
                let bg = if is_ground { ground_color } else { sky_color };
                grid[y][x] = Some((' ', bg));
            }
        }

        // Gnomon position (center of screen, on ground)
        let gnomon_x = width as f32 / 2.0;
        let gnomon_y = (height as f32 * 0.6) as usize;

        // Render shadow first (so gnomon draws over it)
        if let Some((shadow_dir, shadow_len)) = calculate_shadow(&sun, GNOMON_HEIGHT) {
            self.render_shadow(&mut grid, gnomon_x, gnomon_y, shadow_dir, shadow_len, &sun);
        }

        // Render gnomon
        self.render_gnomon(&mut grid, gnomon_x as usize, gnomon_y);

        // Render dial face / hour markers
        self.render_dial_face(&mut grid, gnomon_x as usize, gnomon_y, width, height);

        // Render sun indicator in sky
        self.render_sun(&mut grid, &sun, width, height);

        // Render time display
        self.render_time_display(&mut grid, width);

        // Convert grid to Lines
        self.grid_to_lines(&grid, width, height, sky_color, ground_color)
    }

    fn time_of_day_colors(&self, sun: &SunPosition) -> (Color, Color, f32) {
        let alt = sun.altitude;

        if alt <= 0.0 {
            // Night
            (
                Color::Rgb(10, 15, 30),   // Dark blue sky
                Color::Rgb(20, 25, 35),   // Dark ground
                0.1,
            )
        } else if alt < 10.0 {
            // Golden hour / twilight
            let t = alt / 10.0;
            (
                gradient_color(Color::Rgb(40, 30, 50), Color::Rgb(255, 150, 80), t),
                gradient_color(Color::Rgb(30, 25, 35), Color::Rgb(80, 70, 50), t),
                0.3 + t * 0.4,
            )
        } else if alt < 30.0 {
            // Morning/evening
            let t = (alt - 10.0) / 20.0;
            (
                gradient_color(Color::Rgb(255, 150, 80), Color::Rgb(135, 180, 220), t),
                gradient_color(Color::Rgb(80, 70, 50), Color::Rgb(100, 90, 70), t),
                0.7 + t * 0.2,
            )
        } else {
            // Full daylight
            (
                Color::Rgb(135, 180, 220), // Light blue sky
                Color::Rgb(100, 90, 70),   // Tan ground
                1.0,
            )
        }
    }

    fn render_shadow(
        &self,
        grid: &mut Vec<Vec<Option<(char, Color)>>>,
        gnomon_x: f32,
        gnomon_y: usize,
        shadow_dir: f32,
        shadow_len: f32,
        sun: &SunPosition,
    ) {
        let height = grid.len();
        let width = grid[0].len();

        // Shadow base colors (blue-gray ambient shadow)
        let shadow_core = Color::Rgb(30, 35, 50);
        let shadow_mid = Color::Rgb(50, 55, 65);
        let shadow_edge = Color::Rgb(70, 75, 80);

        // Warm tint during golden hour
        let warmth = if sun.altitude < 15.0 && sun.altitude > 0.0 {
            1.0 - (sun.altitude / 15.0)
        } else {
            0.0
        };

        let shadow_core = if warmth > 0.0 {
            gradient_color(shadow_core, Color::Rgb(60, 45, 40), warmth)
        } else {
            shadow_core
        };

        // Walk along shadow ray from gnomon base
        let max_dist = shadow_len.min(40.0) as i32;

        for dist in 1..=max_dist {
            let t = dist as f32 / shadow_len; // 0→1 along shadow

            // Position along shadow ray
            // Note: terminal cells are ~2:1 aspect ratio, so scale Y by 0.5
            let sx = gnomon_x + shadow_dir.cos() * dist as f32;
            let sy = gnomon_y as f32 + shadow_dir.sin() * dist as f32 * 0.5;

            // Core intensity fades with distance
            let core_intensity = 1.0 - t * 0.6;

            // Penumbra width grows with distance
            let penumbra_width = (1.0 + t * 3.0) as i32;

            // Draw cross-section perpendicular to shadow direction
            let perp = shadow_dir + std::f32::consts::FRAC_PI_2;

            for offset in -penumbra_width..=penumbra_width {
                let falloff = 1.0 - (offset.abs() as f32 / (penumbra_width as f32 + 0.1));
                let intensity = core_intensity * falloff;

                let px = (sx + perp.cos() * offset as f32) as i32;
                let py = (sy + perp.sin() * offset as f32 * 0.5) as i32;

                if px >= 0 && px < width as i32 && py >= 0 && py < height as i32 {
                    let px = px as usize;
                    let py = py as usize;

                    // Only draw on ground (below gnomon)
                    if py >= gnomon_y {
                        let (ch, color) = self.shadow_char_and_color(
                            intensity,
                            shadow_core,
                            shadow_mid,
                            shadow_edge,
                        );
                        grid[py][px] = Some((ch, color));
                    }
                }
            }
        }
    }

    fn shadow_char_and_color(
        &self,
        intensity: f32,
        core: Color,
        mid: Color,
        edge: Color,
    ) -> (char, Color) {
        if intensity > 0.8 {
            ('█', core)
        } else if intensity > 0.6 {
            ('▓', gradient_color(core, mid, (0.8 - intensity) / 0.2))
        } else if intensity > 0.4 {
            ('▒', mid)
        } else if intensity > 0.2 {
            ('░', gradient_color(mid, edge, (0.4 - intensity) / 0.2))
        } else if intensity > 0.1 {
            ('·', edge)
        } else {
            (' ', edge)
        }
    }

    fn render_gnomon(
        &self,
        grid: &mut Vec<Vec<Option<(char, Color)>>>,
        gnomon_x: usize,
        gnomon_y: usize,
    ) {
        let gnomon_color = Color::Rgb(80, 60, 40); // Bronze/brass color
        let gnomon_highlight = Color::Rgb(140, 110, 70);

        // Draw vertical gnomon
        for i in 0..GNOMON_HEIGHT as usize {
            let y = gnomon_y.saturating_sub(i);
            if y < grid.len() && gnomon_x < grid[0].len() {
                let ch = if i == GNOMON_HEIGHT as usize - 1 {
                    '▲' // Pointed top
                } else {
                    '│'
                };
                let color = if i == 0 { gnomon_color } else { gnomon_highlight };
                grid[y][gnomon_x] = Some((ch, color));
            }
        }

        // Base of gnomon
        if gnomon_y < grid.len() {
            if gnomon_x > 0 {
                grid[gnomon_y][gnomon_x - 1] = Some(('─', gnomon_color));
            }
            if gnomon_x + 1 < grid[0].len() {
                grid[gnomon_y][gnomon_x + 1] = Some(('─', gnomon_color));
            }
        }
    }

    fn render_dial_face(
        &self,
        grid: &mut Vec<Vec<Option<(char, Color)>>>,
        center_x: usize,
        center_y: usize,
        width: usize,
        height: usize,
    ) {
        let marker_color = Color::Rgb(120, 100, 80);

        // Hour markers around the dial (simplified)
        let radius = 15.0;
        let hour_labels = [
            (6, "VI"),
            (7, "VII"),
            (8, "VIII"),
            (9, "IX"),
            (10, "X"),
            (11, "XI"),
            (12, "XII"),
            (13, "I"),
            (14, "II"),
            (15, "III"),
            (16, "IV"),
            (17, "V"),
            (18, "VI"),
        ];

        for (hour, label) in hour_labels.iter() {
            // Calculate position based on hour angle
            // Hour angle: 15° per hour, with 12:00 at north (0°)
            let hour_angle = ((*hour as f32 - 12.0) * 15.0 + 180.0) * std::f32::consts::PI / 180.0;

            let mx = center_x as f32 + hour_angle.sin() * radius;
            let my = center_y as f32 + hour_angle.cos() * radius * 0.5; // Aspect ratio

            let mx = mx as usize;
            let my = my as usize;

            if my < height && mx + label.len() < width {
                for (i, ch) in label.chars().enumerate() {
                    if mx + i < width {
                        grid[my][mx + i] = Some((ch, marker_color));
                    }
                }
            }
        }
    }

    fn render_sun(
        &self,
        grid: &mut Vec<Vec<Option<(char, Color)>>>,
        sun: &SunPosition,
        width: usize,
        height: usize,
    ) {
        if sun.altitude <= 0.0 {
            return; // Sun below horizon
        }

        // Map sun azimuth/altitude to screen position
        // Azimuth: 0=N, 90=E, 180=S, 270=W → map to screen X
        // We'll show a hemisphere view: E on left, S in middle, W on right
        let az_normalized = (sun.azimuth - 90.0) / 180.0; // 0 at east, 1 at west
        let sun_x = (az_normalized * width as f32).clamp(2.0, width as f32 - 3.0) as usize;

        // Altitude: 0 at horizon → halfway up screen, 90 → top
        let ground_line = height / 2;
        let alt_normalized = sun.altitude / 90.0;
        let sun_y = (ground_line as f32 * (1.0 - alt_normalized)).max(1.0) as usize;

        // Sun color based on altitude
        let sun_color = if sun.altitude < 15.0 {
            let t = sun.altitude / 15.0;
            gradient_color(Color::Rgb(255, 100, 50), Color::Rgb(255, 220, 100), t)
        } else {
            Color::Rgb(255, 230, 120)
        };

        // Draw sun with glow
        if sun_y < height && sun_x < width {
            grid[sun_y][sun_x] = Some(('☀', sun_color));

            // Glow around sun
            let glow_color = gradient_color(sun_color, Color::Rgb(255, 255, 200), 0.5);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)].iter() {
                let gx = (sun_x as i32 + dx) as usize;
                let gy = (sun_y as i32 + dy) as usize;
                if gy < height && gx < width && gy < ground_line {
                    grid[gy][gx] = Some(('·', glow_color));
                }
            }
        }
    }

    fn render_time_display(&self, grid: &mut Vec<Vec<Option<(char, Color)>>>, width: usize) {
        let hour = self.hour_of_day as u32;
        let minute = ((self.hour_of_day - hour as f32) * 60.0) as u32;

        let time_str = format!("{:02}:{:02}", hour, minute);
        let text_color = Color::Rgb(200, 200, 180);

        let start_x = width.saturating_sub(time_str.len() + 2);
        for (i, ch) in time_str.chars().enumerate() {
            if start_x + i < width {
                grid[1][start_x + i] = Some((ch, text_color));
            }
        }
    }

    fn grid_to_lines(
        &self,
        grid: &Vec<Vec<Option<(char, Color)>>>,
        width: usize,
        height: usize,
        sky_color: Color,
        ground_color: Color,
    ) -> Vec<Line> {
        let mut lines = Vec::new();

        for y in 0..height {
            let mut spans = Vec::new();
            let is_ground = y > height / 2;
            let default_bg = if is_ground { ground_color } else { sky_color };

            for x in 0..width {
                let (ch, color) = grid[y][x].unwrap_or((' ', default_bg));
                spans.push(Span::styled(
                    ch.to_string(),
                    Style::default().fg(color),
                ));
            }

            lines.push(Line::from(spans));
        }

        lines
    }
}
