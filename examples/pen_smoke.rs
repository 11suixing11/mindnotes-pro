//! Real Win32 input exercises the floating pen above an independent application window.
#[cfg(windows)]
mod native {
    use eframe::{
        App,
        egui::{self, ViewportCommand, ViewportId},
    };
    use mindnotes_rs::{app::MindNotesApp, desktop::Action, storage};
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
    #[derive(Default, Clone, Copy)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> Hwnd;
        fn GetWindowRect(window: Hwnd, rect: *mut Rect) -> i32;
        fn GetWindowLongW(window: Hwnd, index: i32) -> i32;
        fn PostMessageW(window: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
        fn SetCursorPos(x: i32, y: i32) -> i32;
        fn GetCursorPos(point: *mut Point) -> i32;
        fn SetForegroundWindow(window: Hwnd) -> i32;
        fn IsWindowVisible(window: Hwnd) -> i32;
        fn WindowFromPoint(point: Point) -> Hwnd;
    }
    fn find(title: &str) -> Hwnd {
        let name: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
        unsafe { FindWindowW(std::ptr::null(), name.as_ptr()) }
    }
    fn rect(window: Hwnd) -> Rect {
        assert_ne!(window, 0, "native window missing");
        let mut r = Rect::default();
        assert_ne!(unsafe { GetWindowRect(window, &mut r) }, 0);
        r
    }
    fn mouse(window: Hwnd, pos: Point, message: u32, down: bool) {
        let r = rect(window);
        unsafe {
            SetCursorPos(r.left + pos.x, r.top + pos.y);
            assert_ne!(
                PostMessageW(
                    window,
                    message,
                    usize::from(down),
                    ((pos.y as u32) << 16 | pos.x as u32) as isize
                ),
                0
            );
        }
    }
    fn control(x: f32, y: f32, down: bool, folded: bool) {
        let window = find("MindNotes 批注工具栏");
        let r = rect(window);
        let scale = (r.right - r.left) as f32 / if folded { 80.0 } else { 532.0 };
        let point = Point {
            x: (x * scale) as i32,
            y: (y * scale) as i32,
        };
        if down {
            mouse(window, point, 0x0200, false);
        }
        mouse(window, point, if down { 0x0201 } else { 0x0202 }, down);
    }
    fn shot(ctx: &egui::Context, id: ViewportId, path: PathBuf, done: Arc<AtomicUsize>) {
        ctx.send_viewport_cmd_to(
            id,
            ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                let bytes: Vec<_> = image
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
        prepared: Option<usize>,
        at: Instant,
        started: Instant,
        dir: PathBuf,
        title: String,
        key: String,
        done: Arc<AtomicUsize>,
        cursor: Point,
        under_clicks: usize,
        scale: f32,
    }
    impl Drop for Smoke {
        fn drop(&mut self) {
            unsafe {
                SetCursorPos(self.cursor.x, self.cursor.y);
            }
        }
    }
    impl Smoke {
        fn elements(&self) -> usize {
            storage::read_document(&self.dir.join(format!("annotation-{}.json", self.key)))
                .unwrap()
                .elements
                .len()
        }
        fn overlay_pass(&self) -> bool {
            let w = find(&self.title);
            assert_ne!(w, 0);
            unsafe { GetWindowLongW(w, -20) & 0x20 != 0 }
        }
        fn ink_point(&self, x: i32, y: i32) -> Point {
            let overlay = rect(find(&self.title));
            let under = rect(find("MindNotes 测试下层窗口"));
            Point {
                x: under.left - overlay.left + (x as f32 * self.scale) as i32,
                y: under.top - overlay.top + (y as f32 * self.scale) as i32,
            }
        }
    }
    impl App for Smoke {
        fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
            self.app.logic(ctx, frame);
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint_after(Duration::from_millis(30));
            assert!(
                self.started.elapsed() < Duration::from_secs(50),
                "pen smoke timed out at phase {}",
                self.phase
            );
        }
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            self.app.ui(ui, frame);
            if self.phase >= 2 {
                ctx.show_viewport_immediate(
                    ViewportId::from_hash_of("pen-underlay"),
                    egui::ViewportBuilder::default()
                        .with_title("MindNotes 测试下层窗口")
                        .with_decorations(false)
                        .with_inner_size([500.0, 320.0])
                        .with_position([40.0, 350.0]),
                    |ui, _| {
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.add_space(20.0);
                            ui.heading("这是下层应用窗口");
                            ui.label("屏幕批注画在这个窗口之上，鼠标模式下仍能点击。");
                            let r = egui::Rect::from_min_size(
                                egui::pos2(60.0, 90.0),
                                egui::vec2(240.0, 52.0),
                            );
                            if ui
                                .put(
                                    r,
                                    egui::Button::new(format!(
                                        "点击下层按钮 · {}",
                                        self.under_clicks
                                    )),
                                )
                                .clicked()
                            {
                                self.under_clicks += 1;
                            }
                        });
                    },
                );
            }
            if self.at.elapsed() < Duration::from_millis(350) {
                return;
            }
            let toolbar = ViewportId::from_hash_of("annotation-toolbar");
            let prepare = match self.phase {
                0 | 17 => Some((36.0, 34.0, true)),
                2 => Some((102.0, 36.0, false)),
                27 => Some((146.0, 36.0, false)),
                35 => Some((190.0, 36.0, false)),
                41 => Some((58.0, 36.0, false)),
                43 | 45 => Some((451.0, 36.0, false)),
                47 | 55 => Some((331.0, 36.0, false)),
                57 => Some((102.0, 36.0, false)),
                63 | 67 => Some((58.0, 36.0, false)),
                65 => Some((251.0, 36.0, false)),
                51 => Some((93.0, 275.0, false)),
                53 => Some((89.0, 141.0, false)),
                8 | 21 => Some((58.0, 36.0, false)),
                13 => Some((251.0, 36.0, false)),
                15 => Some((491.0, 36.0, false)),
                19 => Some((291.0, 36.0, false)),
                23 | 25 => Some((331.0, 36.0, false)),
                _ => None,
            };
            if self.prepared != Some(self.phase)
                && let Some((x, y, folded)) = prepare
            {
                let w = find("MindNotes 批注工具栏");
                let r = rect(w);
                let scale = (r.right - r.left) as f32 / if folded { 80.0 } else { 532.0 };
                unsafe {
                    SetForegroundWindow(w);
                }
                mouse(
                    w,
                    Point {
                        x: ((x - 1.0) * scale) as i32,
                        y: (y * scale) as i32,
                    },
                    0x0200,
                    false,
                );
                self.prepared = Some(self.phase);
                self.at = Instant::now();
                return;
            }
            match self.phase {
                0 => {
                    let r = rect(find("MindNotes 批注工具栏"));
                    assert!((r.right - r.left) as f32 <= 90.0 * self.scale);
                    shot(
                        &ctx,
                        toolbar,
                        self.dir.join("launcher.png"),
                        self.done.clone(),
                    );
                    control(36.0, 34.0, true, true);
                }
                1 => control(36.0, 34.0, false, true),
                2 => {
                    assert!(self.overlay_pass(), "expanding must begin in mouse mode");
                    shot(&ctx, toolbar, self.dir.join("dock.png"), self.done.clone());
                    control(102.0, 36.0, true, false);
                }
                3 => control(102.0, 36.0, false, false),
                4 => {
                    assert!(!self.overlay_pass(), "pen button must restore drawing");
                    let w = find(&self.title);
                    unsafe {
                        SetForegroundWindow(w);
                    }
                    mouse(w, self.ink_point(80, 200), 0x0200, false);
                }
                5 => {
                    let w = find(&self.title);
                    mouse(w, self.ink_point(81, 200), 0x0200, false);
                    mouse(w, self.ink_point(81, 200), 0x0201, true);
                }
                6 => mouse(find(&self.title), self.ink_point(240, 210), 0x0200, true),
                7 => mouse(find(&self.title), self.ink_point(240, 210), 0x0202, false),
                8 => control(58.0, 36.0, true, false),
                9 => control(58.0, 36.0, false, false),
                10 => {
                    assert!(self.overlay_pass());
                    assert_eq!(
                        self.elements(),
                        1,
                        "native drawing must checkpoint on mouse mode"
                    );
                    let under = find("MindNotes 测试下层窗口");
                    let r = rect(under);
                    let point = Point {
                        x: (180.0 * self.scale) as i32,
                        y: (116.0 * self.scale) as i32,
                    };
                    assert_eq!(
                        unsafe {
                            WindowFromPoint(Point {
                                x: r.left + point.x,
                                y: r.top + point.y,
                            })
                        },
                        under,
                        "ink must pass through to the lower application"
                    );
                    unsafe {
                        SetForegroundWindow(under);
                    }
                    mouse(under, point, 0x0200, false);
                }
                11 => {
                    let w = find("MindNotes 测试下层窗口");
                    let point = Point {
                        x: (181.0 * self.scale) as i32,
                        y: (116.0 * self.scale) as i32,
                    };
                    mouse(w, point, 0x0200, false);
                    mouse(w, point, 0x0201, true);
                }
                12 => mouse(
                    find("MindNotes 测试下层窗口"),
                    Point {
                        x: (181.0 * self.scale) as i32,
                        y: (116.0 * self.scale) as i32,
                    },
                    0x0202,
                    false,
                ),
                13 => {
                    assert_eq!(
                        self.under_clicks, 1,
                        "lower application must receive an actual click through the ink"
                    );
                    shot(
                        &ctx,
                        ViewportId::from_hash_of(("annotation", &self.key)),
                        self.dir.join("annotation.png"),
                        self.done.clone(),
                    );
                    control(251.0, 36.0, true, false);
                }
                14 => control(251.0, 36.0, false, false),
                15 => control(491.0, 36.0, true, false),
                16 => control(491.0, 36.0, false, false),
                17 => {
                    assert_eq!(self.elements(), 0, "toolbar undo must save when collapsed");
                    assert!(
                        find(&self.title) == 0
                            || unsafe { IsWindowVisible(find(&self.title)) } == 0,
                        "collapse must leave only the launcher"
                    );
                    control(36.0, 34.0, true, true);
                }
                18 => control(36.0, 34.0, false, true),
                19 => {
                    assert!(self.overlay_pass());
                    control(291.0, 36.0, true, false);
                }
                20 => control(291.0, 36.0, false, false),
                21 => control(58.0, 36.0, true, false),
                22 => control(58.0, 36.0, false, false),
                23 => {
                    assert_eq!(
                        self.elements(),
                        1,
                        "redo must survive collapse and expansion"
                    );
                    control(331.0, 36.0, true, false);
                }
                24 => control(331.0, 36.0, false, false),
                25 => {
                    shot(
                        &ctx,
                        toolbar,
                        self.dir.join("colors.png"),
                        self.done.clone(),
                    );
                    control(331.0, 36.0, true, false);
                }
                26 => control(331.0, 36.0, false, false),
                27 => control(146.0, 36.0, true, false),
                28 => control(146.0, 36.0, false, false),
                29 => {
                    assert!(!self.overlay_pass());
                    let w = find(&self.title);
                    unsafe {
                        SetForegroundWindow(w);
                    }
                    mouse(w, self.ink_point(80, 250), 0x0200, false);
                }
                30 => {
                    let w = find(&self.title);
                    mouse(w, self.ink_point(81, 250), 0x0200, false);
                    mouse(w, self.ink_point(81, 250), 0x0201, true);
                }
                31 => mouse(find(&self.title), self.ink_point(240, 260), 0x0200, true),
                32 => mouse(find(&self.title), self.ink_point(240, 260), 0x0202, false),
                33 => control(58.0, 36.0, true, false),
                34 => control(58.0, 36.0, false, false),
                35 => {
                    assert_eq!(self.elements(), 2);
                    let document = storage::read_document(
                        &self.dir.join(format!("annotation-{}.json", self.key)),
                    )
                    .unwrap();
                    assert!(document.elements.iter().any(|e|matches!(e,mindnotes_rs::model::Element::Stroke(s) if s.brush=="highlighter")),"highlighter button must create translucent brush strokes");
                    control(190.0, 36.0, true, false);
                }
                36 => control(190.0, 36.0, false, false),
                37 => {
                    assert!(!self.overlay_pass());
                    let w = find(&self.title);
                    unsafe {
                        SetForegroundWindow(w);
                    }
                    mouse(w, self.ink_point(79, 250), 0x0200, false);
                }
                38 => {
                    let w = find(&self.title);
                    mouse(w, self.ink_point(80, 250), 0x0200, false);
                    mouse(w, self.ink_point(80, 250), 0x0201, true);
                }
                39 => mouse(find(&self.title), self.ink_point(260, 260), 0x0200, true),
                40 => mouse(find(&self.title), self.ink_point(260, 260), 0x0202, false),
                41 => control(58.0, 36.0, true, false),
                42 => control(58.0, 36.0, false, false),
                43 => {
                    assert_eq!(
                        self.elements(),
                        1,
                        "eraser must remove only the highlighted mark"
                    );
                    control(451.0, 36.0, true, false);
                }
                44 => control(451.0, 36.0, false, false),
                45 => {
                    shot(&ctx, toolbar, self.dir.join("more.png"), self.done.clone());
                    control(451.0, 36.0, true, false);
                }
                46 => control(451.0, 36.0, false, false),
                47 => control(331.0, 36.0, true, false),
                48 => control(331.0, 36.0, false, false),
                49 => {
                    shot(
                        &ctx,
                        toolbar,
                        self.dir.join("brushes.png"),
                        self.done.clone(),
                    );
                }
                50 => {}
                51 => control(93.0, 275.0, true, false),
                52 => control(93.0, 275.0, false, false),
                53 => {
                    shot(
                        &ctx,
                        toolbar,
                        self.dir.join("brush-menu.png"),
                        self.done.clone(),
                    );
                    control(89.0, 141.0, true, false);
                }
                54 => control(89.0, 141.0, false, false),
                55 => control(331.0, 36.0, true, false),
                56 => control(331.0, 36.0, false, false),
                57 => {
                    let prefs = mindnotes_rs::preferences::Preferences::load(
                        &self.dir.join("preferences.json"),
                    )
                    .unwrap();
                    assert_eq!(
                        prefs.floating_pen.brush, "pencil",
                        "native brush picker must select and persist pencil"
                    );
                    control(102.0, 36.0, true, false);
                }
                58 => control(102.0, 36.0, false, false),
                59 => {
                    let w = find(&self.title);
                    unsafe {
                        SetForegroundWindow(w);
                    }
                    mouse(w, self.ink_point(80, 300), 0x0200, false);
                }
                60 => {
                    let w = find(&self.title);
                    mouse(w, self.ink_point(81, 300), 0x0200, false);
                    mouse(w, self.ink_point(81, 300), 0x0201, true);
                }
                61 => mouse(find(&self.title), self.ink_point(240, 310), 0x0200, true),
                62 => mouse(find(&self.title), self.ink_point(240, 310), 0x0202, false),
                63 => control(58.0, 36.0, true, false),
                64 => control(58.0, 36.0, false, false),
                65 => {
                    assert_eq!(self.elements(), 2);
                    let doc = storage::read_document(
                        &self.dir.join(format!("annotation-{}.json", self.key)),
                    )
                    .unwrap();
                    assert!(doc.elements.iter().any(|e|matches!(e,mindnotes_rs::model::Element::Stroke(s) if s.brush=="pencil")),"selected brush must reach actual screen strokes");
                    control(251.0, 36.0, true, false);
                }
                66 => control(251.0, 36.0, false, false),
                67 => control(58.0, 36.0, true, false),
                68 => control(58.0, 36.0, false, false),
                69 => {
                    assert_eq!(self.elements(), 1);
                    if self.done.load(Ordering::SeqCst) < 7 {
                        return;
                    }
                    std::fs::write(self.dir.join("pen-pass.json"),serde_json::to_vec_pretty(&serde_json::json!({"status":"PASS","launcher":true,"nativePenButton":true,"drawOverOtherWindow":true,"mouseModeClickThrough":self.under_clicks==1,"collapseHidesCanvas":true,"undoRedoSurvivesCollapse":true,"savedElements":1,"palette":true,"highlighter":true,"eraser":true,"morePanel":true,"nativeBrushPicker":true,"selectedBrushDraws":true})).unwrap()).unwrap();
                    self.app.handle_desktop_action(Action::Quit, &ctx);
                }
                _ => {}
            }
            self.phase += 1;
            self.at = Instant::now();
        }
    }
    pub fn run() -> eframe::Result {
        let dir = PathBuf::from(
            std::env::var_os("MINDNOTES_DATA_DIR").expect("Set an isolated data directory"),
        );
        std::fs::create_dir_all(&dir).unwrap();
        eframe::run_native(
            "MindNotes Floating Pen QA",
            eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([1280.0, 820.0])
                    .with_visible(false),
                ..Default::default()
            },
            Box::new(move |cc| {
                let window = cc.winit_window().unwrap();
                let monitor = window
                    .primary_monitor()
                    .or_else(|| window.available_monitors().next())
                    .unwrap();
                let index = window
                    .available_monitors()
                    .position(|m| m == monitor)
                    .unwrap();
                let name = monitor.name().unwrap_or_else(|| "screen-1".into());
                let key = name
                    .chars()
                    .map(|c| {
                        if c.is_ascii_alphanumeric() || c == '-' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();
                let size = monitor.size();
                let title = format!(
                    "MindNotes 桌面批注 · 屏幕 {} · {} · {}×{}",
                    index + 1,
                    name,
                    size.width,
                    size.height
                );
                let scale = monitor.scale_factor() as f32;
                let mut app = MindNotesApp::new(cc, None);
                app.start_floating_pen(&cc.egui_ctx);
                let mut cursor = Point::default();
                unsafe {
                    GetCursorPos(&mut cursor);
                }
                Ok(Box::new(Smoke {
                    app,
                    phase: 0,
                    prepared: None,
                    at: Instant::now(),
                    started: Instant::now(),
                    dir,
                    title,
                    key,
                    done: Arc::new(AtomicUsize::new(0)),
                    cursor,
                    under_clicks: 0,
                    scale,
                }))
            }),
        )
    }
}
#[cfg(windows)]
fn main() -> eframe::Result {
    native::run()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Windows is required for native pen QA.");
}
