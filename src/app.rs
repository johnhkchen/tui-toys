use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, MouseEventKind, EnableMouseCapture, DisableMouseCapture};
use crossterm::execute;
use ratatui::DefaultTerminal;
use std::io::{self, stdout};
use std::time::{Duration, Instant};

use crate::scenes::Scene;

pub struct App {
    exit: bool,
    last_frame: Instant,
    interact: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            exit: false,
            last_frame: Instant::now(),
            interact: false,
        }
    }

    /// Run the application with a specific scene
    pub fn run<S: Scene>(&mut self, terminal: &mut DefaultTerminal, mut scene: S) -> io::Result<()> {
        // Enable mouse capture
        execute!(stdout(), EnableMouseCapture)?;

        while !self.exit {
            let now = Instant::now();
            let delta_time = now.duration_since(self.last_frame).as_secs_f32();
            self.last_frame = now;

            // Handle interaction from previous frame
            if self.interact {
                scene.on_interact();
                self.interact = false;
            }

            // Update scene
            scene.update(delta_time);

            // Render
            terminal.draw(|frame| {
                scene.render(frame);
            })?;

            // Handle events
            self.handle_events()?;

            // Sleep to maintain target FPS (30 FPS = ~33ms per frame)
            std::thread::sleep(Duration::from_millis(33));
        }

        // Disable mouse capture on exit
        execute!(stdout(), DisableMouseCapture)?;

        Ok(())
    }

    fn handle_events(&mut self) -> io::Result<()> {
        // Poll for events with a short timeout
        if event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(key_event) => self.handle_key_event(key_event),
                Event::Mouse(mouse_event) => {
                    if matches!(mouse_event.kind, MouseEventKind::Down(_)) {
                        self.interact = true;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.kind != KeyEventKind::Press {
            return;
        }

        match key_event.code {
            KeyCode::Char('q') | KeyCode::Esc => self.exit(),
            _ => {
                // Any other key triggers interaction
                self.interact = true;
            }
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}
