use super::*;
use crate::preferences::{self, Preferences, Shortcut};
impl MindNotesApp {
    pub(super) fn apply_preferences(&mut self, preferences: Preferences) {
        self.brush = preferences.brush.clone();
        self.ink = render::color(&preferences.color);
        self.size = preferences.size;
        self.font_size = preferences.font_size;
        self.partial_eraser = preferences.partial_eraser;
        self.grid_snap = preferences.grid_snap;
        self.preferences = preferences;
    }
    pub(super) fn preferences_path(&self) -> Option<PathBuf> {
        self.store
            .as_ref()
            .and_then(|s| s.path.parent())
            .map(|p| p.join("preferences.json"))
    }
    pub(super) fn save_preferences(&mut self) {
        self.preferences.brush = self.brush.clone();
        self.preferences.color = render::color_hex(self.ink);
        self.preferences.size = self.size;
        self.preferences.font_size = self.font_size;
        self.preferences.partial_eraser = self.partial_eraser;
        self.preferences.grid_snap = self.grid_snap;
        if self.annotation || self.preferences_read_only {
            return;
        }
        if self.saved_preferences.as_ref() != Some(&self.preferences)
            && let Some(path) = self.preferences_path()
        {
            match self.preferences.save(&path) {
                Ok(()) => self.saved_preferences = Some(self.preferences.clone()),
                Err(e) => self.notice = format!("设置保存失败：{e}"),
            }
        }
    }
    pub(super) fn settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let mut changed = false;
        if let Some(action) = self.record_shortcut.clone() {
            for event in ctx.input(|i| i.events.clone()) {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                {
                    if key == Key::Escape {
                        self.record_shortcut = None;
                        break;
                    }
                    if [Key::Tab, Key::Space].contains(&key) {
                        continue;
                    }
                    let binding = Shortcut {
                        key: key.name().into(),
                        ctrl: modifiers.ctrl || modifiers.command,
                        shift: modifiers.shift,
                        alt: modifiers.alt,
                    };
                    let mut candidate = self.preferences.clone();
                    candidate.shortcuts.insert(action.clone(), binding);
                    match candidate.validate() {
                        Err(e) => self.notice = e,
                        Ok(()) => {
                            self.preferences = candidate;
                            changed = true;
                            self.record_shortcut = None;
                        }
                    }
                    break;
                }
            }
        }
        egui::Window::new("设置与快捷键")
            .open(&mut open)
            .default_width(570.0)
            .show(ctx, |ui| {
                changed |= ui
                    .checkbox(&mut self.preferences.dark, "深色界面")
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.preferences.touch_draw,
                        "允许单指绘图（双指仍可缩放平移）",
                    )
                    .changed();
                changed |= ui
                    .checkbox(&mut self.preferences.pressure, "使用设备压感")
                    .changed();
                changed |= ui
                    .add_enabled(
                        self.preferences.pressure,
                        egui::Slider::new(&mut self.preferences.pressure_sensitivity, 0.0..=1.0)
                            .text("压力响应（硬 → 软）"),
                    )
                    .changed();
                ui.horizontal(|ui| {
                    ui.label("右键 / 笔侧键");
                    use preferences::SecondaryButton;
                    changed |= ui
                        .selectable_value(
                            &mut self.preferences.secondary_button,
                            SecondaryButton::Pan,
                            "按住平移",
                        )
                        .changed();
                    changed |= ui
                        .selectable_value(
                            &mut self.preferences.secondary_button,
                            SecondaryButton::Eraser,
                            "按住擦除",
                        )
                        .changed();
                    changed |= ui
                        .selectable_value(
                            &mut self.preferences.secondary_button,
                            SecondaryButton::Ignore,
                            "忽略",
                        )
                        .changed();
                });
                changed |= ui
                    .checkbox(
                        &mut self.preferences.export_background,
                        "图片 / SVG / PDF 导出包含画纸（桌面批注始终透明）",
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut self.preferences.smoothing, 0.0..=0.9)
                            .text("笔迹平滑"),
                    )
                    .changed();
                ui.separator();
                if let Some(action) = &self.record_shortcut {
                    ui.colored_label(
                        render::ACCENT,
                        format!("请按下新快捷键：{action}；Esc 取消"),
                    );
                }
                egui::ScrollArea::vertical()
                    .max_height(380.0)
                    .show(ui, |ui| {
                        egui::Grid::new("shortcut-grid")
                            .striped(true)
                            .show(ui, |ui| {
                                for (id, label, default) in preferences::ACTIONS {
                                    let binding =
                                        self.preferences.shortcuts.get(id).cloned().unwrap_or_else(
                                            || preferences::default_shortcut(default),
                                        );
                                    ui.label(label);
                                    if ui.button(binding.label()).clicked() {
                                        self.record_shortcut = Some(id.into());
                                    }
                                    if ui.small_button("恢复").clicked() {
                                        let mut candidate = self.preferences.clone();
                                        candidate.shortcuts.remove(id);
                                        match candidate.validate() {
                                            Ok(()) => {
                                                self.preferences = candidate;
                                                changed = true;
                                            }
                                            Err(e) => self.notice = e,
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                ui.horizontal(|ui| {
                    if ui.button("导出设置…").clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .set_file_name("mindnotes-settings.json")
                            .save_file()
                    {
                        self.save_preferences();
                        let result = self.preferences.save(&path);
                        self.result(result, "设置已导出。");
                    }
                    if ui.button("导入设置…").clicked()
                        && let Some(path) = rfd::FileDialog::new()
                            .add_filter("JSON", &["json"])
                            .pick_file()
                    {
                        match Preferences::load(&path) {
                            Ok(p) => {
                                self.apply_preferences(p);
                                self.preferences_read_only = false;
                                changed = true;
                            }
                            Err(e) => self.notice = e,
                        }
                    }
                    if ui.button("恢复全部快捷键").clicked() {
                        self.preferences.shortcuts.clear();
                        changed = true;
                    }
                });
            });
        self.settings_open = open;
        if !open {
            self.record_shortcut = None;
        }
        if changed {
            self.save_preferences();
            self.apply_theme(ctx);
        }
    }
    pub(super) fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(if self.preferences.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
    }
    pub(super) fn eyedropper(&mut self, ctx: &egui::Context) {
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        let p = self.view.to_world([
            pos.x - self.canvas_rect.left(),
            pos.y - self.canvas_rect.top(),
        ]);
        if let Some(e) = self
            .workspace
            .document
            .render_order()
            .into_iter()
            .rev()
            .find(|e| e.hit_test(p, 5.0 / self.view.zoom))
        {
            match e {
                Element::Stroke(v) => {
                    self.ink = render::color(&v.color);
                    self.size = v.size;
                    self.brush = v.brush.clone();
                }
                Element::Shape(v) => {
                    self.ink = render::color(&v.color);
                    self.size = v.size;
                }
                Element::Text(v) => {
                    self.ink = render::color(&v.color);
                    self.font_size = v.font_size;
                }
                _ => {}
            }
        }
    }
}
