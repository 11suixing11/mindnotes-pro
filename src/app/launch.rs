use super::*;
/// Shared entry point for the board executable and the independent floating pen.
pub fn run(pen_only: bool, initial: Option<PathBuf>) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("MindNotes")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([960.0, 560.0])
            .with_visible(!pen_only)
            .with_icon(render::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "MindNotes",
        options,
        Box::new(move |cc| {
            let mut app = MindNotesApp::new(cc, initial);
            if pen_only {
                app.start_floating_pen(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}
