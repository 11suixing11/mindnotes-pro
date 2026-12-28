//! Native transparent canvases and a separate toolbar which stays interactive during passthrough.
use super::*;

#[derive(Clone, Debug)]
pub(super) struct Display {
    pub index: usize,
    pub key: String,
    pub label: String,
    pub selected: bool,
    pub connected: bool,
}
pub(super) struct Overlay {
    pub display: Display,
    pub app: Box<MindNotesApp>,
    pub pass: bool,
}
impl MindNotesApp {
    pub(super) fn refresh_displays(&mut self, window: &winit::window::Window) {
        self.floating_pen.monitors = window
            .available_monitors()
            .map(|m| {
                let scale = m.scale_factor() as f32;
                let pos = m.position();
                let size = m.size();
                Rect::from_min_size(
                    egui::pos2(pos.x as f32 / scale, pos.y as f32 / scale),
                    egui::vec2(size.width as f32 / scale, size.height as f32 / scale),
                )
            })
            .collect();
        let primary = window.primary_monitor();
        let mut displays: Vec<Display> = window
            .available_monitors()
            .enumerate()
            .map(|(index, monitor)| {
                let name = monitor
                    .name()
                    .unwrap_or_else(|| format!("screen-{}", index + 1));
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
                let selected = self.displays.iter().find(|d| d.key == key).map_or_else(
                    || primary.as_ref().map_or(index == 0, |p| p == &monitor),
                    |d| d.selected,
                );
                let size = monitor.size();
                Display {
                    index,
                    key,
                    label: format!(
                        "屏幕 {} · {} · {}×{}",
                        index + 1,
                        name,
                        size.width,
                        size.height
                    ),
                    selected,
                    connected: true,
                }
            })
            .collect();
        for overlay in &mut self.overlays {
            if let Some(display) = displays.iter().find(|d| d.key == overlay.display.key) {
                overlay.display = display.clone();
            } else {
                if overlay.display.connected {
                    overlay.app.checkpoint();
                }
                overlay.display.connected = false;
                let mut display = overlay.display.clone();
                display.label =
                    format!("{}（已断开）", display.label.trim_end_matches("（已断开）"));
                displays.push(display);
            }
        }
        self.displays = displays;
    }
    fn open_annotation(&mut self, display: Display) {
        let path = self
            .store
            .as_ref()
            .map_or_else(Store::default_path, |s| s.path.clone())
            .with_file_name(format!("annotation-{}.json", display.key));
        let store = Store::new(path);
        let mut history = Default::default();
        let (document, notice, store, lock, recovered) = match store.acquire_lock() {
            Ok(lock) => match store.load() {
                Ok(loaded) => {
                    history = loaded.history;
                    (
                        loaded.document,
                        loaded.warning.unwrap_or_default(),
                        Some(store),
                        Some(lock),
                        loaded.recovered,
                    )
                }
                Err(e) => (Document::default(), e, None, Some(lock), false),
            },
            Err(e) => (
                storage::read_document(&store.path).unwrap_or_default(),
                e,
                None,
                None,
                false,
            ),
        };
        let mut app = MindNotesApp::from_document(document, store, notice);
        app.workspace.restore_history(history);
        app._store_lock = lock;
        app.annotation = true;
        app.apply_preferences(self.preferences.clone());
        app.tool = Tool::Pen;
        app.ink = render::color(&self.preferences.floating_pen.color);
        app.brush = self.preferences.floating_pen.brush.clone();
        app.size = self.preferences.floating_pen.size;
        if recovered {
            app.workspace.mark_dirty();
        }
        self.active_overlay = Some(display.key.clone());
        self.overlays.push(Overlay {
            display,
            app: Box::new(app),
            pass: false,
        });
    }
    pub(super) fn apply_annotation_displays(&mut self) {
        let selected: HashSet<_> = self
            .displays
            .iter()
            .filter(|d| d.selected)
            .map(|d| d.key.clone())
            .collect();
        self.close_annotations(|o| !selected.contains(&o.display.key));
        for display in self
            .displays
            .clone()
            .into_iter()
            .filter(|d| d.selected && d.connected)
        {
            if !self.overlays.iter().any(|o| o.display.key == display.key) {
                self.open_annotation(display);
            }
        }
    }
    pub(super) fn close_annotations(&mut self, close: impl Fn(&Overlay) -> bool) {
        let mut remove = HashSet::new();
        for overlay in &mut self.overlays {
            if close(overlay) {
                if overlay.app.checkpoint() {
                    remove.insert(overlay.display.key.clone());
                } else {
                    overlay.app.exit_prompt = true;
                    overlay.pass = false;
                    overlay.app.passthrough = false;
                    self.active_overlay = Some(overlay.display.key.clone());
                    self.notice = format!(
                        "{} 尚未保存，请在该画布中导出或重试。",
                        overlay.display.label
                    );
                }
            }
        }
        self.overlays.retain(|o| !remove.contains(&o.display.key));
        if self
            .active_overlay
            .as_ref()
            .is_none_or(|id| !self.overlays.iter().any(|o| &o.display.key == id))
        {
            self.active_overlay = self.overlays.first().map(|o| o.display.key.clone());
        }
    }
    pub(super) fn toggle_annotations(&mut self) {
        self.finish_gesture();
        self.save_preferences();
        if !self.overlays.is_empty() {
            self.close_annotations(|_| true);
            if self.overlays.is_empty() {
                self.floating_pen.collapsed = true;
            }
        } else {
            self.floating_pen.enabled = true;
            self.floating_pen.collapsed = false;
            self.floating_pen.hide_board = true;
            self.apply_annotation_displays();
            if self.overlays.is_empty() {
                self.notice = "请先选择要批注的显示器。".into();
            }
        }
    }
    pub(super) fn toggle_passthrough(&mut self) {
        let pass = self.overlays.iter().any(|o| !o.pass);
        if pass && !self.checkpoint_overlays() {
            return;
        }
        for overlay in &mut self.overlays {
            overlay.pass = pass;
            overlay.app.passthrough = pass;
        }
        if !pass && !self.overlays.is_empty() {
            self.floating_pen.enabled = true;
            self.floating_pen.collapsed = false;
            self.floating_pen.hide_board = true;
        }
        self.notice = if pass {
            "批注已穿透，悬浮栏或 Ctrl+Alt+P 恢复编辑。"
        } else {
            "批注已恢复编辑。"
        }
        .into();
    }
    pub(super) fn checkpoint_overlays(&mut self) -> bool {
        let mut saved = true;
        for overlay in &mut self.overlays {
            if !overlay.app.checkpoint() {
                saved = false;
                overlay.pass = false;
                overlay.app.passthrough = false;
                overlay.app.exit_prompt = true;
                self.active_overlay = Some(overlay.display.key.clone());
            }
        }
        saved
    }
    pub(super) fn overlay_windows(&mut self, ctx: &egui::Context) {
        self.save_preferences();
        for overlay in &mut self.overlays {
            if overlay.app.preferences != self.preferences {
                overlay.app.preferences = self.preferences.clone();
            }
        }
        let mut close = HashSet::new();
        let mut escape_to_mouse = false;
        for overlay in &mut self.overlays {
            if overlay.app.modal_open() {
                overlay.pass = false;
                overlay.app.passthrough = false;
                self.floating_pen.collapsed = false;
            }
            if !overlay.display.connected || self.floating_pen.collapsed {
                continue;
            }
            let id = egui::ViewportId::from_hash_of(("annotation", &overlay.display.key));
            let builder = egui::ViewportBuilder::default()
                .with_title(format!("MindNotes 桌面批注 · {}", overlay.display.label))
                .with_transparent(true)
                .with_decorations(false)
                .with_fullscreen(true)
                .with_monitor(overlay.display.index)
                .with_window_level(egui::WindowLevel::AlwaysOnTop)
                .with_taskbar(false)
                .with_mouse_passthrough(overlay.pass);
            let templates_before = overlay.app.preferences.templates.clone();
            ctx.show_viewport_immediate(id, builder, |ui, _| {
                let ctx = ui.ctx().clone();
                if ctx.input(|i| i.pointer.any_pressed()) {
                    self.active_overlay = Some(overlay.display.key.clone());
                }
                if ctx.input(|i| i.viewport().close_requested())
                    || overlay.app.closing
                    || overlay.app.allow_exit
                {
                    overlay.app.closing = false;
                    if overlay.app.allow_exit || overlay.app.checkpoint() {
                        close.insert(overlay.display.key.clone());
                    } else {
                        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                        overlay.app.exit_prompt = true;
                    }
                }
                if overlay.app.workspace.dirty() {
                    ctx.request_repaint_after(Duration::from_secs(1));
                    let delay = if overlay.app.save_error.is_some() {
                        5
                    } else {
                        1
                    };
                    if overlay.app.gesture.is_none()
                        && overlay.app.last_save_attempt.elapsed() >= Duration::from_secs(delay)
                    {
                        overlay.app.save_now();
                    }
                }
                if !overlay.pass {
                    overlay.app.keyboard(&ctx);
                    escape_to_mouse |=
                        ctx.input(|i| i.key_pressed(Key::Escape)) && !overlay.app.modal_open();
                }
                overlay.app.canvas(ui);
                overlay.app.dialogs(&ctx);
                overlay.app.advanced_dialogs(&ctx);
                overlay.app.settings_dialog(&ctx);
            });
            if templates_before != overlay.app.preferences.templates {
                self.preferences.templates = overlay.app.preferences.templates.clone();
            }
        }
        self.overlays.retain(|o| !close.contains(&o.display.key));
        if escape_to_mouse {
            self.pen_mouse();
        }
        if self
            .active_overlay
            .as_ref()
            .is_none_or(|key| !self.overlays.iter().any(|o| &o.display.key == key))
        {
            self.active_overlay = self.overlays.first().map(|o| o.display.key.clone());
        }
        self.floating_pen_window(ctx);
    }
    pub(super) fn desktop_menu_contents(&mut self, ui: &mut egui::Ui) {
        if ui.button("悬浮笔 · Ctrl+Alt+W").clicked() {
            self.toggle_floating_pen();
            ui.close();
        }
        ui.separator();
        for display in &mut self.displays {
            ui.add_enabled_ui(display.connected, |ui| {
                ui.checkbox(&mut display.selected, &display.label);
            });
        }
        if !self.overlays.is_empty() && ui.button("应用屏幕选择").clicked() {
            self.apply_annotation_displays();
            ui.close();
        }
        if ui
            .button(if self.overlays.is_empty() {
                "开启所选屏幕批注 Ctrl+Alt+D"
            } else {
                "保存并关闭批注 Ctrl+Alt+D"
            })
            .clicked()
        {
            self.toggle_annotations();
            ui.close();
        }
        if ui
            .add_enabled(
                !self.overlays.is_empty(),
                egui::Button::new("切换点击穿透 Ctrl+Alt+P"),
            )
            .clicked()
        {
            self.toggle_passthrough();
            ui.close();
        }
        ui.weak("每屏独立保存；穿透时悬浮栏仍可操作。");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_screens_checkpoint_even_if_another_screen_fails_and_live_edit_blocks_close() {
        let dir = std::env::temp_dir().join(format!("mindnotes-overlays-{}", new_id()));
        let mut root = MindNotesApp::from_document(Document::default(), None, String::new());
        let mut failed = MindNotesApp::from_document(Document::default(), None, String::new());
        failed.workspace.mark_dirty();
        let mut saved = MindNotesApp::from_document(
            Document::default(),
            Some(Store::new(dir.join("good.json"))),
            String::new(),
        );
        saved.workspace.edit(|d| d.title = "独立屏幕".into());
        for (index, app) in [failed, saved].into_iter().enumerate() {
            root.overlays.push(Overlay {
                display: Display {
                    index,
                    key: index.to_string(),
                    label: index.to_string(),
                    selected: true,
                    connected: true,
                },
                app: Box::new(app),
                pass: false,
            });
        }
        assert!(!root.checkpoint_overlays());
        assert_eq!(
            storage::read_document(&dir.join("good.json"))
                .unwrap()
                .title,
            "独立屏幕"
        );
        assert!(!root.overlays[1].app.workspace.dirty());
        root.overlays[1].app.open_text(None, [1.0, 1.0]);
        assert!(!root.overlays[1].app.checkpoint());
        root.close_annotations(|_| true);
        assert_eq!(
            root.overlays.len(),
            2,
            "failed saves and uncommitted text must keep their windows"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn each_screen_reloads_its_own_document_and_remains_transparent() {
        let dir = std::env::temp_dir().join(format!("mindnotes-screens-{}", new_id()));
        let mut root = MindNotesApp::from_document(
            Document::default(),
            Some(Store::new(dir.join("board.json"))),
            String::new(),
        );
        root.displays = (0..2)
            .map(|index| Display {
                index,
                key: format!("screen-{index}"),
                label: index.to_string(),
                selected: true,
                connected: true,
            })
            .collect();
        root.toggle_annotations();
        for (i, o) in root.overlays.iter_mut().enumerate() {
            o.app.workspace.edit(|d| d.title = format!("屏幕内容{i}"));
        }
        root.toggle_passthrough();
        assert!(root.overlays.iter().all(|o| o.pass));
        root.toggle_annotations();
        assert!(root.overlays.is_empty());
        root.toggle_annotations();
        for (i, o) in root.overlays.iter_mut().enumerate() {
            assert!(o.app.annotation);
            assert_eq!(o.app.workspace.document.title, format!("屏幕内容{i}"));
            assert!(o.app.workspace.can_undo());
            o.app.workspace.undo();
            assert_eq!(o.app.workspace.document.title, Document::default().title);
            o.app.workspace.redo();
            assert_eq!(o.app.workspace.document.title, format!("屏幕内容{i}"));
        }
        root.overlays.clear();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
