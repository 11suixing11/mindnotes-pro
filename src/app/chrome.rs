use super::*;
use crate::ui::{self as design, Icon, Palette};
use eframe::egui::{Align, Button, Layout, RichText, Stroke, Vec2};
impl MindNotesApp {
    pub(super) fn chrome(&mut self, ui: &mut egui::Ui) {
        let p = Palette::new(self.preferences.dark);
        let enabled = !self.modal_open();
        if self.annotation {
            egui::Panel::top("annotation-tools")
                .frame(
                    egui::Frame::new()
                        .fill(p.surface)
                        .inner_margin(egui::Margin::symmetric(12, 6)),
                )
                .show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            self.tool_strip(ui, p, 32.0);
                            design::divider(ui, p);
                            self.color_controls(ui, p, true);
                            self.size_control(ui, p);
                            self.history_buttons(ui, p);
                            if design::icon_button(
                                ui,
                                Icon::Trash,
                                "一键清屏本屏笔迹 · 可撤销",
                                false,
                                p,
                            )
                            .clicked()
                            {
                                self.clear_canvas();
                            }
                            let more = design::icon_button(ui, Icon::More, "更多操作", false, p);
                            egui::Popup::menu(&more).show(|ui| {
                                self.file_actions(ui);
                                ui.separator();
                                self.more_actions(ui);
                            });
                        });
                    });
                });
            return;
        }
        egui::Panel::top("document-header")
            .exact_size(65.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bar)
                    .inner_margin(egui::Margin::symmetric(22, 12)),
            )
            .show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    ui.horizontal_centered(|ui| {
                        let (mark, _) =
                            ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::hover());
                        ui.painter().rect_filled(mark, 9.0, p.accent);
                        Icon::App.paint(ui.painter(), mark.shrink(7.0), Color32::WHITE);
                        ui.add_space(5.0);
                        let title = self.workspace.document.title.clone();
                        let title_width = if ui.available_width() < 900.0 {
                            180.0
                        } else {
                            270.0
                        };
                        let response = ui
                            .allocate_ui_with_layout(
                                egui::vec2(title_width, 39.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = 2.0;
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&title).size(14.0).strong(),
                                            )
                                            .truncate(),
                                        );
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(10.0),
                                            egui::Sense::hover(),
                                        );
                                        Icon::Chevron.paint(ui.painter(), rect, p.secondary);
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "MindNotes  ·  {}",
                                            self.save_status()
                                        ))
                                        .size(11.0)
                                        .color(p.secondary),
                                    );
                                },
                            )
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_text("白板文件与备份");
                        egui::Popup::menu(&response).show(|ui| self.file_actions(ui));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let more = design::icon_button(ui, Icon::More, "更多操作", false, p);
                            egui::Popup::menu(&more).show(|ui| self.more_actions(ui));
                            let export = design::pill(ui, Some(Icon::Export), "导出", true, p);
                            egui::Popup::menu(&export).show(|ui| {
                                ui.set_min_width(190.0);
                                ui.label(RichText::new("分享你的想法").small().color(p.secondary));
                                self.export_menu_contents(ui);
                                if ui.button("SVG 矢量图…").clicked() {
                                    self.export_svg();
                                    ui.close();
                                }
                                if ui.button("JSON 可编辑备份…").clicked() {
                                    self.export_json();
                                    ui.close();
                                }
                            });
                            let desktop = design::icon_button(
                                ui,
                                Icon::Monitor,
                                "桌面批注",
                                !self.overlays.is_empty(),
                                p,
                            );
                            egui::Popup::menu(&desktop).show(|ui| self.desktop_menu_contents(ui));
                            let layers = design::icon_button(ui, Icon::Layers, "图层", false, p);
                            egui::Popup::menu(&layers).show(|ui| self.layers_menu_contents(ui));
                            let add = design::icon_button(ui, Icon::Plus, "插入", false, p);
                            egui::Popup::menu(&add).show(|ui| {
                                if ui.button("图片…").clicked() {
                                    self.insert_image_dialog();
                                    ui.close();
                                }
                                ui.separator();
                                self.insert_menu_contents(ui);
                            });
                            design::divider(ui, p);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                self.history_buttons(ui, p)
                            });
                            if design::icon_button(
                                ui,
                                Icon::Trash,
                                "一键清屏画布 · 可撤销",
                                false,
                                p,
                            )
                            .clicked()
                            {
                                self.clear_canvas();
                            }
                        });
                    });
                });
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        rect.left_bottom() + egui::vec2(-22.0, 12.0),
                        rect.right_bottom() + egui::vec2(22.0, 12.0),
                    ],
                    Stroke::new(1.0, p.border),
                );
            });
    }
    pub(super) fn canvas_hud(&mut self, ctx: &egui::Context) {
        if self.annotation {
            return;
        }
        let p = Palette::new(self.preferences.dark);
        let enabled = !self.modal_open();
        let mut exclusions = vec![];
        let top = egui::Area::new(egui::Id::unique("drawing-palette"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, 82.0])
            .order(egui::Order::Middle)
            .movable(false)
            .show(ctx, |ui| {
                design::surface(p).show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            self.tool_strip(ui, p, 39.0);
                        });
                    });
                });
            });
        exclusions.push(top.response.rect);
        let bottom = egui::Area::new(egui::Id::unique("tool-options"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -24.0])
            .order(egui::Order::Middle)
            .movable(false)
            .show(ctx, |ui| {
                design::surface(p).show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            self.context_controls(ui, p);
                        });
                    });
                });
            });
        exclusions.push(bottom.response.rect);
        let zoom = egui::Area::new(egui::Id::unique("zoom-controls"))
            .anchor(egui::Align2::RIGHT_BOTTOM, [-22.0, -24.0])
            .order(egui::Order::Middle)
            .movable(false)
            .show(ctx, |ui| {
                design::surface(p).show(ui, |ui| {
                    ui.add_enabled_ui(enabled, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            if design::icon_button_size(ui, Icon::Minus, "缩小", false, p, 28.0)
                                .clicked()
                            {
                                self.zoom_center(1.0 / 1.2);
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(format!("{:.0}%", self.view.zoom * 100.0))
                                            .size(12.0),
                                    )
                                    .frame(false)
                                    .min_size(egui::vec2(46.0, 28.0)),
                                )
                                .on_hover_text("恢复为 100%")
                                .clicked()
                            {
                                self.view = Viewport::default();
                            }
                            if design::icon_button_size(ui, Icon::Plus, "放大", false, p, 28.0)
                                .clicked()
                            {
                                self.zoom_center(1.2);
                            }
                            design::divider(ui, p);
                            if design::icon_button_size(
                                ui,
                                Icon::Fit,
                                "适应全部内容 · F",
                                false,
                                p,
                                28.0,
                            )
                            .clicked()
                            {
                                self.fit_content();
                            }
                        });
                    });
                });
            });
        exclusions.push(zoom.response.rect);
        let status = egui::Area::new(egui::Id::unique("canvas-status"))
            .anchor(egui::Align2::LEFT_BOTTOM, [24.0, -34.0])
            .order(egui::Order::Middle)
            .movable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let count = self.workspace.document.elements.len();
                    ui.label(
                        RichText::new(format!("{count} 个元素"))
                            .size(11.0)
                            .color(p.secondary),
                    );
                    if self.save_error.is_some() || self.store.is_none() {
                        ui.label(
                            RichText::new("保存异常")
                                .size(11.0)
                                .color(Color32::from_rgb(210, 64, 64)),
                        )
                        .on_hover_text(self.save_error.as_deref().unwrap_or(&self.notice));
                    }
                });
            });
        exclusions.push(status.response.rect);
        if !self.notice.is_empty() {
            let notice = egui::Area::new(egui::Id::unique("notice"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -90.0])
                .order(egui::Order::Middle)
                .movable(false)
                .show(ctx, |ui| {
                    design::surface(p).show(ui, |ui| {
                        ui.set_max_width(540.0);
                        ui.label(RichText::new(&self.notice).size(12.0).color(p.secondary));
                    });
                });
            exclusions.push(notice.response.rect);
        }
        if self.workspace.document.elements.is_empty()
            && self.workspace.document.background_image.is_none()
            && self.gesture.is_none()
            && enabled
        {
            exclusions.extend(self.welcome(ctx, p));
        }
        self.canvas_exclusions = exclusions;
    }
    fn tool_strip(&mut self, ui: &mut egui::Ui, p: Palette, side: f32) {
        for (index, tool) in [
            Tool::Select,
            Tool::Pan,
            Tool::Pen,
            Tool::Eraser,
            Tool::Text,
            Tool::Rectangle,
            Tool::Circle,
            Tool::Line,
            Tool::Arrow,
        ]
        .into_iter()
        .enumerate()
        {
            if index == 2 || index == 4 || index == 5 {
                design::divider(ui, p);
            }
            let id = match tool {
                Tool::Select => "select",
                Tool::Pen => "pen",
                Tool::Eraser => "eraser",
                Tool::Pan => "pan",
                Tool::Text => "text",
                Tool::Rectangle => "rectangle",
                Tool::Circle => "circle",
                Tool::Line => "line",
                Tool::Arrow => "arrow",
            };
            let key = self
                .preferences
                .binding(id)
                .map(|s| s.label())
                .unwrap_or_default();
            if design::icon_button_size(
                ui,
                Self::tool_icon(tool),
                &format!("{}  {key}", tool.name()),
                self.tool == tool,
                p,
                side,
            )
            .clicked()
            {
                self.set_tool(tool);
            }
        }
    }
    fn tool_icon(tool: Tool) -> Icon {
        match tool {
            Tool::Select => Icon::Select,
            Tool::Pen => Icon::Pen,
            Tool::Eraser => Icon::Eraser,
            Tool::Pan => Icon::Hand,
            Tool::Text => Icon::Text,
            Tool::Rectangle => Icon::Rectangle,
            Tool::Circle => Icon::Circle,
            Tool::Line => Icon::Line,
            Tool::Arrow => Icon::Arrow,
        }
    }
    fn history_buttons(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.add_enabled_ui(self.workspace.can_undo(), |ui| {
            if design::icon_button(ui, Icon::Undo, "撤销 · Ctrl+Z", false, p).clicked() {
                self.finish_gesture();
                self.workspace.undo();
            }
        });
        ui.add_enabled_ui(self.workspace.can_redo(), |ui| {
            if design::icon_button(ui, Icon::Redo, "重做 · Ctrl+Y", false, p).clicked() {
                self.finish_gesture();
                self.workspace.redo();
            }
        });
    }
    pub(super) fn save_status(&self) -> &'static str {
        if self.save_error.is_some() || self.store.is_none() {
            "保存异常"
        } else if self.workspace.dirty() {
            "正在保存…"
        } else {
            "已保存到本机"
        }
    }
    fn context_controls(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.add_space(4.0);
        if self.tool == Tool::Pan {
            ui.label(RichText::new("平移画布").color(p.secondary));
            design::divider(ui, p);
            ui.label(
                RichText::new("拖动探索 · 滚轮缩放")
                    .size(12.0)
                    .color(p.muted),
            );
        } else if self.tool == Tool::Select {
            let count = self.workspace.selected.len();
            ui.label(
                RichText::new(if count == 0 {
                    "选择与整理".into()
                } else {
                    format!("已选 {count} 项")
                })
                .color(p.secondary),
            );
            if count > 0 {
                design::divider(ui, p);
                self.color_controls(ui, p, true);
                if design::icon_button(ui, Icon::Check, "应用当前颜色", false, p).clicked() {
                    let ids = self.workspace.selected.clone();
                    let color = render::color_hex(self.ink);
                    self.workspace.edit(|doc| {
                        for e in &mut doc.elements {
                            if ids.contains(&e.meta().id)
                                && let Some(c) = e.color_mut()
                            {
                                *c = color.clone();
                            }
                        }
                    });
                }
                if design::icon_button(ui, Icon::Duplicate, "复制一份 · Ctrl+D", false, p).clicked()
                {
                    let r = self.workspace.duplicate_selection();
                    self.result(r, "");
                }
                if design::icon_button(ui, Icon::Trash, "删除", false, p).clicked() {
                    self.workspace.delete_selection();
                }
            } else {
                design::divider(ui, p);
                ui.label(
                    RichText::new("框选内容，或按 Shift 多选")
                        .size(12.0)
                        .color(p.muted),
                );
            }
        } else {
            ui.label(
                RichText::new(self.tool.name())
                    .size(12.0)
                    .color(p.secondary),
            );
            design::divider(ui, p);
            if self.tool != Tool::Eraser {
                self.color_controls(ui, p, self.canvas_rect.width() < 1040.0);
                design::divider(ui, p);
            }
            self.size_control(ui, p);
            if self.tool == Tool::Pen {
                let label = crate::brushes::PRESETS
                    .iter()
                    .find(|v| v.0 == self.brush)
                    .map_or("钢笔", |v| v.1);
                let button = design::pill(ui, None, label, false, p);
                egui::Popup::menu(&button).show(|ui| {
                    for (id, label) in crate::brushes::PRESETS {
                        if ui.selectable_label(self.brush == id, label).clicked() {
                            self.brush = id.into();
                            ui.close();
                        }
                    }
                });
            }
            if matches!(self.tool, Tool::Rectangle | Tool::Circle) {
                ui.checkbox(&mut self.fill, "填充");
            }
            if self.tool == Tool::Eraser {
                ui.checkbox(&mut self.partial_eraser, "局部擦除");
            }
        }
        design::divider(ui, p);
        let options = design::icon_button(ui, Icon::Settings, "工具设置", self.grid_snap, p);
        egui::Popup::menu(&options).show(|ui| {
            ui.checkbox(&mut self.grid_snap, "网格吸附");
            ui.checkbox(&mut self.preferences.pressure, "使用设备压感");
            if ui.button("所有设置…").clicked() {
                self.settings_open = true;
                ui.close();
            }
        });
    }
    fn color_controls(&mut self, ui: &mut egui::Ui, p: Palette, compact: bool) {
        let colors = if compact {
            &["#2b241d", "#007aff", "#e36e70", "#90b888"][..]
        } else {
            &[
                "#2b241d", "#007aff", "#e36e70", "#d0b888", "#90b888", "#b8a0d0",
            ][..]
        };
        for hex in colors {
            let ink = render::color(hex);
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(24.0, 32.0), egui::Sense::click());
            let selected = self.ink == ink;
            if selected {
                ui.painter()
                    .circle_stroke(rect.center(), 10.0, Stroke::new(1.5, p.accent));
            }
            ui.painter()
                .circle_filled(rect.center(), if selected { 6.5 } else { 7.0 }, ink);
            if response.on_hover_text(*hex).clicked() {
                self.ink = ink;
            }
        }
        ui.color_edit_button_srgba(&mut self.ink)
            .on_hover_text("自定义颜色");
    }
    fn size_control(&mut self, ui: &mut egui::Ui, p: Palette) {
        let value = match self.tool {
            Tool::Text => self.font_size,
            Tool::Eraser => self.eraser_radius,
            _ => self.size,
        };
        let button = design::pill(ui, None, &format!("{value:.0} pt"), false, p);
        egui::Popup::menu(&button).show(|ui| {
            ui.set_min_width(210.0);
            match self.tool {
                Tool::Text => {
                    ui.label("文字大小");
                    ui.add(egui::Slider::new(&mut self.font_size, 12.0..=96.0).suffix(" pt"));
                }
                Tool::Eraser => {
                    ui.label("橡皮半径");
                    ui.add(egui::Slider::new(&mut self.eraser_radius, 4.0..=48.0).suffix(" pt"));
                }
                _ => {
                    ui.label("笔画粗细");
                    ui.add(egui::Slider::new(&mut self.size, 1.0..=32.0).suffix(" pt"));
                }
            }
        });
    }
    pub(super) fn file_actions(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(210.0);
        if ui.button("重命名白板…").clicked() {
            self.rename = Some(self.workspace.document.title.clone());
            ui.close();
        }
        if ui.button("立即保存          Ctrl+S").clicked() {
            self.finish_gesture();
            self.save_now();
            ui.close();
        }
        ui.separator();
        if ui.button("导入 JSON…").clicked() {
            self.import_dialog();
            ui.close();
        }
        if ui.button("导出 JSON 备份…").clicked() {
            self.export_json();
            ui.close();
        }
        ui.menu_button("导出图片与文档", |ui| {
            self.export_menu_contents(ui);
            if ui.button("SVG 矢量图…").clicked() {
                self.export_svg();
                ui.close();
            }
        });
        ui.separator();
        if ui.button("清空画布…").clicked() {
            self.finish_gesture();
            self.confirm_clear = true;
            ui.close();
        }
        if ui.button("保存并退出").clicked() {
            self.closing = true;
            ui.ctx().request_repaint();
            ui.close();
        }
    }
    fn more_actions(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(200.0);
        self.paper_menu(ui);
        self.layers_menu(ui);
        self.advanced_menu(ui);
        ui.menu_button("插入", |ui| {
            if ui.button("图片…").clicked() {
                self.insert_image_dialog();
                ui.close();
            }
            self.insert_menu_contents(ui);
        });
        ui.separator();
        if ui.checkbox(&mut self.on_top, "窗口置顶").changed() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::WindowLevel(if self.on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                }));
        }
        if ui.button("设置与快捷键…").clicked() {
            self.settings_open = true;
            ui.close();
        }
        if ui.button("使用帮助").clicked() {
            self.help = true;
            ui.close();
        }
        if self.desktop.as_ref().is_some_and(Desktop::can_hide) && ui.button("收起到托盘").clicked()
        {
            self.hide_window(ui.ctx());
            ui.close();
        }
    }
    fn paper_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("画纸", |ui| {
            for (style, label) in Background::ALL {
                if ui
                    .selectable_label(self.workspace.document.background_style == style, label)
                    .clicked()
                {
                    self.workspace.edit(|d| d.background_style = style);
                    ui.close();
                }
            }
            ui.separator();
            for (hex, label) in [
                (PAPER, "暖白"),
                ("#ffffff", "纯白"),
                ("#f5ecd8", "米黄"),
                ("#171411", "深色"),
                ("transparent", "透明"),
            ] {
                if ui.button(label).clicked() {
                    self.workspace.edit(|d| d.bg_color = hex.into());
                    ui.close();
                }
            }
            if !self.annotation {
                ui.separator();
                if ui.button("选择背景图片…").clicked() {
                    self.background_image_dialog();
                    ui.close();
                }
                if let Some(background) = self.workspace.document.background_image.clone() {
                    for (fit, label) in [("cover", "单张背景"), ("tile", "平铺背景")] {
                        if ui.selectable_label(background.fit == fit, label).clicked() {
                            self.workspace.edit(|d| {
                                if let Some(bg) = &mut d.background_image {
                                    bg.fit = fit.into();
                                }
                            });
                            ui.close();
                        }
                    }
                    if ui.button("移除背景图片").clicked() {
                        self.workspace.edit(|d| d.background_image = None);
                        self.images.clear();
                        ui.close();
                    }
                }
            }
        });
    }
    fn layers_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("图层", |ui| self.layers_menu_contents(ui));
    }
    pub(super) fn layers_menu_contents(&mut self, ui: &mut egui::Ui) {
        let layers = self.workspace.document.layers.clone();
        for layer in layers.iter().rev() {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        self.workspace.document.active_layer_id == layer.id,
                        &layer.name,
                    )
                    .clicked()
                {
                    self.workspace
                        .edit(|d| d.active_layer_id = layer.id.clone());
                }
                let mut visible = layer.visible;
                let mut locked = layer.locked;
                if ui.checkbox(&mut visible, "显示").changed() {
                    self.workspace.edit(|d| {
                        if let Some(l) = d.layers.iter_mut().find(|l| l.id == layer.id) {
                            l.visible = visible;
                        }
                    });
                }
                if ui.checkbox(&mut locked, "锁定").changed() {
                    self.workspace.edit(|d| {
                        if let Some(l) = d.layers.iter_mut().find(|l| l.id == layer.id) {
                            l.locked = locked;
                        }
                    });
                }
                if ui.small_button("↑").clicked() {
                    self.workspace.move_layer(&layer.id, true);
                }
                if ui.small_button("↓").clicked() {
                    self.workspace.move_layer(&layer.id, false);
                }
                if ui
                    .add_enabled(layers.len() > 1, egui::Button::new("移除").small())
                    .on_hover_text("移除图层，保留元素并移入其他图层")
                    .clicked()
                {
                    self.workspace.delete_layer(&layer.id);
                }
            });
        }
        if ui
            .add_enabled(layers.len() < 500, Button::new("+ 添加图层"))
            .clicked()
        {
            let id = new_id();
            let name = format!("图层 {}", layers.len() + 1);
            let order = layers
                .iter()
                .map(|l| l.order)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            self.workspace.edit(|d| {
                d.layers.push(Layer {
                    id: id.clone(),
                    name,
                    order,
                    ..Layer::default()
                });
                d.active_layer_id = id;
            });
        }
    }
    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        if let Some(editor) = &mut self.text_editor {
            let mut open = true;
            let mut accept = false;
            let mut cancel = false;
            egui::Window::new("编辑文字")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("输入内容，Ctrl+Enter 完成；Esc 取消");
                    let response = ui.add_sized(
                        [460.0, 150.0],
                        egui::TextEdit::multiline(&mut editor.content).char_limit(100_000),
                    );
                    if editor.focus {
                        response.request_focus();
                        editor.focus = false;
                    }
                    ui.horizontal(|ui| {
                        accept = ui.button("完成").clicked();
                        cancel = ui.button("取消").clicked();
                    });
                });
            accept |= ctx
                .input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(Key::Enter));
            cancel |= ctx.input(|i| i.key_pressed(Key::Escape));
            if accept {
                self.commit_text(ctx);
            } else if cancel || !open {
                self.text_editor = None;
            }
        }
        if let Some(name) = &mut self.rename {
            let mut open = true;
            let mut accept = false;
            let mut cancel = false;
            egui::Window::new("重命名白板")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.add(egui::TextEdit::singleline(name).char_limit(128));
                    ui.horizontal(|ui| {
                        accept = ui.button("确定").clicked();
                        cancel = ui.button("取消").clicked();
                    });
                });
            accept |= ctx.input(|i| i.key_pressed(Key::Enter));
            cancel |= ctx.input(|i| i.key_pressed(Key::Escape));
            if accept {
                let name = self.rename.take().unwrap();
                if !name.trim().is_empty() {
                    self.workspace.edit(|d| d.title = name.trim().into());
                }
            } else if cancel || !open {
                self.rename = None;
            }
        }
        if self.confirm_clear {
            let mut open = true;
            let mut clear = false;
            let mut cancel = false;
            egui::Window::new("清空画布")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("清空所有图层的内容并恢复默认画纸？\n此操作可以撤销。");
                    ui.horizontal(|ui| {
                        clear = ui.button("清空").clicked();
                        cancel = ui.button("取消").clicked();
                    });
                });
            if clear {
                self.clear_canvas();
            }
            if !open || cancel || ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.confirm_clear = false;
            }
        }
        if self.exit_prompt {
            let mut open = true;
            let mut retry = false;
            let mut export = false;
            let mut discard = false;
            egui::Window::new("修改尚未保存")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_max_width(480.0);
                    ui.label(self.save_error.as_deref().unwrap_or("无法自动保存修改。"));
                    ui.horizontal_wrapped(|ui| {
                        retry = ui.button("重试并退出").clicked();
                        export = ui.button("导出 JSON…").clicked();
                        discard = ui.button("放弃修改并退出").clicked();
                    });
                });
            if retry {
                self.closing = true;
                self.exit_prompt = false;
                ctx.request_repaint();
            }
            if export {
                self.export_json();
            }
            if discard {
                self.allow_exit = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if !open {
                self.exit_prompt = false;
            }
        }
        if self.help {
            egui::Window::new("使用帮助").open(&mut self.help).default_width(520.0).show(ctx, |ui| {
                ui.label("拖动空白框选；Shift 点击多选；双击文字编辑。选区四周可缩放，上方圆柄旋转；Shift 保持比例或按角度吸附。");
                ui.label("空格拖动 / 中键平移；滚轮缩放。右键或笔侧键动作可在设置中选择。");
                ui.label("Tab 添加导图子主题，Enter 添加同级主题；插入菜单可整理导图或粘贴 Mermaid 文本。");
                ui.label("右上角显示器图标选择屏幕并开启批注。Ctrl+Alt+P 切换穿透，独立悬浮栏始终可以恢复编辑。每屏内容分别保存在本机。");
                ui.label("Ctrl+Alt+M 显示 / 收起白板；Ctrl+Alt+D 开关桌面批注；托盘菜单提供同样入口。");
                ui.separator();
                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    egui::Grid::new("shortcut-help").num_columns(2).striped(true).show(ui, |ui| {
                        for (id, label, _) in crate::preferences::ACTIONS { ui.label(label); ui.label(self.preferences.binding(id).unwrap().label()); ui.end_row(); }
                    });
                });
                ui.separator();
                ui.label("导入 / 导出兼容 MindNotes Pro v4/v5 JSON。PNG、JPEG、PDF 和 SVG 按全文档导出；在设置中选择是否包含画纸。桌面批注导出只含笔迹，JPEG / PDF 用白底。");
                if let Some(desktop) = &self.desktop { for warning in &desktop.warnings { ui.colored_label(render::ACCENT, warning); } }
                if self.images.error_count() > 0 { ui.colored_label(render::ACCENT, format!("{} 张图片暂无法预览，原始数据仍保留。", self.images.error_count())); }
            });
        }
    }
}
