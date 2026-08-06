use rand::Rng;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::scenes::Scene;

/// A window in a building that can be lit or dark
#[derive(Clone)]
struct Window {
    lit: bool,
    color: Color,
    flicker_phase: f32,
}

/// A building with windows
struct Building {
    x: usize,
    width: usize,
    height: usize,
    windows: Vec<Vec<Window>>,
    wall_color: Color,
    roof_style: RoofStyle,
}

#[derive(Clone, Copy)]
enum RoofStyle {
    Flat,
    Pointed,
    Antenna,
}

/// A car driving on the street
struct Car {
    x: f32,
    lane: usize, // 0 = left lane (going right), 1 = right lane (going left)
    speed: f32,
    color: Color,
    car_type: CarType,
}

#[derive(Clone, Copy)]
enum CarType {
    Sedan,
    Truck,
    Taxi,
}

/// A pedestrian walking on the sidewalk
struct Pedestrian {
    x: f32,
    direction: i8, // 1 = right, -1 = left
    speed: f32,
    color: Color,
    walk_phase: f32,
}

/// Traffic light state
#[derive(Clone, Copy, PartialEq)]
enum TrafficLightState {
    Green,
    Yellow,
    Red,
}

struct TrafficLight {
    x: usize,
    state: TrafficLightState,
    timer: f32,
}

/// Street lamp
struct StreetLamp {
    x: usize,
    flicker: f32,
}

pub struct CityScene {
    time: f32,
    buildings: Vec<Building>,
    cars: Vec<Car>,
    pedestrians: Vec<Pedestrian>,
    traffic_lights: Vec<TrafficLight>,
    street_lamps: Vec<StreetLamp>,
    last_car_spawn: f32,
    last_pedestrian_spawn: f32,
}

impl Scene for CityScene {
    fn new() -> Self {
        let mut rng = rand::thread_rng();

        // Create buildings with varying heights and styles
        let building_configs = [
            (2, 12, 14, Color::Rgb(60, 60, 80)),
            (16, 8, 10, Color::Rgb(70, 50, 50)),
            (26, 10, 18, Color::Rgb(50, 60, 70)),
            (38, 6, 8, Color::Rgb(80, 70, 60)),
            (46, 14, 20, Color::Rgb(55, 55, 75)),
            (62, 8, 12, Color::Rgb(65, 55, 55)),
            (72, 12, 16, Color::Rgb(50, 50, 65)),
            (86, 10, 14, Color::Rgb(75, 65, 55)),
            (98, 16, 22, Color::Rgb(45, 55, 70)),
            (116, 6, 9, Color::Rgb(70, 60, 50)),
        ];

        let roof_styles = [RoofStyle::Flat, RoofStyle::Pointed, RoofStyle::Antenna];

        let buildings: Vec<Building> = building_configs
            .iter()
            .enumerate()
            .map(|(i, &(x, width, height, wall_color))| {
                let window_cols = (width - 2) / 3;
                let window_rows = (height - 3) / 2;

                let windows: Vec<Vec<Window>> = (0..window_rows)
                    .map(|_| {
                        (0..window_cols)
                            .map(|_| {
                                let lit = rng.gen_bool(0.6);
                                let color = if lit {
                                    let warmth = rng.gen_range(0..3);
                                    match warmth {
                                        0 => Color::Rgb(255, 240, 180), // Warm yellow
                                        1 => Color::Rgb(200, 220, 255), // Cool blue (TV)
                                        _ => Color::Rgb(255, 200, 150), // Orange
                                    }
                                } else {
                                    Color::Rgb(30, 30, 40)
                                };
                                Window {
                                    lit,
                                    color,
                                    flicker_phase: rng.gen_range(0.0..6.28),
                                }
                            })
                            .collect()
                    })
                    .collect();

                Building {
                    x,
                    width,
                    height,
                    windows,
                    wall_color,
                    roof_style: roof_styles[i % 3],
                }
            })
            .collect();

        // Create initial cars
        let cars = vec![
            Car {
                x: 20.0,
                lane: 0,
                speed: 8.0,
                color: Color::Rgb(200, 50, 50),
                car_type: CarType::Sedan,
            },
            Car {
                x: 80.0,
                lane: 1,
                speed: 6.0,
                color: Color::Rgb(255, 200, 0),
                car_type: CarType::Taxi,
            },
        ];

        // Create initial pedestrians
        let pedestrians = vec![
            Pedestrian {
                x: 30.0,
                direction: 1,
                speed: 2.0,
                color: Color::Rgb(200, 150, 100),
                walk_phase: 0.0,
            },
            Pedestrian {
                x: 70.0,
                direction: -1,
                speed: 1.8,
                color: Color::Rgb(150, 100, 150),
                walk_phase: 1.5,
            },
        ];

        // Traffic lights at intersections
        let traffic_lights = vec![
            TrafficLight {
                x: 35,
                state: TrafficLightState::Green,
                timer: 0.0,
            },
            TrafficLight {
                x: 85,
                state: TrafficLightState::Red,
                timer: 2.5,
            },
        ];

        // Street lamps
        let street_lamps: Vec<StreetLamp> = (0..8)
            .map(|i| StreetLamp {
                x: 10 + i * 15,
                flicker: rng.gen_range(0.0..6.28),
            })
            .collect();

        Self {
            time: 0.0,
            buildings,
            cars,
            pedestrians,
            traffic_lights,
            street_lamps,
            last_car_spawn: 0.0,
            last_pedestrian_spawn: 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        let mut rng = rand::thread_rng();

        // Update window states occasionally
        if rng.gen_bool(0.01) {
            for building in &mut self.buildings {
                for row in &mut building.windows {
                    for window in row {
                        if rng.gen_bool(0.02) {
                            window.lit = !window.lit;
                            if window.lit {
                                let warmth = rng.gen_range(0..3);
                                window.color = match warmth {
                                    0 => Color::Rgb(255, 240, 180),
                                    1 => Color::Rgb(200, 220, 255),
                                    _ => Color::Rgb(255, 200, 150),
                                };
                            }
                        }
                    }
                }
            }
        }

        // Update traffic lights
        for light in &mut self.traffic_lights {
            light.timer += delta_time;
            let cycle_time = match light.state {
                TrafficLightState::Green => 5.0,
                TrafficLightState::Yellow => 1.5,
                TrafficLightState::Red => 5.0,
            };

            if light.timer >= cycle_time {
                light.timer = 0.0;
                light.state = match light.state {
                    TrafficLightState::Green => TrafficLightState::Yellow,
                    TrafficLightState::Yellow => TrafficLightState::Red,
                    TrafficLightState::Red => TrafficLightState::Green,
                };
            }
        }

        // Update cars
        for car in &mut self.cars {
            let direction = if car.lane == 0 { 1.0 } else { -1.0 };

            // Check for red lights
            let mut should_stop = false;
            for light in &self.traffic_lights {
                if light.state == TrafficLightState::Red || light.state == TrafficLightState::Yellow
                {
                    let car_front = if car.lane == 0 {
                        car.x + 4.0
                    } else {
                        car.x
                    };
                    let light_pos = light.x as f32;

                    if car.lane == 0 && car_front >= light_pos - 2.0 && car_front <= light_pos + 1.0
                    {
                        should_stop = true;
                    } else if car.lane == 1
                        && car.x <= light_pos + 5.0
                        && car.x >= light_pos + 2.0
                    {
                        should_stop = true;
                    }
                }
            }

            if !should_stop {
                car.x += direction * car.speed * delta_time;
            }
        }

        // Remove cars that have left the screen
        self.cars.retain(|c| c.x > -10.0 && c.x < 150.0);

        // Spawn new cars
        if self.time - self.last_car_spawn > 3.0 && self.cars.len() < 8 {
            let lane = rng.gen_range(0..2);
            let car_types = [CarType::Sedan, CarType::Truck, CarType::Taxi];
            let car_type = car_types[rng.gen_range(0..3)];

            let color = match car_type {
                CarType::Sedan => Color::Rgb(
                    rng.gen_range(100..255),
                    rng.gen_range(50..150),
                    rng.gen_range(50..150),
                ),
                CarType::Truck => Color::Rgb(80, 80, 100),
                CarType::Taxi => Color::Rgb(255, 200, 0),
            };

            self.cars.push(Car {
                x: if lane == 0 { -5.0 } else { 140.0 },
                lane,
                speed: rng.gen_range(5.0..10.0),
                color,
                car_type,
            });
            self.last_car_spawn = self.time;
        }

        // Update pedestrians
        for ped in &mut self.pedestrians {
            ped.x += ped.direction as f32 * ped.speed * delta_time;
            ped.walk_phase += delta_time * 8.0;
        }

        // Remove pedestrians that have left
        self.pedestrians.retain(|p| p.x > -5.0 && p.x < 140.0);

        // Spawn new pedestrians
        if self.time - self.last_pedestrian_spawn > 2.0 && self.pedestrians.len() < 10 {
            let direction: i8 = if rng.gen_bool(0.5) { 1 } else { -1 };
            self.pedestrians.push(Pedestrian {
                x: if direction == 1 { -2.0 } else { 135.0 },
                direction,
                speed: rng.gen_range(1.5..3.0),
                color: Color::Rgb(
                    rng.gen_range(150..220),
                    rng.gen_range(100..180),
                    rng.gen_range(80..150),
                ),
                walk_phase: rng.gen_range(0.0..6.28),
            });
            self.last_pedestrian_spawn = self.time;
        }

        // Update street lamp flicker
        for lamp in &mut self.street_lamps {
            lamp.flicker += delta_time * 3.0;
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
        "city"
    }
}

impl CityScene {
    fn render_scene(&self, area: Rect) -> Vec<Line> {
        let width = area.width as usize;
        let height = area.height as usize;

        // Night sky color
        let sky_color = Color::Rgb(15, 15, 35);
        let street_color = Color::Rgb(40, 40, 45);
        let sidewalk_color = Color::Rgb(80, 80, 85);

        // Layout: sky -> buildings -> sidewalk -> street -> sidewalk
        let street_y = height - 4;
        let sidewalk_top_y = height - 6;
        let sidewalk_bottom_y = height - 2;
        let building_base_y = sidewalk_top_y - 1;

        // Create grid
        let mut grid: Vec<Vec<(char, Color, Color)>> =
            vec![vec![(' ', Color::Reset, sky_color); width]; height];

        // Draw stars in the sky
        for y in 0..building_base_y.saturating_sub(5) {
            for x in 0..width {
                let star_chance = ((x * 31 + y * 17) % 100) as f32;
                if star_chance < 2.0 {
                    let twinkle = ((self.time * 2.0 + x as f32 * 0.5).sin() + 1.0) / 2.0;
                    let brightness = (150.0 + twinkle * 105.0) as u8;
                    grid[y][x] = ('·', Color::Rgb(brightness, brightness, brightness), sky_color);
                }
            }
        }

        // Draw buildings
        for building in &self.buildings {
            let bx = building.x;
            let by = building_base_y.saturating_sub(building.height);

            // Draw building walls
            for y in by..building_base_y {
                for x in bx..(bx + building.width).min(width) {
                    if x >= width {
                        break;
                    }

                    // Building edges
                    let ch = if x == bx || x == bx + building.width - 1 {
                        '│'
                    } else if y == by {
                        match building.roof_style {
                            RoofStyle::Flat => '─',
                            RoofStyle::Pointed => {
                                let mid = bx + building.width / 2;
                                if x == mid {
                                    '▲'
                                } else if x < mid {
                                    '/'
                                } else {
                                    '\\'
                                }
                            }
                            RoofStyle::Antenna => {
                                let mid = bx + building.width / 2;
                                if x == mid {
                                    '╽'
                                } else {
                                    '─'
                                }
                            }
                        }
                    } else {
                        '░'
                    };

                    grid[y][x] = (ch, building.wall_color, Color::Reset);
                }
            }

            // Draw windows
            let window_start_y = by + 2;
            for (row_idx, window_row) in building.windows.iter().enumerate() {
                let wy = window_start_y + row_idx * 2;
                if wy >= building_base_y || wy >= height {
                    break;
                }

                for (col_idx, window) in window_row.iter().enumerate() {
                    let wx = bx + 2 + col_idx * 3;
                    if wx >= bx + building.width - 1 || wx >= width {
                        break;
                    }

                    if window.lit {
                        // Flickering TV effect
                        let flicker =
                            ((self.time * 5.0 + window.flicker_phase).sin() * 0.3 + 0.7).max(0.5);
                        let Color::Rgb(r, g, b) = window.color else {
                            continue;
                        };
                        let lit_color = Color::Rgb(
                            (r as f32 * flicker) as u8,
                            (g as f32 * flicker) as u8,
                            (b as f32 * flicker) as u8,
                        );
                        grid[wy][wx] = ('█', lit_color, Color::Reset);
                        if wx + 1 < width && wx + 1 < bx + building.width - 1 {
                            grid[wy][wx + 1] = ('█', lit_color, Color::Reset);
                        }
                    } else {
                        grid[wy][wx] = ('▪', Color::Rgb(30, 30, 40), Color::Reset);
                        if wx + 1 < width && wx + 1 < bx + building.width - 1 {
                            grid[wy][wx + 1] = ('▪', Color::Rgb(30, 30, 40), Color::Reset);
                        }
                    }
                }
            }
        }

        // Draw sidewalks
        for x in 0..width {
            // Top sidewalk
            for y in sidewalk_top_y..street_y {
                let pattern = if (x + y) % 4 == 0 { '·' } else { ' ' };
                grid[y][x] = (pattern, Color::Rgb(100, 100, 105), sidewalk_color);
            }
            // Bottom sidewalk
            for y in (street_y + 2)..height.min(sidewalk_bottom_y + 2) {
                let pattern = if (x + y) % 4 == 0 { '·' } else { ' ' };
                grid[y][x] = (pattern, Color::Rgb(100, 100, 105), sidewalk_color);
            }
        }

        // Draw street
        for x in 0..width {
            for y in street_y..(street_y + 2).min(height) {
                // Road markings - dashed center line
                let ch = if y == street_y && (x / 4) % 2 == 0 {
                    '─'
                } else {
                    ' '
                };
                let line_color = if y == street_y {
                    Color::Rgb(180, 180, 50)
                } else {
                    street_color
                };
                grid[y][x] = (ch, line_color, street_color);
            }
        }

        // Draw street lamps
        for lamp in &self.street_lamps {
            let lx = lamp.x;
            if lx >= width {
                continue;
            }

            // Lamp post
            let post_bottom = sidewalk_top_y;
            let post_top = post_bottom.saturating_sub(4);

            for y in post_top..post_bottom {
                if y < height {
                    grid[y][lx] = ('│', Color::Rgb(60, 60, 60), Color::Reset);
                }
            }

            // Lamp head
            if post_top > 0 && lx + 1 < width {
                let flicker = ((self.time * 2.0 + lamp.flicker).sin() * 0.1 + 0.9).max(0.8);
                let brightness = (255.0 * flicker) as u8;
                let lamp_color = Color::Rgb(brightness, brightness, (brightness as f32 * 0.8) as u8);

                grid[post_top][lx] = ('◉', lamp_color, Color::Reset);

                // Light glow on ground
                if post_bottom < height {
                    for dx in 0..3 {
                        let glow_x = lx.saturating_sub(1) + dx;
                        if glow_x < width {
                            let glow_intensity = (1.0 - (dx as f32 - 1.0).abs() * 0.3) * flicker;
                            let glow_brightness = (100.0 * glow_intensity) as u8;
                            let (ch, _, _) = grid[post_bottom][glow_x];
                            grid[post_bottom][glow_x] = (
                                ch,
                                Color::Rgb(glow_brightness + 80, glow_brightness + 80, glow_brightness + 60),
                                sidewalk_color,
                            );
                        }
                    }
                }
            }
        }

        // Draw traffic lights
        for light in &self.traffic_lights {
            let lx = light.x;
            if lx >= width || lx + 2 >= width {
                continue;
            }

            let pole_y = sidewalk_top_y.saturating_sub(5);

            // Draw pole
            for y in pole_y..sidewalk_top_y {
                if y < height {
                    grid[y][lx] = ('│', Color::Rgb(50, 50, 50), Color::Reset);
                }
            }

            // Draw traffic light box
            if pole_y > 0 && pole_y + 3 < height {
                let box_y = pole_y;
                grid[box_y][lx] = ('┌', Color::Rgb(40, 40, 40), Color::Reset);
                if lx + 1 < width {
                    grid[box_y][lx + 1] = ('┐', Color::Rgb(40, 40, 40), Color::Reset);
                }

                // Lights
                let (red, yellow, green) = match light.state {
                    TrafficLightState::Red => (Color::Rgb(255, 50, 50), Color::Rgb(60, 60, 30), Color::Rgb(30, 60, 30)),
                    TrafficLightState::Yellow => (Color::Rgb(100, 40, 40), Color::Rgb(255, 200, 50), Color::Rgb(30, 60, 30)),
                    TrafficLightState::Green => (Color::Rgb(100, 40, 40), Color::Rgb(60, 60, 30), Color::Rgb(50, 255, 50)),
                };

                if box_y + 1 < height {
                    grid[box_y + 1][lx] = ('●', red, Color::Rgb(30, 30, 30));
                }
                if box_y + 2 < height {
                    grid[box_y + 2][lx] = ('●', yellow, Color::Rgb(30, 30, 30));
                }
                if box_y + 3 < height {
                    grid[box_y + 3][lx] = ('●', green, Color::Rgb(30, 30, 30));
                }
            }
        }

        // Draw pedestrians on sidewalk
        for ped in &self.pedestrians {
            let px = ped.x as usize;
            let py = sidewalk_top_y;

            if px >= width || py >= height {
                continue;
            }

            // Walking animation
            let walk_frame = (ped.walk_phase.sin() > 0.0) as usize;
            let ped_char = if walk_frame == 0 { '♂' } else { '♀' };

            grid[py][px] = (ped_char, ped.color, sidewalk_color);
        }

        // Draw cars on street
        for car in &self.cars {
            let cx = car.x as usize;
            let cy = if car.lane == 0 {
                street_y + 1
            } else {
                street_y
            };

            if cy >= height {
                continue;
            }

            match car.car_type {
                CarType::Sedan => {
                    // ▄█▀█▄ style car
                    if cx < width {
                        grid[cy][cx] = ('▄', car.color, street_color);
                    }
                    if cx + 1 < width {
                        grid[cy][cx + 1] = ('█', car.color, street_color);
                    }
                    if cx + 2 < width {
                        grid[cy][cx + 2] = ('▀', Color::Rgb(150, 200, 255), street_color);
                    }
                    if cx + 3 < width {
                        grid[cy][cx + 3] = ('█', car.color, street_color);
                    }
                    if cx + 4 < width {
                        grid[cy][cx + 4] = ('▄', car.color, street_color);
                    }
                }
                CarType::Truck => {
                    // Larger truck shape
                    for i in 0..6 {
                        if cx + i < width {
                            let ch = if i == 0 || i == 5 { '▐' } else { '█' };
                            grid[cy][cx + i] = (ch, car.color, street_color);
                        }
                    }
                }
                CarType::Taxi => {
                    // Yellow taxi with checkered pattern
                    if cx < width {
                        grid[cy][cx] = ('▄', car.color, street_color);
                    }
                    if cx + 1 < width {
                        grid[cy][cx + 1] = ('▓', Color::Rgb(50, 50, 50), street_color);
                    }
                    if cx + 2 < width {
                        grid[cy][cx + 2] = ('█', car.color, street_color);
                    }
                    if cx + 3 < width {
                        grid[cy][cx + 3] = ('▓', Color::Rgb(50, 50, 50), street_color);
                    }
                    if cx + 4 < width {
                        grid[cy][cx + 4] = ('▄', car.color, street_color);
                    }
                }
            }

            // Headlights/taillights
            let light_x = if car.lane == 0 { cx + 4 } else { cx };
            if light_x < width {
                let light_color = if car.lane == 0 {
                    Color::Rgb(255, 255, 200) // Headlights going right
                } else {
                    Color::Rgb(255, 50, 50) // Taillights going left
                };
                grid[cy][light_x] = ('•', light_color, street_color);
            }
        }

        // Convert grid to lines
        let mut lines = Vec::new();
        for y in 0..height {
            let mut spans = Vec::new();
            for x in 0..width {
                let (ch, fg, bg) = grid[y][x];
                let style = if bg == Color::Reset {
                    Style::default().fg(fg)
                } else {
                    Style::default().fg(fg).bg(bg)
                };
                spans.push(Span::styled(ch.to_string(), style));
            }
            lines.push(Line::from(spans));
        }

        lines
    }
}
