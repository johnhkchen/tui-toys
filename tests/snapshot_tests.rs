use ratatui::backend::TestBackend;
use ratatui::Terminal;
use tui_toys::scenes::{boat::BoatScene, boat_v2::BoatSceneV2, garden::GardenScene, starfield::StarfieldScene, Scene};

/// Render a scene at a specific time and return the terminal output as a string
fn render_scene_snapshot<S: Scene>(mut scene: S, time: f32, width: u16, height: u16) -> String {
    // Create a test backend
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();

    // Update scene to the desired time (simulate elapsed time)
    let timestep = 0.016; // ~60 FPS
    let steps = (time / timestep) as usize;
    for _ in 0..steps {
        scene.update(timestep);
    }

    // Render the scene
    terminal
        .draw(|frame| {
            scene.render(frame);
        })
        .unwrap();

    // Get the terminal buffer and convert to string
    let buffer = terminal.backend().buffer();
    let mut output = String::new();

    for y in 0..height {
        for x in 0..width {
            let cell = buffer.get(x, y);
            output.push_str(cell.symbol());
        }
        output.push('\n');
    }

    output
}

#[test]
fn test_boat_scene_initial_frame() {
    let scene = BoatScene::new();
    let snapshot = render_scene_snapshot(scene, 0.0, 80, 24);

    // Write snapshot to file for inspection
    std::fs::write("tests/snapshots/boat_t0.txt", &snapshot).ok();

    // Basic assertions
    assert!(snapshot.contains("│")); // Should have mast
    assert!(snapshot.len() > 100); // Should have content
}

#[test]
fn test_boat_scene_mid_animation() {
    let scene = BoatScene::new();
    let snapshot = render_scene_snapshot(scene, 2.0, 80, 24);

    std::fs::write("tests/snapshots/boat_t2.txt", &snapshot).ok();

    assert!(snapshot.len() > 100);
}

#[test]
fn test_boat_scene_sequence() {
    // Generate a sequence of frames to see the animation
    let times = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0];

    for time in times {
        let scene = BoatScene::new();
        let snapshot = render_scene_snapshot(scene, time, 100, 30);
        std::fs::write(format!("tests/snapshots/boat_t{:.1}.txt", time), &snapshot).ok();
    }
}

#[test]
fn test_boat_scene_large() {
    // Test with larger terminal for better detail
    let scene = BoatScene::new();
    let snapshot = render_scene_snapshot(scene, 1.0, 120, 40);

    std::fs::write("tests/snapshots/boat_large.txt", &snapshot).ok();

    assert!(snapshot.len() > 100);
}

#[test]
fn test_boat_contains_expected_elements() {
    let scene = BoatScene::new();
    let snapshot = render_scene_snapshot(scene, 1.0, 80, 24);

    // Check for boat elements
    assert!(snapshot.contains("│"), "Should contain mast (│)");
    assert!(snapshot.contains("─") || snapshot.contains("╱") || snapshot.contains("╲"),
            "Should contain hull characters");
}

// ========== BOAT V2 TESTS (IMPROVED VERSION) ==========

#[test]
fn test_boat_v2_sequence() {
    // Generate a sequence of frames to see the improved animation
    let times = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0];

    for time in times {
        let scene = BoatSceneV2::new();
        let snapshot = render_scene_snapshot(scene, time, 120, 35);
        std::fs::write(format!("tests/snapshots/boat_v2_t{:.1}.txt", time), &snapshot).ok();
    }
}

#[test]
fn test_boat_v2_initial() {
    let scene = BoatSceneV2::new();
    let snapshot = render_scene_snapshot(scene, 0.0, 120, 35);
    std::fs::write("tests/snapshots/boat_v2_initial.txt", &snapshot).ok();

    // Should have improved elements
    assert!(snapshot.contains("│"), "Should have mast");
    assert!(snapshot.contains("░") || snapshot.contains("▒"), "Should have textured sail");
}

#[test]
fn test_boat_v2_comparison() {
    // Compare old vs new at same time
    let time = 2.0;

    let old_scene = BoatScene::new();
    let old_snapshot = render_scene_snapshot(old_scene, time, 120, 35);
    std::fs::write("tests/snapshots/boat_old_comparison.txt", &old_snapshot).ok();

    let new_scene = BoatSceneV2::new();
    let new_snapshot = render_scene_snapshot(new_scene, time, 120, 35);
    std::fs::write("tests/snapshots/boat_v2_comparison.txt", &new_snapshot).ok();

    // New version should have more detail
    assert!(new_snapshot.len() > 1000);
}

// ========== GARDEN SCENE TESTS ==========

#[test]
fn test_garden_improved() {
    let scene = GardenScene::new();
    let snapshot = render_scene_snapshot(scene, 2.0, 120, 35);
    std::fs::write("tests/snapshots/garden_improved.txt", &snapshot).ok();

    // Should have flower symbols
    assert!(snapshot.contains("❀") || snapshot.contains("✿"));
}

#[test]
fn test_garden_sequence() {
    let times = [0.0, 1.0, 2.0, 3.0];

    for time in times {
        let scene = GardenScene::new();
        let snapshot = render_scene_snapshot(scene, time, 120, 35);
        std::fs::write(format!("tests/snapshots/garden_t{:.1}.txt", time), &snapshot).ok();
    }
}

// ========== STARFIELD SCENE TESTS ==========

#[test]
fn test_starfield_improved() {
    let scene = StarfieldScene::new();
    let snapshot = render_scene_snapshot(scene, 2.0, 120, 35);
    std::fs::write("tests/snapshots/starfield_improved.txt", &snapshot).ok();

    // Should have star symbols
    assert!(snapshot.contains("·") || snapshot.contains("✦") || snapshot.contains("★"));
}

#[test]
fn test_starfield_sequence() {
    let times = [0.0, 1.0, 2.0, 3.0];

    for time in times {
        let scene = StarfieldScene::new();
        let snapshot = render_scene_snapshot(scene, time, 120, 35);
        std::fs::write(format!("tests/snapshots/starfield_t{:.1}.txt", time), &snapshot).ok();
    }
}
