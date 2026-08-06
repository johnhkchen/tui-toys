use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;
use crate::utils::colors::gradient_color;
use crate::utils::easing::ease_in_out_sine;
use crate::utils::math::wave;

pub struct BoatSceneV2 {
    time: f32,
    wind_phase: f32,
}

impl Scene for BoatSceneV2 {
    fn new() -> Self {
        Self {
            time: 0.0,
            wind_phase: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        self.wind_phase += delta_time * 0.5;
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let lines = self.render_scene(area);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "boat_v2"
    }
}

impl BoatSceneV2 {
    fn render_scene(&self, area: Rect) -> Vec<Line> {
        let width = area.width as usize;
        let height = area.height as usize;
        let mut lines = Vec::new();

        // Color palette - more vivid colors
        let sky_top = Color::Rgb(30, 60, 120);        // Deep blue
        let sky_mid = Color::Rgb(80, 140, 200);       // Sky blue
        let sky_bottom = Color::Rgb(150, 190, 230);   // Light blue
        let water_surface = Color::Rgb(60, 130, 180); // Bright water
        let water_deep = Color::Rgb(15, 50, 100);     // Deep water
        let foam_color = Color::Rgb(200, 220, 255);   // White foam
        let sun_color = Color::Rgb(255, 230, 120);    // Warm sun
        let boat_color = Color::Rgb(139, 69, 19);     // Brown boat
        let sail_color = Color::Rgb(240, 240, 240);   // White sail

        // Calculate horizon
        let horizon = (height * 2) / 3;

        // Boat position
        let boat_x = width / 2;
        let boat_base_y = horizon + 5;

        // Calculate waves at boat position using multiple frequencies
        let wave1 = wave(boat_x as f32, self.time, 0.15, 3.0, 1.5);
        let wave2 = wave(boat_x as f32, self.time * 0.7, 0.25, 1.5, 2.0);
        let combined_wave = wave1 + wave2;

        // Boat Y position with easing
        let wave_normalized = (combined_wave + 4.5) / 9.0; // Normalize to 0-1
        let eased = ease_in_out_sine(wave_normalized);
        let boat_y = boat_base_y + ((eased - 0.5) * 6.0) as usize;

        // Calculate boat tilt based on wave slope
        let wave_at_boat = wave(boat_x as f32, self.time, 0.15, 3.0, 1.5);
        let wave_ahead = wave((boat_x + 5) as f32, self.time, 0.15, 3.0, 1.5);
        let slope = (wave_ahead - wave_at_boat) / 5.0;
        let tilt = slope.clamp(-0.3, 0.3);

        // Sun position
        let sun_x = width / 4;
        let sun_y = horizon / 3;

        // Render each line
        for y in 0..height {
            let mut line_spans = Vec::new();

            if y < horizon {
                // === SKY SECTION ===
                // Three-tier gradient for better sky
                let t = y as f32 / horizon as f32;
                let sky_color = if t < 0.5 {
                    gradient_color(sky_top, sky_mid, t * 2.0)
                } else {
                    gradient_color(sky_mid, sky_bottom, (t - 0.5) * 2.0)
                };

                for x in 0..width {
                    // Draw sun
                    let dx = x as f32 - sun_x as f32;
                    let dy = y as f32 - sun_y as f32;
                    let dist_sq = dx * dx + dy * dy;

                    if dist_sq < 9.0 {
                        // Sun core
                        line_spans.push(Span::styled("●", Style::default().fg(sun_color)));
                    } else if dist_sq < 16.0 {
                        // Sun glow
                        line_spans.push(Span::styled("·", Style::default().fg(sun_color)));
                    } else if y == sun_y && x > sun_x && x < sun_x + 12 && (x + y) % 4 == 0 {
                        // Sun rays
                        line_spans.push(Span::styled("·", Style::default().fg(sun_color)));
                    } else {
                        // Sky with subtle pattern
                        let char = if (x + y * 3 + (self.time * 2.0) as usize) % 80 == 0 {
                            "·" // Occasional star/speck
                        } else {
                            " "
                        };
                        line_spans.push(Span::styled(char, Style::default().bg(sky_color)));
                    }
                }
            } else {
                // === WATER SECTION ===
                let water_y = y - horizon;

                for x in 0..width {
                    // Multi-frequency waves for realistic ocean
                    let w1 = wave(x as f32, self.time, 0.1, 1.5, 1.8);
                    let w2 = wave(x as f32 * 1.5, self.time * 0.8, 0.15, 1.0, 2.2);
                    let w3 = wave(x as f32 * 0.7, self.time * 1.2, 0.08, 0.8, 1.5);
                    let combined = w1 + w2 + w3;

                    // Is this a wave crest?
                    let is_crest = combined > 2.0;
                    let is_high_crest = combined > 3.5;

                    // Check if we're in boat area
                    let in_boat = self.is_in_boat(x, y, boat_x, boat_y, tilt);

                    if in_boat {
                        let boat_char = self.get_boat_char(x, y, boat_x, boat_y, tilt);
                        let color = if boat_char == "░" || boat_char == "▒" {
                            sail_color
                        } else {
                            boat_color
                        };
                        line_spans.push(Span::styled(boat_char, Style::default().fg(color)));
                    } else {
                        // Water rendering with depth
                        let depth_t = (water_y as f32 / (height - horizon) as f32).min(1.0);
                        let water_color = gradient_color(water_surface, water_deep, depth_t);

                        // Sun reflection in water
                        let ref_y = sun_y + (y - sun_y);
                        let is_reflection = y > horizon && x > sun_x - 8 && x < sun_x + 8;
                        let reflection_strength = if is_reflection {
                            let dx = (x as f32 - sun_x as f32).abs();
                            let dy = (y as f32 - ref_y as f32).abs();
                            let dist = (dx * dx + dy * dy).sqrt();
                            (8.0 - dist).max(0.0) / 8.0
                        } else {
                            0.0
                        };

                        // Boat wake - disturbed water behind boat
                        let wake_dist = ((x as i32 - boat_x as i32).abs(), (y as i32 - boat_y as i32 - 2).abs());
                        let in_wake = wake_dist.0 < 8 && wake_dist.1 < 4 && x < boat_x;

                        let water_char = if in_wake && (x + y) % 2 == 0 {
                            "~" // Wake pattern
                        } else if reflection_strength > 0.3 && (x + y + (self.time * 3.0) as usize) % 3 == 0 {
                            "≈" // Reflection shimmer
                        } else if is_high_crest {
                            if (x + y) % 2 == 0 { "~" } else { "≈" }
                        } else if is_crest {
                            "≈"
                        } else if (x + water_y + (self.time * 2.0) as usize) % 4 == 0 {
                            "∼"
                        } else {
                            " "
                        };

                        let final_color = if reflection_strength > 0.5 {
                            sun_color
                        } else if reflection_strength > 0.2 {
                            Color::Rgb(180, 170, 140) // Dim reflection
                        } else if is_high_crest {
                            foam_color
                        } else {
                            water_color
                        };

                        line_spans.push(Span::styled(water_char, Style::default().fg(final_color)));
                    }
                }
            }

            lines.push(Line::from(line_spans));
        }

        lines
    }

    fn is_in_boat(&self, x: usize, y: usize, boat_x: usize, boat_y: usize, tilt: f32) -> bool {
        let rel_x = x as i32 - boat_x as i32;
        let rel_y = y as i32 - boat_y as i32;

        // Apply tilt transformation (simplified rotation)
        let tilt_offset = (rel_y as f32 * tilt * 0.5) as i32;
        let adjusted_x = rel_x - tilt_offset;

        // Mast (taller, thinner)
        if adjusted_x.abs() <= 1 && rel_y >= -12 && rel_y < 0 {
            return true;
        }

        // Flag on mast (flutters)
        let flutter = (self.wind_phase + rel_y as f32 * 0.2).sin() * 2.0;
        if rel_y >= -11 && rel_y <= -9 && rel_x > 0 && (rel_x as f32) < 3.0 + flutter {
            return true;
        }

        // Sail (billowing effect)
        let billow = ((self.wind_phase + rel_y as f32 * 0.3).sin() * 0.8) as i32;
        if rel_y >= -8 && rel_y <= -2 && rel_x > 0 && rel_x <= 5 + billow {
            return true;
        }

        // Hull
        if rel_y == 0 && adjusted_x.abs() <= 7 {
            return true;
        }

        // Bottom of hull
        if rel_y == 1 && adjusted_x.abs() <= 5 {
            return true;
        }

        false
    }

    fn get_boat_char(&self, x: usize, y: usize, boat_x: usize, boat_y: usize, tilt: f32) -> &str {
        let rel_x = x as i32 - boat_x as i32;
        let rel_y = y as i32 - boat_y as i32;

        let tilt_offset = (rel_y as f32 * tilt * 0.5) as i32;
        let adjusted_x = rel_x - tilt_offset;

        // Mast
        if adjusted_x.abs() <= 1 && rel_y >= -12 && rel_y < 0 {
            return "│";
        }

        // Flag (flutters)
        let flutter = (self.wind_phase + rel_y as f32 * 0.2).sin() * 2.0;
        if rel_y >= -11 && rel_y <= -9 && rel_x > 0 && (rel_x as f32) < 3.0 + flutter {
            return "▓";
        }

        // Sail (with texture)
        if rel_y >= -8 && rel_y <= -2 && rel_x > 0 {
            // Alternating pattern for sail texture
            return if (x + y) % 2 == 0 { "░" } else { "▒" };
        }

        // Hull edges with tilt
        if rel_y == 0 {
            if adjusted_x == -7 {
                return if tilt > 0.1 { "╱" } else if tilt < -0.1 { "─" } else { "╱" };
            } else if adjusted_x == 7 {
                return if tilt > 0.1 { "─" } else if tilt < -0.1 { "╲" } else { "╲" };
            } else {
                return "─";
            }
        }

        // Hull bottom
        if rel_y == 1 {
            if adjusted_x == -5 {
                return "╲";
            } else if adjusted_x == 5 {
                return "╱";
            } else {
                return "▁";
            }
        }

        "█"
    }
}
