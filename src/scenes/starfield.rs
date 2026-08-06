use rand::Rng;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;
use crate::utils::colors::hsv_to_color;
use crate::utils::easing::ease_in_quad;

struct Star {
    x: f32,
    y: usize,
    speed: f32,
    brightness: f32,
    size: StarSize,
    color_offset: f32,
}

#[derive(Clone, Copy)]
enum StarSize {
    Small,
    Medium,
    Large,
}

struct Comet {
    x: f32,
    y: f32,
    speed: f32,
    tail_length: usize,
    brightness: f32,
}

struct NebulaCloud {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    color_base: f32,
    density: f32,
}

pub struct StarfieldScene {
    time: f32,
    stars: Vec<Star>,
    comets: Vec<Comet>,
    nebula_clouds: Vec<NebulaCloud>,
    scanline_y: f32,
    glitch_timer: f32,
    next_glitch: f32,
    pulse_phase: f32,
}

impl Scene for StarfieldScene {
    fn new() -> Self {
        let mut rng = rand::thread_rng();
        let mut stars = Vec::new();

        // Create stars in different layers with varied colors
        // Background layer (slow, small, dim)
        for _ in 0..120 {
            stars.push(Star {
                x: rng.gen_range(0.0..200.0),
                y: rng.gen_range(0..50),
                speed: rng.gen_range(0.3..1.0),
                brightness: rng.gen_range(0.3..0.5),
                size: StarSize::Small,
                color_offset: rng.gen_range(0.0..360.0),
            });
        }

        // Midground layer (medium speed, varied size)
        for _ in 0..60 {
            stars.push(Star {
                x: rng.gen_range(0.0..200.0),
                y: rng.gen_range(0..50),
                speed: rng.gen_range(2.0..4.0),
                brightness: rng.gen_range(0.6..0.8),
                size: StarSize::Medium,
                color_offset: rng.gen_range(0.0..360.0),
            });
        }

        // Foreground layer (fast, bright, large)
        for _ in 0..30 {
            stars.push(Star {
                x: rng.gen_range(0.0..200.0),
                y: rng.gen_range(0..50),
                speed: rng.gen_range(5.0..9.0),
                brightness: rng.gen_range(0.8..1.0),
                size: StarSize::Large,
                color_offset: rng.gen_range(0.0..360.0),
            });
        }

        // Create nebula clouds
        let nebula_clouds = vec![
            NebulaCloud {
                x: 10,
                y: 5,
                width: 20,
                height: 10,
                color_base: 280.0, // Purple
                density: 0.3,
            },
            NebulaCloud {
                x: 60,
                y: 15,
                width: 25,
                height: 12,
                color_base: 200.0, // Cyan
                density: 0.25,
            },
        ];

        // Create initial comets
        let comets = vec![
            Comet {
                x: rng.gen_range(0.0..50.0),
                y: rng.gen_range(5.0..20.0),
                speed: 12.0,
                tail_length: 8,
                brightness: 1.0,
            },
        ];

        Self {
            time: 0.0,
            stars,
            comets,
            nebula_clouds,
            scanline_y: 0.0,
            glitch_timer: 0.0,
            next_glitch: 4.0,
            pulse_phase: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        self.glitch_timer += delta_time;
        self.pulse_phase += delta_time * 2.0;

        // Update stars (parallax scrolling with easing)
        let mut rng = rand::thread_rng();
        for star in &mut self.stars {
            // Apply easing to speed for acceleration effect
            let speed_mult = 1.0 + ease_in_quad((self.time * 0.1) % 1.0) * 0.5;
            star.x -= star.speed * delta_time * 10.0 * speed_mult;

            // Wrap around when star goes off screen
            if star.x < 0.0 {
                star.x = 200.0;
                star.y = rng.gen_range(0..50);
            }

            // Twinkle effect with sine wave
            let twinkle = (self.time * 3.0 + star.color_offset).sin() * 0.1;
            star.brightness = (star.brightness + twinkle).clamp(0.2, 1.0);
        }

        // Update comets
        for comet in &mut self.comets {
            comet.x += comet.speed * delta_time * 10.0;
            comet.y += comet.speed * delta_time * 3.0; // Diagonal movement

            // Fade out as it moves
            comet.brightness -= delta_time * 0.3;
        }

        // Remove faded comets and spawn new ones occasionally
        self.comets.retain(|c| c.brightness > 0.0 && c.x < 200.0);

        if rng.gen_bool(delta_time as f64 * 0.2) && self.comets.len() < 3 {
            self.comets.push(Comet {
                x: rng.gen_range(0.0..50.0),
                y: rng.gen_range(5.0..25.0),
                speed: rng.gen_range(10.0..15.0),
                tail_length: rng.gen_range(6..12),
                brightness: 1.0,
            });
        }

        // Update scanline
        self.scanline_y += delta_time * 20.0;
        if self.scanline_y > 50.0 {
            self.scanline_y = 0.0;
        }

        // Reset glitch timer
        if self.glitch_timer > self.next_glitch {
            self.glitch_timer = 0.0;
            self.next_glitch = rng.gen_range(3.0..6.0);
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
        "starfield"
    }
}

impl StarfieldScene {
    fn render_scene(&self, area: Rect) -> Vec<Line> {
        let width = area.width as usize;
        let height = area.height as usize;
        let mut lines = Vec::new();

        // Create a 2D grid for rendering
        let mut grid: Vec<Vec<Option<(String, Color)>>> = vec![vec![None; width]; height];

        // Calculate current hue for color cycling
        let hue = (self.time * 40.0) % 360.0;
        let pulse = (self.pulse_phase).sin() * 0.5 + 0.5;

        // Draw nebula clouds first (background)
        for nebula in &self.nebula_clouds {
            for dy in 0..nebula.height {
                for dx in 0..nebula.width {
                    let x = nebula.x + dx;
                    let y = nebula.y + dy;

                    if x >= width || y >= height {
                        continue;
                    }

                    // Create nebula effect with distance from center
                    let center_x = nebula.width as f32 / 2.0;
                    let center_y = nebula.height as f32 / 2.0;
                    let dist = ((dx as f32 - center_x).powi(2) + (dy as f32 - center_y).powi(2)).sqrt();
                    let max_dist = (center_x.powi(2) + center_y.powi(2)).sqrt();

                    let density_at_point = (1.0 - (dist / max_dist)) * nebula.density;

                    if density_at_point > 0.1 {
                        let nebula_hue = (nebula.color_base + self.time * 10.0) % 360.0;
                        let nebula_color = hsv_to_color(nebula_hue, 0.6, density_at_point);

                        let nebula_chars = [' ', '·', '▫', '▪'];
                        let char_idx = (density_at_point * nebula_chars.len() as f32) as usize;
                        let char_idx = char_idx.min(nebula_chars.len() - 1);

                        if grid[y][x].is_none() {
                            grid[y][x] = Some((nebula_chars[char_idx].to_string(), nebula_color));
                        }
                    }
                }
            }
        }

        // Draw stars
        for star in &self.stars {
            let x = star.x as usize;
            let y = star.y;

            if x < width && y < height {
                // Calculate star color based on hue cycling and individual offset
                let star_hue = (hue + star.color_offset + (x as f32 * 3.0)) % 360.0;
                let brightness_mod = star.brightness * (0.7 + pulse * 0.3);
                let star_color = hsv_to_color(star_hue, 0.8, brightness_mod);

                let (char_str, color) = match star.size {
                    StarSize::Small => ("·".to_string(), star_color),
                    StarSize::Medium => ("✦".to_string(), star_color),
                    StarSize::Large => ("★".to_string(), star_color),
                };

                grid[y][x] = Some((char_str, color));
            }
        }

        // Draw comets with trails
        for comet in &self.comets {
            let cx = comet.x as usize;
            let cy = comet.y as usize;

            // Draw comet trail
            for i in 0..comet.tail_length {
                let tail_x = cx as i32 - i as i32 * 2;
                let tail_y = cy as i32 - i as i32;

                if tail_x >= 0 && tail_x < width as i32 && tail_y >= 0 && tail_y < height as i32 {
                    let tail_brightness = comet.brightness * (1.0 - (i as f32 / comet.tail_length as f32));
                    let tail_hue = (hue + 60.0) % 360.0;
                    let tail_color = hsv_to_color(tail_hue, 0.9, tail_brightness);

                    let tail_chars = ['·', '∙', '-', '─'];
                    let char_idx = ((comet.tail_length - i) as f32 / comet.tail_length as f32 * tail_chars.len() as f32) as usize;
                    let char_idx = char_idx.min(tail_chars.len() - 1);

                    grid[tail_y as usize][tail_x as usize] = Some((tail_chars[char_idx].to_string(), tail_color));
                }
            }

            // Draw comet head
            if cx < width && cy < height {
                let comet_color = hsv_to_color((hue + 40.0) % 360.0, 1.0, comet.brightness);
                grid[cy][cx] = Some(("●".to_string(), comet_color));
            }
        }

        // Add scanline effect
        let scanline = self.scanline_y as usize;
        if scanline < height {
            for x in 0..width {
                if x % 3 == 0 {
                    let scanline_hue = (hue + 180.0) % 360.0;
                    let scanline_color = hsv_to_color(scanline_hue, 0.4, 0.3);
                    if grid[scanline][x].is_none() {
                        grid[scanline][x] = Some(("─".to_string(), scanline_color));
                    }
                }
            }
        }

        // Add glitch effect occasionally
        let mut rng = rand::thread_rng();
        let is_glitching = self.glitch_timer < 0.15;
        if is_glitching {
            for _ in 0..8 {
                let gx = rng.gen_range(0..width);
                let gy = rng.gen_range(0..height);
                let glitch_hue = rng.gen_range(0.0..360.0);
                let glitch_color = hsv_to_color(glitch_hue, 1.0, 1.0);
                let glitch_chars = ['█', '▓', '▒', '░', '▀', '▄', '▌', '▐'];
                let glitch_char = glitch_chars[rng.gen_range(0..glitch_chars.len())];
                grid[gy][gx] = Some((glitch_char.to_string(), glitch_color));
            }
        }

        // Convert grid to lines
        for y in 0..height {
            let mut line_spans = Vec::new();
            for x in 0..width {
                if let Some((ch, color)) = &grid[y][x] {
                    line_spans.push(Span::styled(ch.clone(), Style::default().fg(*color)));
                } else {
                    // Background gradient (deep space)
                    let bg_hue = (hue + 240.0) % 360.0;
                    let t = y as f32 / height as f32;
                    let bg_value = 0.02 + t * 0.08;
                    let bg_color = hsv_to_color(bg_hue, 0.4, bg_value);
                    line_spans.push(Span::styled(" ", Style::default().bg(bg_color)));
                }
            }
            lines.push(Line::from(line_spans));
        }

        lines
    }
}
