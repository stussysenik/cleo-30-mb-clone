/// Individual UI panels.
///
/// Each panel is a self-contained function that renders its section
/// of the interface and modifies app state directly.

use crate::app::AppState;

/// Left panel: list of pattern pieces and their properties.
pub fn pieces_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Pattern Pieces");
    ui.separator();

    // Collect display data first to avoid borrow issues
    let pieces_info: Vec<(String, usize, u32)> = state
        .pattern
        .pieces
        .iter()
        .enumerate()
        .map(|(i, p)| (format!("Piece {} ({:?})", i + 1, p.side), p.outline.len(), p.resolution))
        .collect();

    for (i, (label, vert_count, resolution)) in pieces_info.into_iter().enumerate() {
        ui.collapsing(label, |ui| {
            ui.label(format!("Vertices: {vert_count}"));
            ui.label(format!("Resolution: {resolution}"));

            ui.horizontal(|ui| {
                ui.label("Grid:");
                if ui.button("−").clicked() && resolution > 3 {
                    if let Some(p) = state.pattern.pieces.get_mut(i) {
                        p.resolution -= 1;
                        state.rebuild_simulation();
                    }
                }
                if ui.button("+").clicked() && resolution < 20 {
                    if let Some(p) = state.pattern.pieces.get_mut(i) {
                        p.resolution += 1;
                        state.rebuild_simulation();
                    }
                }
            });
        });
    }

    ui.separator();
    if ui.button("Add Rectangle").clicked() {
        use crate::pattern::Piece;
        use glam::Vec2;
        let new_piece = Piece::rect(
            Vec2::new(-10.0, -10.0),
            20.0,
            20.0,
            crate::pattern::piece::Side::Front,
        );
        state.pattern.add_piece(new_piece);
        state.rebuild_simulation();
    }
}

/// Right panel: simulation controls and fabric properties.
pub fn simulation_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.heading("Simulation");
    ui.separator();

    // Play/pause
    ui.horizontal(|ui| {
        if ui.button(if state.simulating { "⏸ Pause" } else { "▶ Play" }).clicked() {
            state.simulating = !state.simulating;
        }
        if ui.button("↺ Reset").clicked() {
            state.rebuild_simulation();
        }
    });

    ui.separator();

    // Fabric properties
    ui.heading("Fabric");
    ui.separator();

    ui.add(egui::Slider::new(&mut state.simulation.damping, 0.9..=1.0).text("Stiffness"));
    ui.add(
        egui::Slider::new(&mut state.simulation.gravity.y, -20.0..=0.0)
            .text("Gravity")
            .suffix(" m/s²"),
    );
    ui.add(
        egui::Slider::new(&mut state.simulation.iterations, 1..=20).text("Solver Iterations"),
    );

    ui.separator();

    // 3D view controls
    ui.heading("3D View");
    ui.separator();

    ui.add(egui::Slider::new(&mut state.camera.yaw, -3.14..=3.14).text("Rotation"));
    ui.add(egui::Slider::new(&mut state.camera.pitch, -1.5..=1.5).text("Tilt"));
    ui.add(egui::Slider::new(&mut state.camera.distance, 2.0..=30.0).text("Zoom"));

    ui.separator();

    // 2D view controls
    ui.heading("2D View");
    ui.separator();
    ui.add(egui::Slider::new(&mut state.pattern_scale, 1.0..=20.0).text("Zoom"));
}
