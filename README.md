# TUI Toys

Artistic, animated terminal scenes for terminal decoration. Beautiful visuals to brighten up your terminal workspace!

## Features

- 🚢 **Boat** - A peaceful rocking boat on the ocean with animated waves
- 🌸 **Garden** - Swaying flowers with falling petals in a colorful garden
- ⭐ **Starfield** - Cyberpunk-style scrolling starfield with color cycling effects

All scenes run at smooth 30 FPS with full color support.

## Installation

### From Source

\`\`\`bash
git clone <repo-url>
cd tui-toys
cargo build --release
cargo install --path .
\`\`\`

## Usage

Run any scene by using its name as a subcommand:

\`\`\`bash
# Display the rocking boat scene
tui-toys boat

# Display the garden scene
tui-toys garden

# Display the starfield scene
tui-toys starfield
\`\`\`

### Controls

- Press \`q\` or \`Esc\` to quit any scene

### Help

\`\`\`bash
tui-toys --help
\`\`\`

## Requirements

- A terminal with 256-color or true color support (most modern terminals)
- UTF-8 support for Unicode characters
- Recommended: Terminal size of at least 80x24 (larger is better)

## Technical Details

Built with Rust using:
- **ratatui** - TUI framework for beautiful terminal UIs
- **crossterm** - Cross-platform terminal manipulation
- **clap** - Command-line argument parsing

### Scene Details

#### Boat Scene
- Sine wave-based water animation
- Dynamic boat rocking that follows wave physics
- Sky gradient with sun
- Water depth effects

#### Garden Scene
- Multiple flowers with individual swaying animations
- Perlin noise-based natural movement
- Particle system for falling petals
- Layered depth rendering

#### Starfield Scene
- Three-layer parallax scrolling (background, midground, foreground)
- HSV color cycling for cyberpunk effects
- Scanline animations
- Random glitch effects
- Star twinkling

## Future Plans

- [ ] Web terminal support (WASM compilation)
- [ ] Additional scenes (rain, fire, aquarium, etc.)
- [ ] Interactive elements
- [ ] Configuration files for customization
- [ ] Scene transitions

## License

MIT (or your preferred license)
