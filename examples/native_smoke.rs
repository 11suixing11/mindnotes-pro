//! Exercise the real native app and GPU renderer without requiring desktop focus.
//! Run with MINDNOTES_DATA_DIR set to an isolated directory; see scripts/smoke-windows.ps1.
use eframe::{
    App,
    egui::{self, Event, Key, Modifiers, PointerButton, Pos2, ViewportCommand},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
struct Smoke {
    app: mindnotes_rs::app::MindNotesApp,
    step: usize,
    reload: bool,
    screenshot: Arc<AtomicBool>,
    started: Instant,
}
fn pointer(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
impl App for Smoke {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.app.logic(ctx, frame);
        ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        ctx.request_repaint_after(Duration::from_millis(20));
        if self.started.elapsed() > Duration::from_secs(20) {
            panic!("native smoke timed out at step {}", self.step);
        }
    }
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        raw.focused = true;
        raw.events.clear();
        raw.dropped_files.clear();
        for viewport in raw.viewports.values_mut() {
            viewport.focused = Some(true);
        }
        if !self.reload {
            let start = Pos2::new(330.0, 580.0);
            let control = Modifiers {
                ctrl: true,
                command: true,
                ..Modifiers::NONE
            };
            match self.step {
                8 => raw.events.push(Event::PointerMoved(start)),
                9 => raw.events.push(pointer(start, true)),
                10..=14 => {
                    let n = (self.step - 9) as f32;
                    raw.events.push(Event::PointerMoved(Pos2::new(
                        330.0 + n * 28.0,
                        580.0 - n * 6.0,
                    )));
                }
                15 => raw.events.push(pointer(Pos2::new(470.0, 550.0), false)),
                18 | 20 => raw.events.push(Event::Key {
                    key: if self.step == 18 { Key::Z } else { Key::Y },
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: control,
                }),
                _ => {}
            }
        } else {
            // A fresh process must restore both the document and its history.
            let key = match self.step {
                8 => Some(Key::Z),
                10 | 18 => Some(Key::S),
                16 => Some(Key::Y),
                _ => None,
            };
            if let Some(key) = key {
                raw.events.push(Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers {
                        ctrl: true,
                        command: true,
                        ..Modifiers::NONE
                    },
                });
            }
        }
        self.step += 1;
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.app.ui(ui, frame);
        if self.reload && [15, 23].contains(&self.step) {
            let dir = PathBuf::from(std::env::var_os("MINDNOTES_DATA_DIR").unwrap());
            let saved = mindnotes_rs::storage::read_document(&dir.join("board.json")).unwrap();
            assert_eq!(
                saved.elements.len(),
                if self.step == 15 { 10 } else { 11 },
                "undo and redo must work after an actual process restart"
            );
            if self.step == 23 {
                std::fs::write(
                    dir.join("history-restart-pass.json"),
                    br#"{"status":"PASS","undoAfterRestart":true,"redoAfterRestart":true}"#,
                )
                .unwrap();
            }
        }
        if self.step == 28 {
            let dir = PathBuf::from(
                std::env::var_os("MINDNOTES_DATA_DIR").expect("isolated directory is required"),
            );
            let path = dir.join(if self.reload {
                "reload.png"
            } else {
                "window.png"
            });
            let done = self.screenshot.clone();
            ui.ctx().request_screenshot(move |image| {
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    path,
                    &bytes,
                    image.resolution()[0] as u32,
                    image.resolution()[1] as u32,
                    image::ColorType::Rgba8,
                )
                .expect("save screenshot");
                done.store(true, Ordering::SeqCst);
            });
        }
        if self.step >= 35
            && self.screenshot.load(Ordering::SeqCst)
            && self.started.elapsed() >= Duration::from_millis(1400)
        {
            let dir = PathBuf::from(std::env::var_os("MINDNOTES_DATA_DIR").unwrap());
            let saved = mindnotes_rs::storage::read_document(&dir.join("board.json"))
                .expect("autosave before close");
            assert_eq!(
                saved.elements.len(),
                11,
                "drawing must be auto-saved before requesting close"
            );
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
fn main() -> eframe::Result {
    assert!(
        std::env::var_os("MINDNOTES_DATA_DIR").is_some(),
        "Set an isolated MINDNOTES_DATA_DIR before running this example"
    );
    let arg = std::env::args_os()
        .nth(1)
        .expect("pass a sample JSON or --reload");
    let reload = arg == "--reload";
    let initial = if reload {
        None
    } else {
        Some(PathBuf::from(arg))
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_visible(false),
        ..Default::default()
    };
    eframe::run_native(
        "MindNotes Native Smoke",
        options,
        Box::new(move |cc| {
            Ok(Box::new(Smoke {
                app: mindnotes_rs::app::MindNotesApp::new(cc, initial),
                step: 0,
                reload,
                screenshot: Arc::new(AtomicBool::new(false)),
                started: Instant::now(),
            }))
        }),
    )
}
