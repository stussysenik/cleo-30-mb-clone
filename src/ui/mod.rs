/// UI: egui panels for controlling the application.
///
/// Three panels:
/// - **Left**: Pattern library and piece properties
/// - **Center**: Viewport (2D pattern or 3D cloth)
/// - **Right**: Simulation controls and fabric properties

pub mod panels;

use egui::Context;

/// Render all UI panels. Returns user interactions for the app to handle.
pub fn render(ctx: &Context, state: &mut super::app::AppState) {
    // Top menu bar
    egui::TopBottomPanel::top("menu").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New Pattern").clicked() {
                    state.new_pattern();
                }
                if ui.button("Load T-Shirt").clicked() {
                    state.load_t_shirt();
                }
            });
            ui.menu_button("View", |ui| {
                ui.radio_value(&mut state.view_mode, super::app::ViewMode::Pattern2D, "2D Pattern");
                ui.radio_value(&mut state.view_mode, super::app::ViewMode::Cloth3D, "3D Cloth");
            });
        });
    });

    // Left panel: pattern pieces
    egui::SidePanel::left("pieces")
        .default_width(200.0)
        .show(ctx, |ui| {
            panels::pieces_panel(ui, state);
        });

    // Right panel: simulation controls
    egui::SidePanel::right("controls")
        .default_width(220.0)
        .show(ctx, |ui| {
            panels::simulation_panel(ui, state);
        });

    // Bottom panel: status
    egui::TopBottomPanel::bottom("status")
        .default_height(30.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("Particles: {}", state.simulation.particles.len()));
                ui.separator();
                ui.label(format!("Springs: {}", state.simulation.springs.len()));
                ui.separator();
                ui.label(format!("FPS: {:.0}", state.fps));
            });
        });
}
