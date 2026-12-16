//! BMAStudio — shell eframe du cockpit natif.
//!
//! E01-REQ-01 : fenêtre unique, sans décoration du gestionnaire de fenêtres ;
//! le chrome (titlebar app-drawn, drag, scrollbars overlay…) est dessiné par
//! l'app dans les slices suivants de la story « idiomes natifs P1 ».

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false) // frameless : aucun chrome OS visible
        .with_title("BMAStudio")
        .with_inner_size([1280.0, 800.0]);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "BMAStudio",
        options,
        Box::new(|_cc| Ok(Box::<BmaStudioApp>::default())),
    )
}

/// Tokens transplantés tels quels depuis le contrat visuel :
/// `_bmad-output/prototypes/bmad-studio/DESIGN.md` (bg-dark / text-dark).
const BG_DARK: egui::Color32 = egui::Color32::from_rgb(0x0f, 0x11, 0x15); // #0F1115
const TEXT_ON_BG: egui::Color32 = egui::Color32::from_rgb(0xe8, 0xeb, 0xf0); // #E8EBF0

/// Placeholder neutre : fond sombre, aucune logique métier (non-goal epic).
#[derive(Default)]
struct BmaStudioApp;

impl eframe::App for BmaStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_DARK))
            .show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.colored_label(TEXT_ON_BG, "BMAStudio — shell P1");
                });
            });
    }
}
