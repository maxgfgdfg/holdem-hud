#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod history;
mod poker;
mod ui;

use eframe::egui;
use ui::{HoldemHudApp, FULL_SIZE};

fn configure_visuals_and_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Load a Windows font with crisp Cyrillic glyphs so Russian UI never renders tofu boxes.
    let candidates = [
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("arial_sys", r"C:\Windows\Fonts\arial.ttf"),
        ("segoe_sym", r"C:\Windows\Fonts\seguisym.ttf"),
    ];

    let mut loaded_primary = false;
    for (name, path) in candidates {
        if name == "arial_sys" && loaded_primary {
            continue;
        }
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), egui::FontData::from_owned(bytes));
            if name == "segoe_sym" {
                let prop = fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default();
                let pos = usize::from(loaded_primary).min(prop.len());
                prop.insert(pos, name.to_owned());
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push(name.to_owned());
            } else {
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, name.to_owned());
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push(name.to_owned());
                loaded_primary = true;
            }
        }
    }

    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = egui::Color32::TRANSPARENT;
    visuals.panel_fill = egui::Color32::TRANSPARENT;
    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(19, 25, 36);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(26, 34, 48);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(38, 49, 68);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(16, 185, 129);
    ctx.set_visuals(visuals);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Hold'em HUD")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_inner_size(FULL_SIZE)
            .with_min_inner_size([400.0, 260.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Hold'em HUD",
        options,
        Box::new(|cc| {
            configure_visuals_and_fonts(&cc.egui_ctx);
            Ok(Box::new(HoldemHudApp::default()))
        }),
    )
}
