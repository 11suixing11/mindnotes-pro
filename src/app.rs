//! Application orchestration. Pointer handling and chrome live in separate modules.
mod advanced;
mod canvas;
mod chrome;
mod floating_pen;
mod keyboard;
mod launch;
mod overlays;
mod settings;
mod welcome;
use crate::{
    desktop::{Action, Desktop},
    geometry::{Bounds, Viewport},
    model::*,
    render::{self, Images},
    storage::{self, Store},
    workspace::Workspace,
};
use base64::Engine;
use eframe::egui::{self, Color32, Key, Pos2, Rect};
pub use launch::run;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Select,
    Pen,
    Eraser,
    Pan,
    Text,
    Rectangle,
    Circle,
    Line,
    Arrow,
}
impl Tool {
    const ALL: [(Self, &'static str, &'static str); 9] = [
        (Self::Select, "选择", "V"),
        (Self::Pen, "画笔", "B"),
        (Self::Eraser, "橡皮", "E"),
        (Self::Pan, "平移", "H"),
        (Self::Text, "文字", "T"),
        (Self::Rectangle, "矩形", "R"),
        (Self::Circle, "椭圆", "O"),
        (Self::Line, "直线", "L"),
        (Self::Arrow, "箭头", "A"),
    ];
    fn name(self) -> &'static str {
        Self::ALL.iter().find(|v| v.0 == self).unwrap().1
    }
}
enum Gesture {
    Transform {
        before: Document,
        bounds: Bounds,
        start: Point,
        handle: crate::transforms::Handle,
    },
    Draw {
        element: Element,
        start: Point,
    },
    Move {
        before: Document,
        start: Point,
    },
    Erase {
        before: Document,
        last: Point,
        button: egui::PointerButton,
    },
    Marquee {
        start: Point,
        end: Point,
        base: HashSet<String>,
    },
    Pan {
        last: Pos2,
        button: egui::PointerButton,
    },
}
struct TextEditor {
    original: Option<Text>,
    position: Point,
    content: String,
    focus: bool,
}
pub struct MindNotesApp {
    workspace: Workspace,
    store: Option<Store>,
    _store_lock: Option<std::fs::File>,
    desktop: Option<Desktop>,
    tool: Tool,
    ink: Color32,
    size: f32,
    font_size: f32,
    brush: String,
    pressure: f32,
    partial_eraser: bool,
    grid_snap: bool,
    template_dialog: bool,
    mermaid: Option<String>,
    fill: bool,
    eraser_radius: f32,
    view: Viewport,
    canvas_rect: Rect,
    canvas_exclusions: Vec<Rect>,
    fit_next: bool,
    gesture: Option<Gesture>,
    text_editor: Option<TextEditor>,
    rename: Option<String>,
    images: Images,
    notice: String,
    save_error: Option<String>,
    last_save_attempt: Instant,
    help: bool,
    confirm_clear: bool,
    exit_prompt: bool,
    closing: bool,
    allow_exit: bool,
    hidden: bool,
    on_top: bool,
    last_title: String,
    annotation: bool,
    passthrough: bool,
    displays: Vec<overlays::Display>,
    overlays: Vec<overlays::Overlay>,
    active_overlay: Option<String>,
    floating_pen: floating_pen::FloatingPen,
    last_display_poll: Instant,
    preferences: crate::preferences::Preferences,
    preferences_read_only: bool,
    saved_preferences: Option<crate::preferences::Preferences>,
    settings_open: bool,
    record_shortcut: Option<String>,
}
impl MindNotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Option<PathBuf>) -> Self {
        render::configure(&cc.egui_ctx);
        let store = Store::new(Store::default_path());
        let lock = store.acquire_lock();
        let mut history = Default::default();
        let (document, notice, store, recovered, lock) = match lock {
            Ok(lock) => match store.load() {
                Ok(loaded) => {
                    history = loaded.history;
                    (
                        loaded.document,
                        loaded.warning.unwrap_or_default(),
                        Some(store),
                        loaded.recovered,
                        Some(lock),
                    )
                }
                Err(error) => (Document::default(), error, None, false, Some(lock)),
            },
            Err(error) => (
                storage::read_document(&store.path).unwrap_or_default(),
                error,
                None,
                false,
                None,
            ),
        };
        let mut app = Self::from_document(document, store, notice);
        app.workspace.restore_history(history);
        app._store_lock = lock;
        if let Some(path) = app.preferences_path() {
            match crate::preferences::Preferences::load(&path) {
                Ok(p) => {
                    app.apply_preferences(p);
                    app.saved_preferences = Some(app.preferences.clone());
                }
                Err(e) => {
                    app.preferences_read_only = true;
                    app.notice = format!("设置读取失败，原件已保留：{e}");
                }
            }
        }
        app.apply_theme(&cc.egui_ctx);
        if recovered {
            app.workspace.mark_dirty();
        }
        app.fit_next = !app.workspace.document.elements.is_empty();
        app.desktop = Some(Desktop::new(&cc.egui_ctx));
        if let Some(window) = cc.winit_window() {
            app.refresh_displays(window);
        }
        if let Some(path) = initial {
            app.import_path(&path);
        }
        app
    }
    fn from_document(document: Document, store: Option<Store>, notice: String) -> Self {
        Self {
            workspace: Workspace::new(document),
            store,
            _store_lock: None,
            desktop: None,
            tool: Tool::Pen,
            ink: render::INK,
            size: 3.0,
            font_size: 24.0,
            brush: "pen".into(),
            pressure: 0.5,
            partial_eraser: true,
            grid_snap: false,
            template_dialog: false,
            mermaid: None,
            fill: false,
            eraser_radius: 14.0,
            view: Viewport::default(),
            canvas_rect: Rect::NOTHING,
            canvas_exclusions: vec![],
            fit_next: false,
            gesture: None,
            text_editor: None,
            rename: None,
            images: Images::default(),
            notice,
            save_error: None,
            last_save_attempt: Instant::now(),
            help: false,
            confirm_clear: false,
            exit_prompt: false,
            closing: false,
            allow_exit: false,
            hidden: false,
            on_top: false,
            last_title: String::new(),
            annotation: false,
            passthrough: false,
            displays: vec![],
            overlays: vec![],
            active_overlay: None,
            floating_pen: Default::default(),
            last_display_poll: Instant::now(),
            preferences: Default::default(),
            preferences_read_only: false,
            saved_preferences: None,
            settings_open: false,
            record_shortcut: None,
        }
    }
    fn set_tool(&mut self, tool: Tool) {
        self.finish_gesture();
        self.tool = tool;
    }
    fn modal_open(&self) -> bool {
        self.text_editor.is_some()
            || self.rename.is_some()
            || self.confirm_clear
            || self.exit_prompt
            || self.template_dialog
            || self.mermaid.is_some()
            || self.settings_open
    }
    fn result(&mut self, result: Result<(), String>, success: &str) {
        self.notice = match result {
            Ok(()) => success.into(),
            Err(error) => error,
        };
    }
    fn finish_gesture(&mut self) {
        if let Some(gesture) = self.gesture.take() {
            match gesture {
                Gesture::Draw { element, .. } => {
                    if let Element::Shape(shape) = &element
                        && shape.w.hypot(shape.h) * self.view.zoom < 2.0
                    {
                        return;
                    }
                    let result = self.workspace.add(element);
                    self.result(result, "");
                }
                Gesture::Move { before, .. }
                | Gesture::Erase { before, .. }
                | Gesture::Transform { before, .. } => {
                    self.workspace.finish_edit(before);
                }
                _ => {}
            }
        }
    }
    fn cancel_gesture(&mut self) {
        if let Some(
            Gesture::Move { before, .. }
            | Gesture::Erase { before, .. }
            | Gesture::Transform { before, .. },
        ) = self.gesture.take()
        {
            self.workspace.document = before;
        }
    }
    fn save_now(&mut self) -> bool {
        self.last_save_attempt = Instant::now();
        self.save_preferences();
        if !self.workspace.dirty() {
            self.save_error = None;
            return true;
        }
        let result = match &self.store {
            Some(store) => store.save_workspace(&self.workspace),
            None => Err("自动保存已停用，请先“导出 JSON”保留修改。".into()),
        };
        match result {
            Ok(()) => {
                self.workspace.mark_saved();
                self.save_error = None;
                true
            }
            Err(error) => {
                self.save_error = Some(error);
                false
            }
        }
    }
    fn checkpoint(&mut self) -> bool {
        self.finish_gesture();
        if self.text_editor.is_some() || self.rename.is_some() {
            self.save_error = Some("请先完成或取消当前文字 / 名称编辑。".into());
            return false;
        }
        self.save_now()
    }
    fn import_path(&mut self, path: &Path) {
        self.finish_gesture();
        match storage::read_document(path) {
            Ok(document) => {
                self.workspace.edit(|current| *current = document);
                self.workspace.selected.clear();
                self.images.clear();
                self.fit_next = true;
                self.notice = "已导入 JSON，可用 Ctrl+Z 撤销。".into();
            }
            Err(error) => self.notice = format!("导入失败：{error}"),
        }
    }
    fn import_dialog(&mut self) {
        self.finish_gesture();
        if let Some(path) = rfd::FileDialog::new()
            .set_title("导入 MindNotes 备份")
            .add_filter("MindNotes JSON", &["json"])
            .pick_file()
        {
            self.import_path(&path);
        }
    }
    fn export_json(&mut self) {
        self.finish_gesture();
        let name = format!("{}.json", safe_filename(&self.workspace.document.title));
        if let Some(path) = rfd::FileDialog::new()
            .set_title("导出可编辑的 JSON 备份")
            .set_file_name(name)
            .add_filter("JSON", &["json"])
            .save_file()
        {
            let result = storage::encode(&self.workspace.document)
                .and_then(|bytes| storage::atomic_write(&path, &bytes));
            self.result(result, "JSON 已导出。");
        }
    }
    fn export_svg(&mut self) {
        self.finish_gesture();
        let data = match crate::svg::export_with_background(
            &self.workspace.document,
            !self.annotation && self.preferences.export_background,
        ) {
            Ok(data) => data,
            Err(e) => {
                self.notice = e;
                return;
            }
        };
        if let Some(path) = rfd::FileDialog::new()
            .set_title("导出 SVG 图片")
            .set_file_name(format!(
                "{}.svg",
                safe_filename(&self.workspace.document.title)
            ))
            .add_filter("SVG", &["svg"])
            .save_file()
        {
            let result = storage::atomic_write(&path, data.as_bytes());
            self.result(result, "SVG 已导出。");
        }
    }
    fn insert_image_dialog(&mut self) {
        self.finish_gesture();
        if let Some(path) = rfd::FileDialog::new()
            .set_title("插入图片")
            .add_filter("图片", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        {
            let pos = self.view.to_world([
                self.canvas_rect.width() * 0.5,
                self.canvas_rect.height() * 0.5,
            ]);
            self.insert_image(&path, pos);
        }
    }
    fn insert_image(&mut self, path: &Path, center: Point) {
        let result = (|| -> Result<(), String> {
            let layer = self
                .workspace
                .document
                .writable_layer()
                .ok_or("请先选择可见且未锁定的图层")?
                .to_owned();
            let (data_url, dimensions) = Self::image_data(path)?;
            let scale = (640.0 / dimensions[0]).min(480.0 / dimensions[1]).min(1.0);
            let width = dimensions[0] * scale;
            let height = dimensions[1] * scale;
            self.workspace.add(Element::Image(Picture {
                meta: Metadata::new(&layer),
                x: center[0] - width * 0.5,
                y: center[1] - height * 0.5,
                width,
                height,
                data_url,
                opacity: 1.0,
                extra: Extras::new(),
            }))?;
            self.tool = Tool::Select;
            Ok(())
        })();
        self.result(result, "图片已插入。");
    }
    fn image_data(path: &Path) -> Result<(String, Point), String> {
        let bytes = storage::read_limited(path)?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err("图片文件不能超过 8 MB".into());
        }
        let format = image::guess_format(&bytes).map_err(|e| e.to_string())?;
        let mime = match format {
            image::ImageFormat::Png => "png",
            image::ImageFormat::Jpeg => "jpeg",
            image::ImageFormat::WebP => "webp",
            _ => return Err("目前支持 PNG、JPEG、WebP 图片".into()),
        };
        let data_url = format!(
            "data:image/{mime};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        );
        let decoded = render::decode_image(&data_url)?;
        let size = decoded.resolution();
        Ok((data_url, [size[0] as f32, size[1] as f32]))
    }
    fn background_image_dialog(&mut self) {
        self.finish_gesture();
        if let Some(path) = rfd::FileDialog::new()
            .set_title("选择画纸背景图片")
            .add_filter("图片", &["png", "jpg", "jpeg", "webp"])
            .pick_file()
        {
            match Self::image_data(&path) {
                Ok((data_url, size)) => {
                    let scale = (1280.0 / size[0]).min(960.0 / size[1]).min(1.0);
                    let width = size[0] * scale;
                    let height = size[1] * scale;
                    let center = self.view.to_world([
                        self.canvas_rect.width() * 0.5,
                        self.canvas_rect.height() * 0.5,
                    ]);
                    self.workspace.edit(|d| {
                        d.background_image = Some(BackgroundImage {
                            data_url,
                            fit: "cover".into(),
                            x: center[0] - width * 0.5,
                            y: center[1] - height * 0.5,
                            width,
                            height,
                            extra: Extras::new(),
                        })
                    });
                    self.fit_next = true;
                }
                Err(e) => self.notice = e,
            }
        }
    }
    fn fit_content(&mut self) {
        if let Some(bounds) = self.workspace.visible_bounds() {
            let (top, bottom) = if self.annotation {
                (0.0, 0.0)
            } else {
                (80.0, 76.0)
            };
            self.view.fit(
                bounds,
                [
                    self.canvas_rect.width(),
                    (self.canvas_rect.height() - top - bottom).max(120.0),
                ],
            );
            self.view.pan[1] += top;
        } else {
            self.view = Viewport::default();
        }
    }
    fn zoom_center(&mut self, factor: f32) {
        self.view.zoom_at(
            [
                self.canvas_rect.width() * 0.5,
                self.canvas_rect.height() * 0.5,
            ],
            factor,
        );
    }
    fn open_text(&mut self, original: Option<Text>, position: Point) {
        let content = original
            .as_ref()
            .map_or_else(String::new, |t| t.content.clone());
        self.text_editor = Some(TextEditor {
            original,
            position,
            content,
            focus: true,
        });
    }
    fn commit_text(&mut self, ctx: &egui::Context) {
        let Some(editor) = self.text_editor.take() else {
            return;
        };
        if editor.content.trim().is_empty() {
            return;
        }
        let writable = editor
            .original
            .as_ref()
            .and_then(|t| t.meta.layer_id.as_deref())
            .or_else(|| self.workspace.document.writable_layer());
        let layer = match writable {
            Some(id) => id.to_string(),
            None => {
                self.notice = "当前图层不可写。".into();
                self.text_editor = Some(editor);
                return;
            }
        };
        let mut text = editor.original.clone().unwrap_or(Text {
            meta: Metadata::new(&layer),
            x: editor.position[0],
            y: editor.position[1],
            width: 600.0,
            height: self.font_size * 1.4,
            content: String::new(),
            font_size: self.font_size,
            color: render::color_hex(self.ink),
            extra: Extras::new(),
        });
        text.content = editor.content;
        text.extra.remove("originalContent");
        text.extra.remove("autoResize");
        let galley = ctx.fonts_mut(|fonts| {
            fonts.layout(
                text.content.clone(),
                egui::FontId::proportional(text.font_size),
                render::color(&text.color),
                600.0,
            )
        });
        text.width = galley.size().x.max(4.0).ceil() + 2.0;
        text.height = galley.size().y.max(text.font_size).ceil();
        let id = text.meta.id.clone();
        if editor.original.is_some() {
            self.workspace.edit(|doc| {
                if let Some(element) = doc.elements.iter_mut().find(|e| e.meta().id == id) {
                    *element = Element::Text(text);
                }
            });
        } else {
            let result = self.workspace.add(Element::Text(text));
            self.result(result, "");
        }
        self.workspace.selected = HashSet::from([id]);
    }
    fn show_window(&mut self, ctx: &egui::Context) {
        if self.floating_pen.enabled && !self.floating_pen.collapsed && self.pen_mouse() {
            self.floating_pen.collapsed = true;
        }
        self.hidden = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
    fn hide_window(&mut self, ctx: &egui::Context) {
        if self.floating_pen.enabled || self.desktop.as_ref().is_some_and(Desktop::can_hide) {
            self.finish_gesture();
            if self.checkpoint() {
                self.hidden = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }
    }
    /// Dispatch a native command from the tray, hotkeys, or an embedding application.
    pub fn handle_desktop_action(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::Show => self.show_window(ctx),
            Action::Toggle => {
                if self.hidden {
                    self.show_window(ctx)
                } else {
                    self.hide_window(ctx)
                }
            }
            Action::Quit => self.closing = true,
            Action::Annotations => self.toggle_annotations(),
            Action::Passthrough => self.toggle_passthrough(),
            Action::Floating => self.toggle_floating_pen(),
        }
    }
}
impl eframe::App for MindNotesApp {
    fn on_exit(&mut self) {
        self.finish_gesture();
        self.save_now();
        for o in &mut self.overlays {
            o.app.finish_gesture();
            o.app.save_now();
        }
    }
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.last_display_poll.elapsed() >= Duration::from_secs(2) {
            if let Some(window) = frame.winit_window() {
                self.refresh_displays(window);
            }
            self.last_display_poll = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(2));
        let actions = self
            .desktop
            .as_ref()
            .map_or_else(Vec::new, Desktop::actions);
        for action in actions {
            self.handle_desktop_action(action, ctx);
        }
        if (ctx.input(|i| i.viewport().close_requested()) || self.closing) && !self.allow_exit {
            self.closing = false;
            self.finish_gesture();
            if self.text_editor.is_some() || self.rename.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.show_window(ctx);
                self.notice = "请先完成或取消当前编辑。".into();
            } else {
                let board_saved = self.save_now();
                let overlays_saved = self.checkpoint_overlays();
                if board_saved && overlays_saved {
                    self.allow_exit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.exit_prompt = !board_saved;
                    if !overlays_saved {
                        self.notice =
                            "屏幕批注尚未保存，请在批注画布完成编辑或导出后重试退出。".into();
                    }
                    self.show_window(ctx);
                }
            }
        }
        let interval = if self.save_error.is_some() {
            Duration::from_secs(5)
        } else {
            Duration::from_secs(1)
        };
        if self.workspace.dirty()
            && self.gesture.is_none()
            && self.last_save_attempt.elapsed() >= interval
        {
            self.save_now();
        }
        if self.workspace.dirty() {
            ctx.request_repaint_after(interval);
        }
        if self.hidden && (self.floating_pen.enabled || !self.overlays.is_empty()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keyboard(&ctx);
        self.chrome(ui);
        self.canvas(ui);
        self.canvas_hud(&ctx);
        self.dialogs(&ctx);
        self.advanced_dialogs(&ctx);
        self.settings_dialog(&ctx);
        self.overlay_windows(&ctx);
        let title = format!(
            "{}{} · MindNotes",
            if self.workspace.dirty() { "* " } else { "" },
            self.workspace.document.title
        );
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }
}
fn safe_filename(title: &str) -> String {
    let name: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '-'
            } else {
                c
            }
        })
        .take(80)
        .collect();
    let name = name.trim().trim_end_matches(['.', ' ']);
    if name.is_empty() {
        "MindNotes".into()
    } else {
        name.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, PointerButton, RawInput};
    #[test]
    fn imported_preferences_update_active_tools_and_survive_saving() {
        let dir = std::env::temp_dir().join(format!("mindnotes-settings-{}", new_id()));
        let store = Store::new(dir.join("board.json"));
        let mut app = MindNotesApp::from_document(Document::default(), Some(store), String::new());
        app.apply_preferences(crate::preferences::Preferences {
            brush: "watercolor".into(),
            color: "#123456".into(),
            size: 17.0,
            font_size: 42.0,
            grid_snap: true,
            ..Default::default()
        });
        app.save_preferences();
        let saved = crate::preferences::Preferences::load(&dir.join("preferences.json")).unwrap();
        assert_eq!(app.brush, "watercolor");
        assert_eq!(saved.color, "#123456");
        assert_eq!(saved.size, 17.0);
        assert!(app.grid_snap);
        app.preferences_read_only = true;
        storage::atomic_write(&dir.join("preferences.json"), b"broken original").unwrap();
        app.save_preferences();
        assert_eq!(
            std::fs::read(dir.join("preferences.json")).unwrap(),
            b"broken original"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn image_paste_event_preserves_pixels_and_rejects_oversize() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        frame(&mut app, &ctx, vec![], false);
        let image = egui::ColorImage::new([2, 2], vec![Color32::from_rgb(12, 34, 56); 4]);
        frame(
            &mut app,
            &ctx,
            vec![Event::PasteImage(std::sync::Arc::new(image))],
            false,
        );
        let Element::Image(picture) = &app.workspace.document.elements[0] else {
            panic!()
        };
        let decoded = render::decode_image(&picture.data_url).unwrap();
        assert_eq!(decoded.pixels()[0], Color32::from_rgb(12, 34, 56));
        assert!(app.paste_image(100_000, 100_000, vec![]).is_err());
        assert_eq!(app.workspace.document.elements.len(), 1);
    }
    #[test]
    fn remapped_commands_and_alt_keys_do_not_trigger_default_tools() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        app.preferences
            .shortcuts
            .insert("pen".into(), crate::preferences::default_shortcut("Ctrl+K"));
        app.tool = Tool::Select;
        frame(
            &mut app,
            &ctx,
            vec![key(Key::B, Modifiers::NONE), key(Key::B, Modifiers::ALT)],
            false,
        );
        assert_eq!(app.tool, Tool::Select);
        frame(&mut app, &ctx, vec![key(Key::K, Modifiers::CTRL)], false);
        assert_eq!(app.tool, Tool::Pen);
    }
    #[test]
    fn side_button_erase_keeps_tool_and_commits_one_undo() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        let pos = Pos2::new(300.0, 300.0);
        frame(&mut app, &ctx, vec![Event::PointerMoved(pos)], false);
        frame(&mut app, &ctx, vec![pointer(pos, true)], false);
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerMoved(Pos2::new(400.0, 300.0))],
            false,
        );
        frame(
            &mut app,
            &ctx,
            vec![pointer(Pos2::new(400.0, 300.0), false)],
            false,
        );
        let original = app.workspace.document.clone();
        app.preferences.secondary_button = crate::preferences::SecondaryButton::Eraser;
        let start = Pos2::new(350.0, 280.0);
        let end = Pos2::new(350.0, 320.0);
        frame(&mut app, &ctx, vec![Event::PointerMoved(start)], false);
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
            false,
        );
        frame(&mut app, &ctx, vec![Event::PointerMoved(end)], false);
        frame(
            &mut app,
            &ctx,
            vec![Event::PointerButton {
                pos: end,
                button: PointerButton::Secondary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            false,
        );
        assert!(app.gesture.is_none());
        assert_eq!(app.tool, Tool::Pen);
        assert_ne!(app.workspace.document, original);
        app.workspace.undo();
        assert_eq!(app.workspace.document, original);
    }
    fn frame(app: &mut MindNotesApp, ctx: &egui::Context, events: Vec<Event>, discard: bool) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 820.0))),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            app.keyboard(ctx);
            app.chrome(ui);
            app.canvas(ui);
            app.canvas_hud(ctx);
            app.dialogs(ctx);
            if discard && ctx.current_pass_index() == 0 {
                ctx.request_discard("test layout rerun");
            }
        });
        output.textures_delta.clear();
    }
    #[test]
    fn floating_controls_do_not_draw_and_welcome_card_inserts_editable_template() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        frame(&mut app, &ctx, vec![], false);
        frame(&mut app, &ctx, vec![], false);
        let palette = app.canvas_exclusions[0];
        let pos = palette.center();
        frame(&mut app, &ctx, vec![Event::PointerMoved(pos)], false);
        frame(&mut app, &ctx, vec![pointer(pos, true)], false);
        frame(&mut app, &ctx, vec![pointer(pos, false)], false);
        assert!(
            app.workspace.document.elements.is_empty(),
            "clicking floating controls must not leave ink"
        );
        let cards = &app.canvas_exclusions[app.canvas_exclusions.len() - 3..];
        let card = cards[0].center();
        frame(&mut app, &ctx, vec![Event::PointerMoved(card)], false);
        frame(&mut app, &ctx, vec![pointer(card, true)], false);
        frame(&mut app, &ctx, vec![pointer(card, false)], false);
        assert!(
            !app.workspace.document.elements.is_empty(),
            "welcome card must insert a template"
        );
        assert!(
            app.workspace
                .document
                .elements
                .iter()
                .all(|e| !matches!(e, Element::Stroke(_))),
            "card click must not also draw"
        );
        assert!(app.workspace.can_undo());
        app.workspace.undo();
        assert!(
            app.workspace.document.elements.is_empty(),
            "template insertion must be one undoable edit"
        );
    }
    fn pointer(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }
    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }
    #[test]
    fn actual_pointer_events_draw_then_keyboard_undo_redo() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        frame(&mut app, &ctx, vec![], false);
        let start = Pos2::new(300.0, 300.0);
        let end = Pos2::new(450.0, 370.0);
        frame(&mut app, &ctx, vec![Event::PointerMoved(start)], false);
        frame(&mut app, &ctx, vec![pointer(start, true)], false);
        frame(&mut app, &ctx, vec![Event::PointerMoved(end)], false);
        frame(&mut app, &ctx, vec![pointer(end, false)], false);
        assert_eq!(app.workspace.document.elements.len(), 1);
        let Element::Stroke(stroke) = &app.workspace.document.elements[0] else {
            panic!()
        };
        assert_eq!(stroke.points.len(), 2);
        let control = Modifiers {
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };
        frame(&mut app, &ctx, vec![key(Key::Z, control)], false);
        assert!(app.workspace.document.elements.is_empty());
        frame(&mut app, &ctx, vec![key(Key::Y, control)], false);
        assert_eq!(app.workspace.document.elements.len(), 1);
    }
    #[test]
    fn one_click_clear_is_undoable_and_keeps_annotation_paper() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        app.workspace.edit(|document| {
            document.elements = crate::templates::create("kanban", "layer-1").unwrap()
        });
        let original = app.workspace.document.clone();
        app.clear_canvas();
        assert!(app.workspace.document.elements.is_empty());
        assert_eq!(app.workspace.document.bg_color, PAPER);
        app.workspace.undo();
        assert_eq!(app.workspace.document, original);

        let mut annotation = MindNotesApp::from_document(Document::default(), None, String::new());
        annotation.annotation = true;
        annotation.workspace.edit(|document| {
            document.bg_color = "#123456".into();
            document.background_style = Background::Grid;
            document.elements = crate::templates::create("kanban", "layer-1").unwrap();
        });
        let paper = annotation.workspace.document.clone();
        annotation.clear_canvas();
        assert!(annotation.workspace.document.elements.is_empty());
        assert_eq!(annotation.workspace.document.bg_color, paper.bg_color);
        assert_eq!(
            annotation.workspace.document.background_style,
            paper.background_style
        );
        annotation.workspace.undo();
        assert_eq!(annotation.workspace.document, paper);
    }
    #[test]
    fn layout_rerun_does_not_duplicate_a_single_click_stroke() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        let point = Pos2::new(300.0, 300.0);
        frame(&mut app, &ctx, vec![], false);
        frame(&mut app, &ctx, vec![Event::PointerMoved(point)], false);
        frame(
            &mut app,
            &ctx,
            vec![pointer(point, true), pointer(point, false)],
            true,
        );
        assert_eq!(app.workspace.document.elements.len(), 1);
    }
    #[test]
    fn escape_cancels_a_live_move_without_committing_it() {
        let ctx = egui::Context::default();
        render::configure(&ctx);
        let mut app = MindNotesApp::from_document(Document::default(), None, String::new());
        let start = Pos2::new(300.0, 300.0);
        let end = Pos2::new(400.0, 320.0);
        frame(&mut app, &ctx, vec![], false);
        frame(&mut app, &ctx, vec![Event::PointerMoved(start)], false);
        frame(
            &mut app,
            &ctx,
            vec![pointer(start, true), pointer(start, false)],
            false,
        );
        let original = app.workspace.document.clone();
        frame(&mut app, &ctx, vec![key(Key::V, Modifiers::NONE)], false);
        frame(&mut app, &ctx, vec![pointer(start, true)], false);
        frame(&mut app, &ctx, vec![Event::PointerMoved(end)], false);
        assert_ne!(app.workspace.document, original);
        frame(
            &mut app,
            &ctx,
            vec![key(Key::Escape, Modifiers::NONE)],
            false,
        );
        assert_eq!(app.workspace.document, original);
    }
}
