use ratatui::Frame;

pub mod aurora;
pub mod boat;
pub mod boat_v2;
pub mod city;
pub mod garden;
pub mod mandelbrot;
pub mod spinning_text;
pub mod starfield;
pub mod sundial;
pub mod themepark;

// Re-export for easier testing
pub use aurora::AuroraScene;
pub use boat::BoatScene;
pub use boat_v2::BoatSceneV2;
pub use city::CityScene;
pub use garden::GardenScene;
pub use mandelbrot::MandelbrotScene;
pub use mandelbrot::JuliaScene;
pub use spinning_text::SpinningTextScene;
pub use starfield::StarfieldScene;
pub use sundial::SundialScene;
pub use themepark::ThemeParkScene;

/// Trait for all animated scenes
pub trait Scene {
    /// Create a new instance of the scene
    fn new() -> Self where Self: Sized;

    /// Update the scene state based on elapsed time
    fn update(&mut self, delta_time: f32);

    /// Render the scene to the terminal frame
    fn render(&self, frame: &mut Frame);

    /// Get the name of the scene
    fn name(&self) -> &str;

    /// Handle user interaction (click or keypress). Returns true if handled.
    fn on_interact(&mut self) -> bool {
        false
    }
}
