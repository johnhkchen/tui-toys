# TUI Toys Specification

## Overview

A collection of artistic, animated terminal scenes for terminal decoration. Written in Rust, these scenes provide relaxing, expressive visuals for developers who stare at terminals all day.

## Project Goals

- **High Expressivity**: Beautiful, artistic scenes within terminal constraints
- **Cross-Platform**: Works on macOS, Linux, and modern browsers
- **Performance**: Smooth animations at 30-60 FPS
- **Web-Ready**: Uses crossterm for eventual web terminal deployment
- **Simplicity**: Easy CLI to swap between scenes

## Technical Stack

### Core Libraries

- **`ratatui`** (v0.28+) - High-level TUI framework
  - Canvas widget for pixel-perfect rendering
  - Layout and buffer management
  - Event loop handling

- **`crossterm`** (v0.28+) - Cross-platform terminal manipulation
  - Terminal capabilities detection
  - Color support (256-color and true color)
  - Raw mode and alternate screen
  - WASM-compatible for web terminals

- **`clap`** (v4+) - CLI argument parsing
  - Scene selection by name
  - Configuration options (FPS, color mode)

### Graphics Techniques

#### Character Sets
- **Unicode Blocks**: ▀▄█▌▐░▒▓ (primary for shapes)
- **Box Drawing**: ─│┌┐└┘├┤╱╲ (structures)
- **Braille**: ⠀⠁⠂⠃⠄⠅⠆⠇ (high-res details, stars)
- **Special**: ~≈∼ (water), ✦✧★ (sparkles), 🌸🌺 (optional emoji fallback)

#### Color Support
- **Primary**: 256-color palette (universal support)
- **Enhanced**: True color/24-bit RGB (modern terminals)
- **Fallback**: 16 ANSI colors (maximum compatibility)
- Automatic capability detection via crossterm

## Scenes Specification

### 1. Rocking Boat

**Visual Description:**
An idyllic fishing boat gently rocking on ocean waves under a gradient sky.

**Components:**
- **Sky**: Gradient from day/dusk colors (top to middle)
- **Water**: Animated wave pattern using `~≈∼` and blocks
- **Boat**: Simple vessel constructed from box-drawing and blocks
  - Hull: `╱─╲` style construction
  - Mast: Vertical line with flag/sail
  - Rocking: Angle follows wave slope
- **Celestial**: Sun/moon with optional reflection on water
- **Details**: Birds (optional), clouds, horizon line

**Animation:**
- Wave motion: Sine wave pattern scrolling horizontally
- Boat rocking: Follows wave phase (rotation ±5-10°)
- Sky colors: Optional subtle gradient shift
- Reflection: Mirrors celestial body on water

**Technical Approach:**
```
wave_height(x, t) = amplitude * sin(x * frequency + t * speed)
boat_angle(t) = atan(wave_slope_at_boat_position)
```

**Color Palette:**
- Sky: Blues to orange/pink for sunset
- Water: Deep blue to cyan with white foam
- Boat: Brown/warm tones
- Sun/Moon: Yellow/white

### 2. Garden Flowers

**Visual Description:**
A peaceful garden with swaying flowers, growing stems, and falling petals.

**Components:**
- **Ground**: Grass layer with varied characters (`"'`.|,`)
- **Stems**: Vertical/curved lines growing from ground
- **Flowers**: Clustered characters forming blooms
  - Unicode flowers: ❀ ✿ ❁ ✾
  - Block clusters: ▓▒░ in flower shapes
  - Petals: Individual characters in formation
- **Leaves**: Small curved elements along stems
- **Falling Petals**: Particle system with drift and rotation

**Animation:**
- Stem growth: Gradual extension from ground (one-time or looping)
- Swaying: Perlin noise or sine waves for natural movement
  - Different frequencies per flower
  - Wind gusts (occasional amplitude increase)
- Petal falling: Gravity + horizontal drift
  - Rotation during fall
  - Gentle side-to-side motion
- Blooming: Flowers opening (scale/character transition)

**Technical Approach:**
```
sway_offset(t, flower_id) =
  amplitude * sin(t * base_freq + flower_id * phase_offset) +
  wind_gust(t)

petal_position += velocity * delta_time
velocity.y += gravity * delta_time
velocity.x = drift_noise(t)
```

**Color Palette:**
- Flowers: Pink, red, yellow, purple, white
- Stems/Leaves: Various greens
- Ground: Green to brown gradient
- Petals: Match parent flower, fade during fall

### 3. Starfield

**Visual Description:**
Cyberpunk electronic starfield with scrolling stars, scanlines, and digital effects.

**Components:**
- **Stars**: Multi-layer parallax scrolling
  - Background: Slow, dim, small (braille dots)
  - Midground: Medium speed, medium brightness
  - Foreground: Fast, bright, larger (✦✧★)
- **Scanlines**: Horizontal lines sweeping periodically
- **Color Cycling**: HSV rotation for electronic feel
- **Glitch Effects**:
  - Matrix-style character rain (optional)
  - Random color flashes
  - Digital artifacts

**Animation:**
- Star scrolling: Different speeds per layer (parallax)
- Star twinkling: Random brightness fluctuation
- Color cycling: Continuous HSV hue rotation
  - Affects star colors
  - Background gradient shifts
- Scanlines: Sweep from top to bottom, restart
- Glitch events: Random intervals

**Technical Approach:**
```
star_layers = [
  {speed: 1.0, density: 100, size: 'small'},
  {speed: 2.5, density: 50, size: 'medium'},
  {speed: 5.0, density: 20, size: 'large'}
]

hue(t) = (base_hue + t * cycle_speed) % 360
color = hsv_to_rgb(hue(t), saturation, value)
```

**Color Palette:**
- Primary: Cyan, magenta, electric blue
- Accent: Neon pink, lime green
- Background: Deep purple to black
- Cycling: Full spectrum HSV rotation

## Architecture

### Project Structure

```
tui-toys/
├── src/
│   ├── main.rs              # CLI entry, scene selection
│   ├── app.rs               # Application state, event loop
│   ├── renderer.rs          # Core rendering engine
│   ├── scenes/
│   │   ├── mod.rs           # Scene trait definition
│   │   ├── boat.rs          # Rocking boat scene
│   │   ├── garden.rs        # Garden flowers scene
│   │   └── starfield.rs     # Starfield scene
│   └── utils/
│       ├── colors.rs        # Color utilities, HSV conversion
│       ├── animation.rs     # Animation helpers, easing
│       └── math.rs          # Wave functions, noise, etc.
├── Cargo.toml
├── specification.md
└── README.md
```

### Core Traits

```rust
trait Scene {
    fn new() -> Self;
    fn update(&mut self, delta_time: f32);
    fn render(&self, canvas: &mut Canvas);
    fn name(&self) -> &str;
}
```

### Application Loop

```
1. Parse CLI arguments (scene name, options)
2. Initialize terminal (raw mode, alternate screen)
3. Create selected scene
4. Enter render loop:
   a. Handle input events (q to quit, etc.)
   b. Update scene state (delta_time)
   c. Render scene to buffer
   d. Draw buffer to terminal
   e. Sleep to maintain target FPS
5. Cleanup and restore terminal
```

### Performance Targets

- **FPS**: 30 FPS minimum, 60 FPS target
- **Startup**: < 100ms to first frame
- **CPU**: < 5% on modern systems during idle animation
- **Memory**: < 10MB resident

## CLI Interface

### Usage

```bash
# Run specific scene
tui-toys boat
tui-toys garden
tui-toys starfield

# Options
tui-toys boat --fps 60
tui-toys garden --no-color  # Fallback mode
tui-toys starfield --help
```

### Arguments

- `<scene>`: Required scene name (boat, garden, starfield)
- `--fps <FPS>`: Target frames per second (default: 30)
- `--no-color`: Disable colors for compatibility
- `--help`: Show help information

## Future Enhancements

### Phase 2: Web Terminal
- Compile to WASM
- Integrate with xterm.js or similar
- Deploy on personal portfolio
- Same codebase, dual targets

### Phase 3: Additional Features
- Scene transitions/crossfading
- Configuration files for customization
- More scenes (rain, fire, aquarium, etc.)
- Interactive elements (mouse input)
- Sound effects (optional, terminal bell-based)
- Scene randomization/shuffle mode

### Phase 4: Community
- Plugin system for custom scenes
- Share scene configurations
- Gallery of community creations

## Development Phases

### Phase 1: MVP (Current)
- [ ] Project setup (Cargo, dependencies)
- [ ] Core rendering engine with ratatui
- [ ] Basic scene trait and framework
- [ ] Implement rocking boat scene
- [ ] Implement garden flowers scene
- [ ] Implement starfield scene
- [ ] CLI interface with clap
- [ ] Basic README and documentation

### Phase 2: Polish
- [ ] Performance optimization
- [ ] Color mode detection and fallbacks
- [ ] Comprehensive testing
- [ ] Error handling and graceful degradation
- [ ] User documentation

### Phase 3: Web Deployment
- [ ] WASM compilation setup
- [ ] Web terminal integration
- [ ] Portfolio website deployment
- [ ] Cross-platform testing

## Technical Constraints

### Terminal Compatibility
- **Minimum**: 80x24 character display
- **Recommended**: 120x30 or larger
- **Color**: 256-color support recommended
- **Unicode**: UTF-8 support required

### Browser Compatibility (Future)
- Modern browsers with WASM support
- xterm.js or equivalent terminal emulator
- WebGL for potential future enhancements

## References

- Ratatui Documentation: https://ratatui.rs/
- Crossterm Documentation: https://docs.rs/crossterm/
- Unicode Character Sets: https://www.unicode.org/charts/
- ANSI Color Codes: https://en.wikipedia.org/wiki/ANSI_escape_code
