#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() -> eframe::Result {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let pen_only = args.iter().any(|arg| arg == "--pen");
    let initial = args
        .into_iter()
        .find(|arg| arg != "--pen")
        .map(std::path::PathBuf::from);
    mindnotes_rs::app::run(pen_only, initial)
}
