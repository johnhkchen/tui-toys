use clap::{Parser, Subcommand};
use std::io;

mod app;
mod scenes;
mod utils;

use app::App;
use scenes::aurora::AuroraScene;
use scenes::boat::BoatScene;
use scenes::city::CityScene;
use scenes::garden::GardenScene;
use scenes::mandelbrot::{MandelbrotScene, JuliaScene};
use scenes::spinning_text::SpinningTextScene;
use scenes::starfield::StarfieldScene;
use scenes::sundial::SundialScene;
use scenes::themepark::ThemeParkScene;
use scenes::Scene;

#[derive(Parser)]
#[command(name = "tui-toys")]
#[command(about = "Artistic animated terminal scenes", long_about = None)]
struct Cli {
    #[command(subcommand)]
    scene: SceneCommand,
}

#[derive(Subcommand)]
enum SceneCommand {
    /// Display a flowing psychedelic mandala with aurora shimmer
    Aurora,
    /// Display a rocking boat on the ocean
    Boat,
    /// Display a busy city street corner at night
    City,
    /// Display a garden with swaying flowers
    Garden,
    /// Zoom into an animated Julia set fractal
    Julia,
    /// Zoom into the Mandelbrot fractal
    Mandelbrot,
    /// Display spinning 3D text
    SpinningText,
    /// Display a cyberpunk starfield
    Starfield,
    /// Display a sundial with real sun position and shadows
    Sundial,
    /// Display a magical theme park at night
    Themepark,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    // Set up panic hook to ensure terminal is always restored
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        ratatui::restore();
        original_hook(panic_info);
    }));

    // Initialize terminal
    let mut terminal = ratatui::init();
    terminal.clear()?;

    // Run the selected scene
    let result = match cli.scene {
        SceneCommand::Aurora => run_scene(&mut terminal, AuroraScene::new()),
        SceneCommand::Boat => run_scene(&mut terminal, BoatScene::new()),
        SceneCommand::City => run_scene(&mut terminal, CityScene::new()),
        SceneCommand::Garden => run_scene(&mut terminal, GardenScene::new()),
        SceneCommand::Julia => run_scene(&mut terminal, JuliaScene::new()),
        SceneCommand::Mandelbrot => run_scene(&mut terminal, MandelbrotScene::new()),
        SceneCommand::SpinningText => run_scene(&mut terminal, SpinningTextScene::new()),
        SceneCommand::Starfield => run_scene(&mut terminal, StarfieldScene::new()),
        SceneCommand::Sundial => run_scene(&mut terminal, SundialScene::new()),
        SceneCommand::Themepark => run_scene(&mut terminal, ThemeParkScene::new()),
    };

    // Restore terminal
    ratatui::restore();

    result
}

fn run_scene<S: Scene>(terminal: &mut ratatui::DefaultTerminal, scene: S) -> io::Result<()> {
    let mut app = App::new();
    app.run(terminal, scene)
}
