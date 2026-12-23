//! Capture the real native interface at a chosen size and appearance in isolated data.
use eframe::{
    App,
    egui::{self, ViewportCommand},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
struct Preview {
    app: mindnotes_rs::app::MindNotesApp,
    frames: usize,
    done: Arc<AtomicBool>,
    started: Instant,
    dir: PathBuf,
}
impl App for Preview {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
        ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint_after(Duration::from_millis(30));
        assert!(
            self.started.elapsed() < Duration::from_secs(20),
            "UI preview timed out"
        );
    }
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        raw.focused = true;
        raw.events.clear();
        raw.dropped_files.clear();
        for viewport in raw.viewports.values_mut() {
            viewport.focused = Some(true);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        self.frames += 1;
        if self.frames == 22 {
            let dir = self.dir.clone();
            let done = self.done.clone();
            ui.ctx().request_screenshot(move |image| {
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(dir.join("ui.png"), &bytes, image.resolution()[0] as u32, image.resolution()[1] as u32, image::ColorType::Rgba8).unwrap();
                std::fs::write(dir.join("ui-pass.json"), serde_json::to_vec_pretty(&serde_json::json!({"status":"PASS","gpuWidth":image.resolution()[0],"gpuHeight":image.resolution()[1]})).unwrap()).unwrap();
                done.store(true, Ordering::SeqCst);
            });
        }
        if self.frames > 24 && self.done.load(Ordering::SeqCst) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
fn main() -> eframe::Result {
    let dir = PathBuf::from(
        std::env::var_os("MINDNOTES_DATA_DIR").expect("Set an isolated MINDNOTES_DATA_DIR"),
    );
    let args: Vec<String> = std::env::args().skip(1).collect();
    let width = if args.iter().any(|s| s == "--compact") {
        960.0
    } else {
        1280.0
    };
    let height = if args.iter().any(|s| s == "--compact") {
        560.0
    } else {
        820.0
    };
    let dark = args.iter().any(|s| s == "--dark");
    let empty = args.iter().any(|s| s == "--empty");
    std::fs::create_dir_all(&dir).unwrap();
    mindnotes_rs::preferences::Preferences {
        dark,
        ..Default::default()
    }
    .save(&dir.join("preferences.json"))
    .unwrap();
    let initial = if empty {
        None
    } else if args.iter().any(|s| s == "--parity") {
        use mindnotes_rs::model::*;
        let mut document=Document {
            title:"Mermaid 与文字样式".into(),
            elements:mindnotes_rs::mindmap::import_mermaid("flowchart LR\nA[开始]-->B{数据有效?}\nB-->|是|C(处理数据)\nB-->|否|D[提示错误]\nC-->E((结束))\nD-->E", "layer-1").unwrap(),
            ..Default::default()
        };
        let bounds = mindnotes_rs::mindmap::bounds(&document.elements).unwrap();
        for (x, bold) in [(bounds.min[0], false), (bounds.min[0] + 420.0, true)] {
            document.elements.push(Element::Text(Text {
                meta: Metadata::new("layer-1"),
                x,
                y: bounds.max[1] + 80.0,
                width: 400.0,
                height: 100.0,
                content: "MindNotes 中文文字\n字重、斜体与下划线".into(),
                font_size: 28.0,
                color: "#222222".into(),
                extra: if bold {
                    Extras::from([
                        ("fontWeight".into(), serde_json::json!("bold")),
                        ("fontStyle".into(), serde_json::json!("italic")),
                        ("textDecoration".into(), serde_json::json!("underline")),
                    ])
                } else {
                    Extras::new()
                },
            }));
        }
        let path = dir.join("parity-board.json");
        std::fs::write(&path, mindnotes_rs::storage::encode(&document).unwrap()).unwrap();
        std::fs::write(
            dir.join("parity.svg"),
            mindnotes_rs::svg::export(&document).unwrap(),
        )
        .unwrap();
        std::fs::write(
            dir.join("parity.png"),
            mindnotes_rs::export::encode(&document, mindnotes_rs::export::Format::Png).unwrap(),
        )
        .unwrap();
        Some(path)
    } else {
        Some(PathBuf::from("examples/sample-board.json"))
    };
    eframe::run_native(
        "MindNotes UI Preview",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([width, height])
                .with_visible(false),
            ..Default::default()
        },
        Box::new(move |cc| {
            Ok(Box::new(Preview {
                app: mindnotes_rs::app::MindNotesApp::new(cc, initial),
                frames: 0,
                done: Arc::new(AtomicBool::new(false)),
                started: Instant::now(),
                dir,
            }))
        }),
    )
}
