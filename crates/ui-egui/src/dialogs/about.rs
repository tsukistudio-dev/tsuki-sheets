use super::Dialog;

/// Help ▸ About Tsuki Sheets: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog) {
    let tabs_dir = crate::mirror::row(ui, egui::Align::Center);
    let tabs_size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(tabs_size, tabs_dir, |ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, crate::i18n::tr(ui, tab)).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading(crate::channel::name());
            let version = crate::i18n::tr(ui, "Version");
            ui.label(format!("{version} {}", crate::channel::version()));
            if let Some(commit) = crate::channel::commit() {
                let built = crate::i18n::tr(ui, "Built from");
                ui.label(egui::RichText::new(format!("{built} {commit}")).small());
            }
            ui.add_space(4.0);
            let about = crate::i18n::tr(ui, "An open-source, Rust-native spreadsheet by Tsuki Studio.");
            ui.label(about);
            ui.label("Based on GridCraft by the ArtCraft team (MIT OR Apache-2.0). Upstream copyright and licence notices are kept in the LICENSE and NOTICE files.");
            ui.hyperlink_to(
                crate::i18n::tr(ui, "Source code"),
                "https://github.com/tsukistudio-dev/tsuki-sheets",
            );
            ui.hyperlink_to(
                crate::i18n::tr(ui, "Upstream: GridCraft"),
                "https://github.com/storytold/gridcraft",
            );
        }
    }
}
