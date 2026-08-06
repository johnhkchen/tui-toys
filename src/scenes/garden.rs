use rand::Rng;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;
use crate::utils::easing::{ease_in_out_sine, ease_out_sine};
use crate::utils::math::wave;

struct Flower {
    x: usize,
    y: usize,
    color: Color,
    phase_offset: f32,
    flower_char: &'static str,
    height: usize,
}

struct Petal {
    x: f32,
    y: f32,
    velocity_x: f32,
    velocity_y: f32,
    rotation: f32,
    color: Color,
    char_type: usize,
}

struct Butterfly {
    x: f32,
    y: f32,
    speed: f32,
    flap_phase: f32,
    color: Color,
}

pub struct GardenScene {
    time: f32,
    flowers: Vec<Flower>,
    petals: Vec<Petal>,
    butterflies: Vec<Butterfly>,
    last_petal_spawn: f32,
    wind_gust: f32,
}

impl Scene for GardenScene {
    fn new() -> Self {
        let mut rng = rand::thread_rng();

        // Create flowers at various positions with different heights
        let flowers = vec![
            Flower {
                x: 15,
                y: 8,
                height: 10,
                color: Color::Rgb(255, 100, 150),
                phase_offset: 0.0,
                flower_char: "❀",
            },
            Flower {
                x: 30,
                y: 12,
                height: 12,
                color: Color::Rgb(255, 200, 100),
                phase_offset: 1.0,
                flower_char: "✿",
            },
            Flower {
                x: 45,
                y: 10,
                height: 8,
                color: Color::Rgb(200, 100, 255),
                phase_offset: 2.0,
                flower_char: "❁",
            },
            Flower {
                x: 60,
                y: 9,
                height: 11,
                color: Color::Rgb(255, 150, 150),
                phase_offset: 1.5,
                flower_char: "✾",
            },
            Flower {
                x: 75,
                y: 11,
                height: 9,
                color: Color::Rgb(100, 200, 255),
                phase_offset: 0.5,
                flower_char: "❀",
            },
            Flower {
                x: 90,
                y: 10,
                height: 13,
                color: Color::Rgb(255, 255, 100),
                phase_offset: 2.5,
                flower_char: "✿",
            },
        ];

        // Create butterflies
        let butterflies = vec![
            Butterfly {
                x: 20.0,
                y: 5.0,
                speed: 1.5,
                flap_phase: 0.0,
                color: Color::Rgb(255, 150, 0),
            },
            Butterfly {
                x: 50.0,
                y: 7.0,
                speed: 1.2,
                flap_phase: 1.5,
                color: Color::Rgb(100, 150, 255),
            },
        ];

        Self {
            time: 0.0,
            flowers,
            petals: Vec::new(),
            butterflies,
            last_petal_spawn: 0.0,
            wind_gust: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;

        // Wind gusts - occasional bursts
        let gust_wave = wave(self.time, 0.0, 0.2, 1.0, 0.5);
        self.wind_gust = if gust_wave > 0.8 { 2.0 } else { 0.0 };

        // Update petals with arc motion
        for petal in &mut self.petals {
            // Apply easing to falling motion
            petal.velocity_y += 0.3 * delta_time * 10.0; // Gravity

            // Drift with wind and rotation
            let drift = (self.time * 2.0 + petal.y).sin() * 0.8;
            petal.velocity_x = drift + self.wind_gust * 0.5;

            // Update position
            petal.x += petal.velocity_x * delta_time * 10.0;
            petal.y += petal.velocity_y * delta_time * 10.0;

            // Rotation for fluttering effect
            petal.rotation += delta_time * 5.0;
        }

        // Remove petals that have fallen off screen
        self.petals.retain(|p| p.y < 50.0 && p.x > -5.0 && p.x < 200.0);

        // Spawn new petals occasionally
        if self.time - self.last_petal_spawn > 1.5 {
            let mut rng = rand::thread_rng();
            if let Some(flower) = self.flowers.get(rng.gen_range(0..self.flowers.len())) {
                let sway = wave(
                    flower.x as f32,
                    self.time,
                    0.1,
                    2.0,
                    1.0 + flower.phase_offset,
                );

                self.petals.push(Petal {
                    x: (flower.x as f32 + sway).max(0.0),
                    y: flower.y as f32,
                    velocity_x: rng.gen_range(-0.5..0.5),
                    velocity_y: rng.gen_range(0.3..0.8),
                    rotation: rng.gen_range(0.0..6.28),
                    color: flower.color,
                    char_type: rng.gen_range(0..3),
                });
                self.last_petal_spawn = self.time;
            }
        }

        // Update butterflies with figure-8 motion
        for butterfly in &mut self.butterflies {
            butterfly.flap_phase += delta_time * 6.0;

            // Figure-8 pattern
            let t = self.time * butterfly.speed * 0.5;
            butterfly.x += (t.cos() * 0.5 + 1.0) * delta_time * 15.0;
            butterfly.y += (t * 2.0).sin() * 0.3;

            // Wrap around
            if butterfly.x > 120.0 {
                butterfly.x = 0.0;
            }

            // Keep in sky area
            butterfly.y = butterfly.y.clamp(3.0, 15.0);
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
        "garden"
    }
}

impl GardenScene {
    fn render_scene(&self, area: Rect) -> Vec<Line> {
        let width = area.width as usize;
        let height = area.height as usize;
        let mut lines = Vec::new();

        // Ground level
        let ground_level = height - 5;

        // Create a 2D grid for rendering
        let mut grid: Vec<Vec<Option<(char, Color)>>> = vec![vec![None; width]; height];

        // Sky gradient background
        let sky_top = Color::Rgb(135, 206, 250);    // Light sky blue
        let sky_bottom = Color::Rgb(176, 224, 230); // Powder blue

        // Draw ground with gradient
        for y in ground_level..height {
            for x in 0..width {
                let grass_chars = ['\'', '"', '`', '.', ',', '|', ';'];
                let char_idx = (x + y + (self.time * 5.0) as usize) % grass_chars.len();

                // Ground depth gradient
                let depth_t = (y - ground_level) as f32 / (height - ground_level) as f32;
                let grass_color = if y == ground_level {
                    Color::Rgb(100, 220, 100) // Bright grass
                } else {
                    Color::Rgb(
                        (100.0 - depth_t * 20.0) as u8,
                        (180.0 - depth_t * 30.0) as u8,
                        (80.0 - depth_t * 20.0) as u8,
                    )
                };
                grid[y][x] = Some((grass_chars[char_idx], grass_color));
            }
        }

        // Draw flowers with eased sway
        for flower in &self.flowers {
            // Calculate sway with easing
            let base_sway = wave(
                flower.x as f32,
                self.time,
                0.1,
                1.0,
                1.0 + flower.phase_offset,
            );

            // Normalize sway to 0-1 for easing
            let sway_normalized = (base_sway + 1.0) / 2.0;
            let eased_sway = ease_in_out_sine(sway_normalized);
            let sway_offset = ((eased_sway - 0.5) * 4.0 + self.wind_gust) as i32;

            // Draw stem with curve
            let stem_height = ground_level - flower.y;
            for i in 0..flower.height {
                if flower.y + i >= height {
                    break;
                }

                let stem_y = flower.y + i;
                let progress = i as f32 / flower.height as f32;

                // Stem curves more at the top
                let curve_amount = ease_out_sine(progress);
                let stem_x = (flower.x as i32 + (sway_offset as f32 * curve_amount) as i32) as usize;

                if stem_x < width {
                    // Stem gets thinner at top
                    let stem_char = if progress < 0.3 { '┃' } else { '│' };
                    let stem_color = Color::Rgb(50, 150 + (progress * 50.0) as u8, 50);
                    grid[stem_y][stem_x] = Some((stem_char, stem_color));
                }
            }

            // Draw flower head with sway
            let flower_x = (flower.x as i32 + sway_offset) as usize;
            if flower.y < height && flower_x < width {
                // Center bloom
                grid[flower.y][flower_x] = Some((
                    flower.flower_char.chars().next().unwrap_or('*'),
                    flower.color,
                ));

                // Petals around center
                if flower.y > 0 && flower_x > 0 && flower_x < width - 1 {
                    let petal_char = '▓';
                    let petal_color = flower.color;

                    if flower.y > 0 {
                        grid[flower.y - 1][flower_x] = Some((petal_char, petal_color));
                    }
                    if flower.y < height - 1 {
                        grid[flower.y + 1][flower_x] = Some((petal_char, petal_color));
                    }
                    grid[flower.y][flower_x - 1] = Some((petal_char, petal_color));
                    if flower_x < width - 1 {
                        grid[flower.y][flower_x + 1] = Some((petal_char, petal_color));
                    }
                }

                // Add dewdrop sparkle occasionally
                if (self.time * 3.0 + flower.phase_offset * 2.0).sin() > 0.8 {
                    if flower.y > 0 && flower_x < width - 1 {
                        grid[flower.y - 1][flower_x + 1] = Some(('·', Color::Rgb(200, 230, 255)));
                    }
                }
            }

            // Add leaves
            for i in 1..=2 {
                let leaf_y = flower.y + (flower.height / 3) * i;
                if leaf_y >= height {
                    continue;
                }

                let progress = i as f32 / 3.0;
                let leaf_sway = (sway_offset as f32 * progress) as i32;

                let leaf_x_left = (flower.x as i32 - 1 + leaf_sway / 2) as usize;
                let leaf_x_right = (flower.x as i32 + 1 + leaf_sway / 2) as usize;

                let leaf_color = Color::Rgb(70, 180, 70);
                if leaf_x_left < width {
                    grid[leaf_y][leaf_x_left] = Some(('╲', leaf_color));
                }
                if leaf_x_right < width {
                    grid[leaf_y][leaf_x_right] = Some(('╱', leaf_color));
                }
            }
        }

        // Draw butterflies
        for butterfly in &self.butterflies {
            let bx = butterfly.x as usize;
            let by = butterfly.y as usize;

            if by < height && bx < width - 2 {
                let flap = (butterfly.flap_phase).sin();

                // Butterfly shape
                if bx > 0 && bx < width - 2 {
                    // Left wing
                    grid[by][bx] = Some((if flap > 0.0 { '/' } else { '-' }, butterfly.color));
                    // Body
                    grid[by][bx + 1] = Some(('●', butterfly.color));
                    // Right wing
                    if bx + 2 < width {
                        grid[by][bx + 2] = Some((if flap > 0.0 { '\\' } else { '-' }, butterfly.color));
                    }
                }
            }
        }

        // Draw falling petals with rotation
        for petal in &self.petals {
            let px = petal.x as usize;
            let py = petal.y as usize;

            if py < height && px < width {
                let petal_chars = ['·', '˙', '•'];
                let char_idx = ((petal.rotation + petal.char_type as f32).abs() as usize) % petal_chars.len();
                grid[py][px] = Some((petal_chars[char_idx], petal.color));
            }
        }

        // Convert grid to lines with sky gradient
        for y in 0..height {
            let mut line_spans = Vec::new();

            // Sky gradient for background
            let sky_t = y as f32 / ground_level as f32;
            let sky_color = crate::utils::colors::gradient_color(sky_top, sky_bottom, sky_t.min(1.0));

            for x in 0..width {
                if let Some((ch, color)) = grid[y][x] {
                    line_spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
                } else {
                    // Sky background with occasional clouds
                    let char = if y < ground_level && (x + y * 7 + (self.time * 3.0) as usize) % 150 == 0 {
                        "·"
                    } else {
                        " "
                    };
                    line_spans.push(Span::styled(char, Style::default().bg(sky_color)));
                }
            }
            lines.push(Line::from(line_spans));
        }

        lines
    }
}
