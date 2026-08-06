use rand::Rng;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;

/// A firework particle
struct Firework {
    x: f32,
    y: f32,
    velocity_y: f32,
    color: Color,
    state: FireworkState,
    particles: Vec<FireworkParticle>,
    lifetime: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum FireworkState {
    Rising,
    Exploding,
    Fading,
}

#[derive(Clone)]
struct FireworkParticle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    brightness: f32,
}

/// A guest walking around the park
struct Guest {
    x: f32,
    y: f32,
    direction: i8,
    speed: f32,
    color: Color,
    walk_phase: f32,
}

/// A car on the roller coaster
struct CoasterCar {
    track_position: f32, // 0.0 to 1.0 along the track
    speed: f32,
}

/// Ferris wheel cabin
struct FerrisCabin {
    angle: f32,
    color: Color,
}

pub struct ThemeParkScene {
    time: f32,
    fireworks: Vec<Firework>,
    guests: Vec<Guest>,
    coaster_cars: Vec<CoasterCar>,
    ferris_angle: f32,
    ferris_cabins: Vec<FerrisCabin>,
    last_firework_spawn: f32,
    castle_lights_phase: f32,
    carousel_angle: f32,
}

impl Scene for ThemeParkScene {
    fn new() -> Self {
        let mut rng = rand::thread_rng();

        // Create ferris wheel cabins
        let ferris_cabins: Vec<FerrisCabin> = (0..8)
            .map(|i| FerrisCabin {
                angle: i as f32 * std::f32::consts::PI / 4.0,
                color: match i % 4 {
                    0 => Color::Rgb(255, 100, 100),
                    1 => Color::Rgb(100, 255, 100),
                    2 => Color::Rgb(100, 100, 255),
                    _ => Color::Rgb(255, 255, 100),
                },
            })
            .collect();

        // Create initial coaster cars
        let coaster_cars = vec![
            CoasterCar {
                track_position: 0.0,
                speed: 0.15,
            },
            CoasterCar {
                track_position: 0.33,
                speed: 0.15,
            },
            CoasterCar {
                track_position: 0.66,
                speed: 0.15,
            },
        ];

        // Create initial guests
        let guests: Vec<Guest> = (0..15)
            .map(|i| Guest {
                x: rng.gen_range(10.0..120.0),
                y: rng.gen_range(0.0..3.0),
                direction: if rng.gen_bool(0.5) { 1 } else { -1 },
                speed: rng.gen_range(1.0..2.5),
                color: Color::Rgb(
                    rng.gen_range(150..255),
                    rng.gen_range(100..200),
                    rng.gen_range(100..200),
                ),
                walk_phase: rng.gen_range(0.0..6.28),
            })
            .collect();

        Self {
            time: 0.0,
            fireworks: Vec::new(),
            guests,
            coaster_cars,
            ferris_angle: 0.0,
            ferris_cabins,
            last_firework_spawn: 0.0,
            castle_lights_phase: 0.0,
            carousel_angle: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        self.castle_lights_phase += delta_time * 3.0;
        self.carousel_angle += delta_time * 1.5;
        let mut rng = rand::thread_rng();

        // Rotate ferris wheel
        self.ferris_angle += delta_time * 0.3;

        // Update coaster cars along track
        for car in &mut self.coaster_cars {
            // Speed varies based on track position (faster on drops)
            let track_y = Self::get_coaster_y(car.track_position);
            let next_y = Self::get_coaster_y((car.track_position + 0.01) % 1.0);
            let slope = next_y - track_y;

            // Go faster on downhill, slower on uphill
            let speed_modifier = 1.0 + slope * 2.0;
            car.track_position += car.speed * speed_modifier * delta_time;
            if car.track_position >= 1.0 {
                car.track_position -= 1.0;
            }
        }

        // Update guests
        for guest in &mut self.guests {
            guest.x += guest.direction as f32 * guest.speed * delta_time;
            guest.walk_phase += delta_time * 6.0;

            // Wrap around
            if guest.x < 5.0 {
                guest.x = 5.0;
                guest.direction = 1;
            } else if guest.x > 125.0 {
                guest.x = 125.0;
                guest.direction = -1;
            }

            // Occasionally change direction
            if rng.gen_bool(0.002) {
                guest.direction *= -1;
            }
        }

        // Spawn fireworks
        if self.time - self.last_firework_spawn > 0.8 && self.fireworks.len() < 6 {
            let colors = [
                Color::Rgb(255, 100, 100),
                Color::Rgb(100, 255, 100),
                Color::Rgb(100, 100, 255),
                Color::Rgb(255, 255, 100),
                Color::Rgb(255, 100, 255),
                Color::Rgb(100, 255, 255),
                Color::Rgb(255, 200, 100),
            ];

            self.fireworks.push(Firework {
                x: rng.gen_range(20.0..110.0),
                y: 40.0, // Start from bottom
                velocity_y: rng.gen_range(-15.0..-10.0),
                color: colors[rng.gen_range(0..colors.len())],
                state: FireworkState::Rising,
                particles: Vec::new(),
                lifetime: 0.0,
            });
            self.last_firework_spawn = self.time;
        }

        // Update fireworks
        for firework in &mut self.fireworks {
            firework.lifetime += delta_time;

            match firework.state {
                FireworkState::Rising => {
                    firework.y += firework.velocity_y * delta_time;
                    firework.velocity_y += 5.0 * delta_time; // Gravity slows it

                    // Explode when velocity is near zero or after reaching peak
                    if firework.velocity_y > -2.0 || firework.y < 8.0 {
                        firework.state = FireworkState::Exploding;
                        firework.lifetime = 0.0;

                        // Create explosion particles
                        let particle_count = rng.gen_range(20..35);
                        for _ in 0..particle_count {
                            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                            let speed = rng.gen_range(3.0..8.0);
                            firework.particles.push(FireworkParticle {
                                x: firework.x,
                                y: firework.y,
                                vx: angle.cos() * speed,
                                vy: angle.sin() * speed,
                                brightness: 1.0,
                            });
                        }
                    }
                }
                FireworkState::Exploding => {
                    for particle in &mut firework.particles {
                        particle.x += particle.vx * delta_time;
                        particle.y += particle.vy * delta_time;
                        particle.vy += 3.0 * delta_time; // Gravity
                        particle.brightness -= delta_time * 0.8;
                    }

                    if firework.lifetime > 1.5 {
                        firework.state = FireworkState::Fading;
                    }
                }
                FireworkState::Fading => {
                    for particle in &mut firework.particles {
                        particle.brightness -= delta_time * 2.0;
                    }
                }
            }
        }

        // Remove dead fireworks
        self.fireworks.retain(|f| {
            f.state == FireworkState::Rising
                || f.state == FireworkState::Exploding
                || f.particles.iter().any(|p| p.brightness > 0.0)
        });
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let lines = self.render_scene(area);

        let block = Block::default();
        let paragraph = Paragraph::new(lines).block(block);
        frame.render_widget(paragraph, area);
    }

    fn name(&self) -> &str {
        "themepark"
    }
}

impl ThemeParkScene {
    /// Get Y position on the roller coaster track for a given position (0-1)
    fn get_coaster_y(t: f32) -> f32 {
        // Create a track profile with hills and drops
        let t = t * std::f32::consts::TAU;
        let base = 12.0;
        let hill1 = (t * 2.0).sin() * 4.0;
        let hill2 = (t * 3.0).cos() * 2.0;
        base + hill1 + hill2
    }

    /// Get X position on the roller coaster track
    fn get_coaster_x(t: f32, base_x: usize, width: usize) -> f32 {
        base_x as f32 + t * width as f32
    }

    fn render_scene(&self, area: Rect) -> Vec<Line<'_>> {
        let width = area.width as usize;
        let height = area.height as usize;

        // Night sky gradient
        let sky_top = Color::Rgb(10, 10, 40);
        let sky_bottom = Color::Rgb(30, 20, 60);

        // Create grid
        let mut grid: Vec<Vec<(char, Color, Color)>> =
            vec![vec![(' ', Color::Reset, sky_top); width]; height];

        // Draw sky gradient
        for y in 0..height.saturating_sub(6) {
            let t = y as f32 / (height.saturating_sub(6)) as f32;
            let r = (10.0 + t * 20.0) as u8;
            let g = (10.0 + t * 10.0) as u8;
            let b = (40.0 + t * 20.0) as u8;
            let sky_color = Color::Rgb(r, g, b);
            for x in 0..width {
                grid[y][x].2 = sky_color;
            }
        }

        // Draw stars
        for y in 0..height.saturating_sub(10) {
            for x in 0..width {
                let star_val = ((x * 37 + y * 13) % 127) as f32;
                if star_val < 2.0 {
                    let twinkle = ((self.time * 3.0 + x as f32 * 0.3).sin() + 1.0) / 2.0;
                    let brightness = (180.0 + twinkle * 75.0) as u8;
                    grid[y][x].0 = if star_val < 1.0 { '✦' } else { '·' };
                    grid[y][x].1 = Color::Rgb(brightness, brightness, brightness);
                }
            }
        }

        // Draw the castle (center piece)
        self.draw_castle(&mut grid, width, height);

        // Draw ferris wheel (right side)
        self.draw_ferris_wheel(&mut grid, width, height);

        // Draw roller coaster (left side)
        self.draw_roller_coaster(&mut grid, width, height);

        // Draw carousel (near castle)
        self.draw_carousel(&mut grid, width, height);

        // Draw ground/walkway
        let ground_y = height.saturating_sub(5);
        for y in ground_y..height {
            for x in 0..width {
                let pattern = if y == ground_y {
                    if x % 8 < 4 { '▓' } else { '░' }
                } else {
                    '░'
                };
                let ground_color = if y == ground_y {
                    Color::Rgb(60, 60, 70)
                } else {
                    Color::Rgb(50, 45, 40)
                };
                grid[y][x] = (pattern, Color::Rgb(80, 80, 90), ground_color);
            }
        }

        // Draw string lights across the top
        self.draw_string_lights(&mut grid, width, height);

        // Draw guests
        for guest in &self.guests {
            let gx = guest.x as usize;
            let gy = ground_y.saturating_sub(1) + guest.y as usize;

            if gx < width && gy < height {
                let walk_frame = if guest.walk_phase.sin() > 0.0 { 'ᐅ' } else { 'ᐊ' };
                let ch = if guest.direction > 0 { 'ᐅ' } else { 'ᐊ' };
                grid[gy][gx] = (ch, guest.color, grid[gy][gx].2);
            }
        }

        // Draw fireworks (on top of everything)
        for firework in &self.fireworks {
            match firework.state {
                FireworkState::Rising => {
                    let fx = firework.x as usize;
                    let fy = firework.y as usize;
                    if fx < width && fy < height {
                        grid[fy][fx] = ('│', firework.color, grid[fy][fx].2);
                        if fy + 1 < height {
                            grid[fy + 1][fx] = ('╽', Color::Rgb(255, 200, 100), grid[fy + 1][fx].2);
                        }
                    }
                }
                FireworkState::Exploding | FireworkState::Fading => {
                    for particle in &firework.particles {
                        if particle.brightness <= 0.0 {
                            continue;
                        }
                        let px = particle.x as usize;
                        let py = particle.y as usize;
                        if px < width && py < height {
                            let Color::Rgb(r, g, b) = firework.color else {
                                continue;
                            };
                            let br = particle.brightness;
                            let color = Color::Rgb(
                                (r as f32 * br) as u8,
                                (g as f32 * br) as u8,
                                (b as f32 * br) as u8,
                            );
                            let ch = if br > 0.7 {
                                '✸'
                            } else if br > 0.4 {
                                '✦'
                            } else {
                                '·'
                            };
                            grid[py][px] = (ch, color, grid[py][px].2);
                        }
                    }
                }
            }
        }

        // Convert grid to lines
        let mut lines = Vec::new();
        for y in 0..height {
            let mut spans = Vec::new();
            for x in 0..width {
                let (ch, fg, bg) = grid[y][x];
                let style = Style::default().fg(fg).bg(bg);
                spans.push(Span::styled(ch.to_string(), style));
            }
            lines.push(Line::from(spans));
        }

        lines
    }

    fn draw_castle(&self, grid: &mut [Vec<(char, Color, Color)>], width: usize, height: usize) {
        let castle_x = width / 2 - 10;
        let castle_base_y = height.saturating_sub(6);
        let castle_height = 18;

        let wall_color = Color::Rgb(200, 180, 220);
        let roof_color = Color::Rgb(100, 120, 180);
        let window_color = Color::Rgb(255, 240, 150);

        // Main tower (center)
        let tower_x = castle_x + 8;
        let tower_top = castle_base_y.saturating_sub(castle_height);

        for y in tower_top..castle_base_y {
            for dx in 0..5 {
                let x = tower_x + dx;
                if x >= width || y >= height {
                    continue;
                }

                if y == tower_top {
                    // Spire
                    if dx == 2 {
                        grid[y][x] = ('▲', roof_color, grid[y][x].2);
                    }
                } else if y == tower_top + 1 {
                    if dx == 1 || dx == 3 {
                        grid[y][x] = ('/', roof_color, grid[y][x].2);
                    } else if dx == 2 {
                        // Flag
                        let flag_color = Color::Rgb(255, 100, 100);
                        grid[y][x] = ('⚑', flag_color, grid[y][x].2);
                    }
                } else if y < tower_top + 4 {
                    grid[y][x] = ('█', roof_color, grid[y][x].2);
                } else {
                    // Castle wall
                    if dx == 0 || dx == 4 {
                        grid[y][x] = ('│', wall_color, grid[y][x].2);
                    } else if (y + dx) % 3 == 0 {
                        // Windows with lights
                        let light_phase = (self.castle_lights_phase + dx as f32).sin();
                        let brightness = if light_phase > 0.3 { 255 } else { 180 };
                        grid[y][x] = ('▪', Color::Rgb(brightness, brightness - 20, brightness - 80), grid[y][x].2);
                    } else {
                        grid[y][x] = ('░', wall_color, grid[y][x].2);
                    }
                }
            }
        }

        // Side towers
        for side in [-1i32, 1i32] {
            let side_tower_x = (tower_x as i32 + side * 7) as usize;
            let side_tower_top = castle_base_y.saturating_sub(12);

            for y in side_tower_top..castle_base_y {
                for dx in 0..4 {
                    let x = side_tower_x + dx;
                    if x >= width || y >= height {
                        continue;
                    }

                    if y == side_tower_top {
                        if dx == 1 || dx == 2 {
                            grid[y][x] = ('▲', roof_color, grid[y][x].2);
                        }
                    } else if y < side_tower_top + 3 {
                        grid[y][x] = ('█', roof_color, grid[y][x].2);
                    } else {
                        if dx == 0 || dx == 3 {
                            grid[y][x] = ('│', wall_color, grid[y][x].2);
                        } else {
                            grid[y][x] = ('░', wall_color, grid[y][x].2);
                        }
                    }
                }
            }
        }

        // Castle entrance
        let entrance_y = castle_base_y.saturating_sub(3);
        if entrance_y < height && tower_x + 2 < width {
            grid[entrance_y][tower_x + 1] = ('╔', wall_color, grid[entrance_y][tower_x + 1].2);
            grid[entrance_y][tower_x + 2] = ('═', wall_color, grid[entrance_y][tower_x + 2].2);
            grid[entrance_y][tower_x + 3] = ('╗', wall_color, grid[entrance_y][tower_x + 3].2);
            if entrance_y + 1 < height {
                grid[entrance_y + 1][tower_x + 1] = ('║', wall_color, grid[entrance_y + 1][tower_x + 1].2);
                grid[entrance_y + 1][tower_x + 2] = (' ', Color::Rgb(40, 30, 50), Color::Rgb(40, 30, 50));
                grid[entrance_y + 1][tower_x + 3] = ('║', wall_color, grid[entrance_y + 1][tower_x + 3].2);
            }
        }
    }

    fn draw_ferris_wheel(&self, grid: &mut [Vec<(char, Color, Color)>], width: usize, height: usize) {
        let center_x = width.saturating_sub(20);
        let center_y = height.saturating_sub(14);
        let radius = 7.0;

        // Draw the wheel structure
        let frame_color = Color::Rgb(150, 150, 170);

        // Draw spokes and rim
        for i in 0..32 {
            let angle = i as f32 * std::f32::consts::PI / 16.0 + self.ferris_angle;
            let x = center_x as f32 + angle.cos() * radius;
            let y = center_y as f32 + angle.sin() * radius * 0.6; // Squish for perspective

            let xi = x as usize;
            let yi = y as usize;
            if xi < width && yi < height {
                grid[yi][xi] = ('○', frame_color, grid[yi][xi].2);
            }
        }

        // Draw spokes
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::PI / 4.0 + self.ferris_angle;
            for r in 1..7 {
                let rf = r as f32;
                let x = center_x as f32 + angle.cos() * rf;
                let y = center_y as f32 + angle.sin() * rf * 0.6;

                let xi = x as usize;
                let yi = y as usize;
                if xi < width && yi < height {
                    grid[yi][xi] = ('·', Color::Rgb(100, 100, 120), grid[yi][xi].2);
                }
            }
        }

        // Draw cabins
        for cabin in &self.ferris_cabins {
            let angle = cabin.angle + self.ferris_angle;
            let x = center_x as f32 + angle.cos() * radius;
            let y = center_y as f32 + angle.sin() * radius * 0.6;

            let xi = x as usize;
            let yi = y as usize;
            if xi < width && yi < height {
                grid[yi][xi] = ('◘', cabin.color, grid[yi][xi].2);
            }
        }

        // Center hub
        if center_x < width && center_y < height {
            grid[center_y][center_x] = ('◉', Color::Rgb(200, 200, 220), grid[center_y][center_x].2);
        }

        // Support structure
        let base_y = height.saturating_sub(6);
        for y in center_y..base_y {
            // Left leg
            let left_x = center_x.saturating_sub((y - center_y) / 2);
            if left_x < width && y < height {
                grid[y][left_x] = ('╱', frame_color, grid[y][left_x].2);
            }
            // Right leg
            let right_x = center_x + (y - center_y) / 2;
            if right_x < width && y < height {
                grid[y][right_x] = ('╲', frame_color, grid[y][right_x].2);
            }
        }
    }

    fn draw_roller_coaster(&self, grid: &mut [Vec<(char, Color, Color)>], width: usize, height: usize) {
        let track_start_x = 5;
        let track_width = 35;
        let track_color = Color::Rgb(120, 80, 60);

        // Draw track
        for i in 0..100 {
            let t = i as f32 / 100.0;
            let x = Self::get_coaster_x(t, track_start_x, track_width) as usize;
            let y = Self::get_coaster_y(t) as usize;

            if x < width && y < height {
                // Track rails
                grid[y][x] = ('═', track_color, grid[y][x].2);

                // Support beams at intervals
                if i % 15 == 0 {
                    let base_y = height.saturating_sub(6);
                    for support_y in y..base_y {
                        if support_y < height {
                            grid[support_y][x] = ('│', Color::Rgb(80, 60, 50), grid[support_y][x].2);
                        }
                    }
                }
            }
        }

        // Draw coaster cars
        let car_color = Color::Rgb(200, 50, 50);
        for car in &self.coaster_cars {
            let x = Self::get_coaster_x(car.track_position, track_start_x, track_width) as usize;
            let y = Self::get_coaster_y(car.track_position) as usize;

            if x < width && y > 0 && y < height {
                grid[y - 1][x] = ('▓', car_color, grid[y - 1][x].2);
                if x + 1 < width {
                    grid[y - 1][x + 1] = ('▓', car_color, grid[y - 1][x + 1].2);
                }
            }
        }
    }

    fn draw_carousel(&self, grid: &mut [Vec<(char, Color, Color)>], width: usize, height: usize) {
        let center_x = width / 2 + 15;
        let center_y = height.saturating_sub(8);
        let radius = 4.0;

        // Carousel top (canopy)
        let canopy_color = Color::Rgb(255, 150, 150);
        for dx in -5i32..=5 {
            let x = (center_x as i32 + dx) as usize;
            let y = center_y.saturating_sub(3);
            if x < width && y < height {
                let ch = if dx.abs() <= 1 { '▀' } else { '─' };
                grid[y][x] = (ch, canopy_color, grid[y][x].2);
            }
        }

        // Center pole
        if center_x < width && center_y.saturating_sub(2) < height {
            grid[center_y.saturating_sub(2)][center_x] = ('│', Color::Rgb(200, 180, 100), grid[center_y.saturating_sub(2)][center_x].2);
            grid[center_y.saturating_sub(1)][center_x] = ('│', Color::Rgb(200, 180, 100), grid[center_y.saturating_sub(1)][center_x].2);
        }

        // Carousel horses
        let horse_colors = [
            Color::Rgb(255, 255, 255),
            Color::Rgb(180, 140, 100),
            Color::Rgb(100, 100, 100),
            Color::Rgb(255, 200, 150),
        ];

        for i in 0..4 {
            let angle = i as f32 * std::f32::consts::PI / 2.0 + self.carousel_angle;
            let x = center_x as f32 + angle.cos() * radius;
            let y = center_y as f32 + angle.sin() * 1.5; // Squished for perspective

            let xi = x as usize;
            let yi = y as usize;
            if xi < width && yi < height {
                grid[yi][xi] = ('♞', horse_colors[i], grid[yi][xi].2);
            }
        }

        // Base platform
        for dx in -4i32..=4 {
            let x = (center_x as i32 + dx) as usize;
            if x < width && center_y + 1 < height {
                grid[center_y + 1][x] = ('▄', Color::Rgb(150, 100, 50), grid[center_y + 1][x].2);
            }
        }
    }

    fn draw_string_lights(&self, grid: &mut [Vec<(char, Color, Color)>], width: usize, height: usize) {
        let light_y = height.saturating_sub(20);
        let colors = [
            Color::Rgb(255, 100, 100),
            Color::Rgb(100, 255, 100),
            Color::Rgb(100, 100, 255),
            Color::Rgb(255, 255, 100),
            Color::Rgb(255, 100, 255),
        ];

        for x in 0..width {
            let sag = ((x as f32 * 0.05).sin() * 2.0) as usize;
            let y = light_y + sag;

            if y < height {
                if x % 4 == 0 {
                    let color_idx = (x / 4) % colors.len();
                    let phase = (self.time * 4.0 + x as f32 * 0.5).sin();
                    let brightness = if phase > 0.0 { 1.0 } else { 0.5 };

                    let Color::Rgb(r, g, b) = colors[color_idx] else {
                        continue;
                    };
                    let lit_color = Color::Rgb(
                        (r as f32 * brightness) as u8,
                        (g as f32 * brightness) as u8,
                        (b as f32 * brightness) as u8,
                    );
                    grid[y][x] = ('●', lit_color, grid[y][x].2);
                } else {
                    grid[y][x] = ('─', Color::Rgb(60, 60, 60), grid[y][x].2);
                }
            }
        }
    }
}
