//! Windows-native viewport and passthrough verification, isolated from the user's board.
#[cfg(windows)]
mod windows {
    use eframe::{
        App,
        egui::{self, ViewportCommand, ViewportId},
    };
    use mindnotes_rs::{
        app::MindNotesApp,
        desktop::Action,
        storage::{self, Store},
    };
    use std::{
        path::PathBuf,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };
    type Hwnd = isize;
    #[repr(C)]
    #[derive(Default)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct WinPoint {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
        fn GetWindowLongW(window: Hwnd, index: i32) -> i32;
        fn GetWindowRect(window: Hwnd, rect: *mut WinRect) -> i32;
        fn PostMessageW(window: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
        fn GetCursorPos(point: *mut WinPoint) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
        fn SetForegroundWindow(window: Hwnd) -> i32;
        fn WindowFromPoint(point: WinPoint) -> Hwnd;
    }
    fn find(title: &str) -> Hwnd {
        let title: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
        unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }
    }
    fn styles(window: Hwnd) -> i32 {
        assert_ne!(window, 0, "native window missing");
        unsafe { GetWindowLongW(window, -20) }
    }
    fn mouse(window: Hwnd, message: u32, down: bool, x: u16, y: u16) {
        let mut rect = WinRect::default();
        unsafe {
            GetWindowRect(window, &mut rect);
            SetCursorPos(rect.left + x as i32, rect.top + y as i32);
        }
        assert_ne!(
            unsafe {
                PostMessageW(
                    window,
                    message,
                    usize::from(down),
                    ((y as u32) << 16 | x as u32) as isize,
                )
            },
            0
        );
    }
    fn capture(
        ctx: &egui::Context,
        id: ViewportId,
        path: PathBuf,
        transparent: bool,
        done: Arc<AtomicUsize>,
    ) {
        ctx.send_viewport_cmd_to(
            id,
            ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                if transparent {
                    let clear = image.pixels().iter().filter(|p| p.a() == 0).count();
                    assert!(
                        clear > image.pixels().len() * 9 / 10,
                        "annotation background must be transparent"
                    );
                    assert!(
                        image.pixels().iter().any(|p| p.a() > 0),
                        "drawn ink must be visible"
                    );
                }
                let bytes: Vec<u8> = image
                    .pixels()
                    .iter()
                    .flat_map(|p| p.to_srgba_unmultiplied())
                    .collect();
                image::save_buffer(
                    path,
                    &bytes,
                    image.resolution()[0] as u32,
                    image.resolution()[1] as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                done.fetch_add(1, Ordering::SeqCst);
            })),
        );
    }
    struct Smoke {
        app: MindNotesApp,
        phase: usize,
        at: Instant,
        started: Instant,
        title: String,
        key: String,
        rect: [i32; 4],
        dir: PathBuf,
        reload: bool,
        done: Arc<AtomicUsize>,
        cursor: WinPoint,
    }
    impl Drop for Smoke {
        fn drop(&mut self) {
            unsafe {
                SetCursorPos(self.cursor.x, self.cursor.y);
            }
        }
    }
    impl App for Smoke {
        fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
            self.app.clear_color(visuals)
        }
        fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
            self.app.logic(ctx, frame);
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint_after(Duration::from_millis(30));
            assert!(
                self.started.elapsed() < Duration::from_secs(25),
                "desktop smoke timed out at phase {}",
                self.phase
            );
        }
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            self.app.ui(ui, frame);
            if self.at.elapsed() < Duration::from_millis(150) {
                return;
            }
            let ctx = ui.ctx();
            let overlay_id = ViewportId::from_hash_of(("annotation", &self.key));
            match self.phase {
                0 => self.app.handle_desktop_action(Action::Annotations, ctx),
                1 => {
                    let window = find(&self.title);
                    assert_ne!(styles(window) & 8, 0, "annotation must be topmost");
                    assert_eq!(styles(window) & 0x20, 0, "editing must accept input");
                    let mut rect = WinRect::default();
                    assert_ne!(unsafe { GetWindowRect(window, &mut rect) }, 0);
                    assert_eq!(
                        [
                            rect.left,
                            rect.top,
                            rect.right - rect.left,
                            rect.bottom - rect.top
                        ],
                        self.rect
                    );
                    if !self.reload {
                        unsafe {
                            SetForegroundWindow(window);
                        }
                        mouse(window, 0x0200, false, 80, 700);
                    }
                }
                2 if !self.reload => {
                    let mut point = WinPoint::default();
                    unsafe {
                        GetCursorPos(&mut point);
                    }
                    assert_eq!(
                        unsafe { WindowFromPoint(point) },
                        find(&self.title),
                        "editing must hit the annotation window"
                    );
                    // Windows may report a leave immediately after initial activation. A fresh move
                    // before down gives egui the same pointer sample a real click would receive.
                    mouse(find(&self.title), 0x0200, false, 81, 700);
                    mouse(find(&self.title), 0x0201, true, 81, 700);
                }
                3 if !self.reload => mouse(find(&self.title), 0x0200, true, 180, 670),
                4 if !self.reload => mouse(find(&self.title), 0x0202, false, 180, 670),
                5 => {
                    capture(
                        ctx,
                        overlay_id,
                        self.dir.join(if self.reload {
                            "annotation-reload.png"
                        } else {
                            "annotation.png"
                        }),
                        true,
                        self.done.clone(),
                    );
                    capture(
                        ctx,
                        ViewportId::from_hash_of("annotation-toolbar"),
                        self.dir.join("floating-toolbar.png"),
                        false,
                        self.done.clone(),
                    );
                    self.app.handle_desktop_action(Action::Passthrough, ctx);
                }
                6 => {
                    let mut point = WinPoint::default();
                    unsafe {
                        GetCursorPos(&mut point);
                    }
                    assert_ne!(
                        unsafe { WindowFromPoint(point) },
                        find(&self.title),
                        "passthrough must hit a window below the ink"
                    );
                    let toolbar = find("MindNotes 批注工具栏");
                    let mut rect = WinRect::default();
                    unsafe {
                        GetWindowRect(toolbar, &mut rect);
                    }
                    assert_eq!(
                        unsafe {
                            WindowFromPoint(WinPoint {
                                x: rect.left + 20,
                                y: rect.top + 20,
                            })
                        },
                        toolbar,
                        "toolbar must remain a native hit target"
                    );
                    assert_ne!(
                        styles(find(&self.title)) & 0x20,
                        0,
                        "passthrough style was not applied"
                    );
                    assert_eq!(
                        styles(find("MindNotes 批注工具栏")) & 0x20,
                        0,
                        "toolbar must remain interactive"
                    );
                    self.app.handle_desktop_action(Action::Passthrough, ctx);
                }
                7 => {
                    assert_eq!(
                        styles(find(&self.title)) & 0x20,
                        0,
                        "editing was not restored"
                    );
                    self.app.handle_desktop_action(Action::Annotations, ctx);
                    let document = storage::read_document(
                        &self.dir.join(format!("annotation-{}.json", self.key)),
                    )
                    .unwrap();
                    assert_eq!(
                        document.elements.len(),
                        1,
                        "native pointer stroke must save and restore"
                    );
                }
                8 => {
                    if self.done.load(Ordering::SeqCst) < 2 {
                        return;
                    }
                    std::fs::write(self.dir.join(if self.reload { "desktop-reload-pass.json" } else { "desktop-pass.json" }), serde_json::to_vec_pretty(&serde_json::json!({"status":"PASS", "nativePointer":!self.reload,"transparentGpuFrame":true,"nativePassthrough":true,"interactiveToolbar":true,"fullMonitorBounds":true,"savedElements":1})).unwrap()).unwrap();
                    self.app.handle_desktop_action(Action::Quit, ctx);
                }
                _ => {}
            }
            self.phase += 1;
            self.at = Instant::now();
        }
    }
    pub fn run() -> eframe::Result {
        let dir = PathBuf::from(
            std::env::var_os("MINDNOTES_DATA_DIR").expect("Set isolated MINDNOTES_DATA_DIR"),
        );
        std::fs::create_dir_all(&dir).unwrap();
        let reload = std::env::args().any(|arg| arg == "--reload");
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280.0, 820.0])
                .with_visible(false),
            ..Default::default()
        };
        eframe::run_native(
            "MindNotes Desktop Smoke",
            options,
            Box::new(move |cc| {
                let window = cc.winit_window().expect("native root window");
                let monitor = window
                    .primary_monitor()
                    .or_else(|| window.available_monitors().next())
                    .expect("at least one display");
                let name = monitor.name().unwrap_or_else(|| "screen-1".into());
                let key: String = name
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '-' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let index = window
                    .available_monitors()
                    .position(|m| m == monitor)
                    .unwrap();
                let p = monitor.position();
                let size = monitor.size();
                let title = format!(
                    "MindNotes 桌面批注 · 屏幕 {} · {} · {}×{}",
                    index + 1,
                    name,
                    size.width,
                    size.height
                );
                // Preserve the actual launch/reload path while requiring an isolated profile.
                assert!(Store::default_path().starts_with(&dir));
                let mut cursor = WinPoint::default();
                unsafe {
                    GetCursorPos(&mut cursor);
                }
                Ok(Box::new(Smoke {
                    app: MindNotesApp::new(cc, None),
                    phase: 0,
                    at: Instant::now(),
                    started: Instant::now(),
                    title,
                    key,
                    rect: [p.x, p.y, size.width as i32, size.height as i32],
                    dir,
                    reload,
                    done: Arc::new(AtomicUsize::new(0)),
                    cursor,
                }))
            }),
        )
    }
}
#[cfg(windows)]
fn main() -> eframe::Result {
    windows::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("This native desktop smoke test requires Windows.");
}
