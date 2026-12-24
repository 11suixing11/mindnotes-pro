use super::*;
use crate::{export::Format, transforms::Align};
impl MindNotesApp {
    pub(super) fn clear_canvas(&mut self) {
        self.finish_gesture();
        let reset_paper = !self.annotation;
        self.workspace.edit(|document| {
            document.elements.clear();
            if reset_paper {
                document.bg_color = PAPER.into();
                document.background_style = Background::Dots;
                document.background_image = None;
            }
        });
        self.workspace.selected.clear();
        self.images.clear();
        self.confirm_clear = false;
        self.notice = "已清屏，可用 Ctrl+Z 撤销。".into();
    }

    pub(super) fn erase(&mut self, start: Point, end: Point) {
        let radius = self.eraser_radius / self.view.zoom;
        if self.partial_eraser {
            self.workspace.erase_partial(start, end, radius);
        } else {
            self.workspace.erase_between(start, end, radius);
        }
    }
    fn center(&self) -> Point {
        self.view.to_world([
            self.canvas_rect.width() * 0.5,
            self.canvas_rect.height() * 0.5,
        ])
    }
    pub(super) fn copy_selection(&mut self, ctx: &egui::Context) {
        self.finish_gesture();
        let elements = self.workspace.selected_elements();
        if elements.is_empty() {
            return;
        }
        match serde_json::to_string(
            &serde_json::json!({"format":"mindnotes-rs-selection","elements":elements}),
        ) {
            Ok(text) => {
                ctx.copy_text(text);
                self.notice = "已复制所选元素。".into();
            }
            Err(e) => self.notice = e.to_string(),
        }
    }
    pub(super) fn paste_clipboard(&mut self, ctx: &egui::Context) {
        let result = (|| -> Result<(), String> {
            let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
            if let Ok(text) = clipboard.get_text() {
                self.paste_text(&text, ctx);
                return Ok(());
            }
            let image = clipboard.get_image().map_err(|e| e.to_string())?;
            self.paste_image(image.width, image.height, image.bytes.into_owned())?;
            Ok(())
        })();
        if let Err(e) = result {
            self.notice = format!("粘贴失败：{e}");
        }
    }
    pub(super) fn paste_text(&mut self, text: &str, _ctx: &egui::Context) {
        self.finish_gesture();
        if text.len() > MAX_JSON_BYTES as usize {
            self.notice = "剪贴板内容过大".into();
            return;
        }
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(text)
            && value.get("format").and_then(|v| v.as_str()) == Some("mindnotes-rs-selection")
        {
            let result = serde_json::from_value::<Vec<Element>>(value["elements"].clone())
                .map_err(|e| e.to_string())
                .and_then(|elements| self.workspace.paste(&elements, self.center()));
            self.result(result, "已粘贴元素。");
            return;
        }
        let trimmed = text.trim_start_matches(char::from(96)).trim();
        if trimmed.starts_with("mindmap")
            || trimmed.starts_with("flowchart ")
            || trimmed.starts_with("graph ")
            || trimmed.starts_with("mermaid")
        {
            self.mermaid = Some(text.into());
            return;
        }
        self.open_text(None, self.center());
        if let Some(editor) = &mut self.text_editor {
            editor.content = text.chars().take(100_000).collect();
        }
    }
    pub(super) fn paste_image(
        &mut self,
        width: usize,
        height: usize,
        bytes: Vec<u8>,
    ) -> Result<(), String> {
        self.finish_gesture();
        if width == 0
            || height == 0
            || width > 8192
            || height > 8192
            || width.saturating_mul(height) > 16_000_000
        {
            return Err("剪贴板图片超过尺寸上限".into());
        }
        let rgba = image::RgbaImage::from_raw(width as u32, height as u32, bytes)
            .ok_or("剪贴板图片无效")?;
        let mut out = std::io::Cursor::new(vec![]);
        image::DynamicImage::ImageRgba8(rgba)
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        let bytes = out.into_inner();
        if bytes.len() > 8 * 1024 * 1024 {
            return Err("剪贴板图片超过 8 MB".into());
        }
        let layer = self
            .workspace
            .document
            .writable_layer()
            .ok_or("当前图层不可写")?
            .to_owned();
        let center = self.center();
        let scale = (640.0 / width as f32).min(480.0 / height as f32).min(1.0);
        let width = width as f32 * scale;
        let height = height as f32 * scale;
        self.workspace.add(Element::Image(Picture {
            meta: Metadata::new(&layer),
            x: center[0] - width * 0.5,
            y: center[1] - height * 0.5,
            width,
            height,
            data_url: format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            ),
            opacity: 1.0,
            extra: Extras::new(),
        }))?;
        self.tool = Tool::Select;
        Ok(())
    }
    pub(super) fn add_elements(&mut self, elements: Vec<Element>) {
        let result = self.workspace.paste(&elements, self.center());
        self.result(result, "");
        self.tool = Tool::Select;
    }
    pub(super) fn add_topic(&mut self, sibling: bool) {
        self.finish_gesture();
        let Some(layer) = self.workspace.document.writable_layer().map(str::to_owned) else {
            self.notice = "当前图层不可写".into();
            return;
        };
        let selected =
            crate::mindmap::selected(&self.workspace.document.elements, &self.workspace.selected);
        let parent = if sibling {
            selected
                .as_ref()
                .and_then(|t| t.parent.as_ref())
                .and_then(|id| {
                    crate::mindmap::topics(&self.workspace.document.elements)
                        .into_iter()
                        .find(|t| &t.shape.meta.id == id)
                })
        } else {
            selected.clone()
        };
        let pos = parent
            .as_ref()
            .map_or(self.center(), |p| [p.shape.x + 296.0, p.shape.y + 96.0]);
        let elements = crate::mindmap::topic(
            if parent.is_some() {
                "新主题"
            } else {
                "中心主题"
            },
            pos,
            parent.as_ref(),
            &layer,
            self.workspace.document.elements.len(),
        );
        if self.workspace.document.elements.len() + elements.len() > MAX_ELEMENTS {
            return;
        }
        let id = elements
            .iter()
            .find_map(|e| {
                if let Element::Shape(s) = e
                    && s.kind == ShapeKind::Rectangle
                {
                    Some(s.meta.id.clone())
                } else {
                    None
                }
            })
            .unwrap();
        let before = self.workspace.document.clone();
        self.workspace.document.elements.extend(elements);
        if let Err(e) = crate::mindmap::layout(&mut self.workspace.document, &id) {
            self.workspace.document = before;
            self.notice = e;
            return;
        }
        self.workspace.finish_edit(before);
        self.workspace.selected = HashSet::from([id]);
        self.tool = Tool::Select;
    }
    fn layout_topics(&mut self) {
        if let Some(topic) =
            crate::mindmap::selected(&self.workspace.document.elements, &self.workspace.selected)
        {
            let before = self.workspace.document.clone();
            match crate::mindmap::layout(&mut self.workspace.document, &topic.shape.meta.id) {
                Ok(()) => {
                    self.workspace.finish_edit(before);
                }
                Err(e) => {
                    self.workspace.document = before;
                    self.notice = e;
                }
            }
        } else {
            self.notice = "请先选中一个思维导图主题。".into();
        }
    }
    pub(super) fn export_image(&mut self, format: Format, extension: &str) {
        self.finish_gesture();
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!(
                "{}.{extension}",
                safe_filename(&self.workspace.document.title)
            ))
            .add_filter(extension, &[extension])
            .save_file()
        {
            let result = crate::export::encode_with_background(
                &self.workspace.document,
                format,
                !self.annotation && self.preferences.export_background,
            )
            .and_then(|data| storage::atomic_write(&path, &data));
            self.result(result, "已导出。");
        }
    }
    pub(super) fn advanced_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("整理与对齐", |ui| self.edit_menu_contents(ui));
        ui.menu_button("文字样式", |ui| self.text_menu_contents(ui));
    }
    pub(super) fn edit_menu_contents(&mut self, ui: &mut egui::Ui) {
        if ui.button("复制 Ctrl+C").clicked() {
            self.copy_selection(ui.ctx());
            ui.close();
        }
        if ui.button("粘贴 Ctrl+V").clicked() {
            let ctx = ui.ctx().clone();
            self.paste_clipboard(&ctx);
            ui.close();
        }
        if ui.button("组合 Ctrl+G").clicked() {
            self.workspace.group(false);
            ui.close();
        }
        if ui.button("取消组合 Ctrl+Shift+G").clicked() {
            self.workspace.group(true);
            ui.close();
        }
        if ui.button("锁定所选 Ctrl+L").clicked() {
            self.workspace.lock_selected();
            ui.close();
        }
        if ui.button("解锁全部 Ctrl+Shift+L").clicked() {
            self.workspace.unlock_all();
            ui.close();
        }
        if ui.button("置于顶层").clicked() {
            self.workspace.order_selected(true);
            ui.close();
        }
        if ui.button("置于底层").clicked() {
            self.workspace.order_selected(false);
            ui.close();
        }
        ui.separator();
        for (kind, label) in [
            (Align::Left, "左对齐"),
            (Align::Center, "水平居中"),
            (Align::Right, "右对齐"),
            (Align::Top, "顶对齐"),
            (Align::Middle, "垂直居中"),
            (Align::Bottom, "底对齐"),
            (Align::Horizontal, "水平等距分布"),
            (Align::Vertical, "垂直等距分布"),
        ] {
            if ui.button(label).clicked() {
                self.workspace.align(kind);
                ui.close();
            }
        }
        ui.checkbox(&mut self.grid_snap, "网格吸附 Shift+G");
    }
    pub(super) fn text_menu_contents(&mut self, ui: &mut egui::Ui) {
        for (key, value, label) in [
            ("fontWeight", "bold", "粗体"),
            ("fontStyle", "italic", "斜体"),
            ("textDecoration", "underline", "下划线"),
            ("textAlign", "left", "左对齐"),
            ("textAlign", "center", "居中"),
            ("textAlign", "right", "右对齐"),
        ] {
            if ui.button(label).clicked() {
                let ids = self.workspace.selected.clone();
                self.workspace.edit(|d| {
                    for e in &mut d.elements {
                        if ids.contains(&e.meta().id)
                            && let Element::Text(t) = e
                        {
                            let current = t.extra.get(key).and_then(|v| v.as_str());
                            if current == Some(value) && key != "textAlign" {
                                t.extra.remove(key);
                            } else {
                                t.extra.insert(key.into(), serde_json::json!(value));
                            }
                        }
                    }
                });
                ui.close();
            }
        }
        if ui.button("应用当前字号").clicked() {
            let ids = self.workspace.selected.clone();
            let size = self.font_size;
            self.workspace.edit(|d| {
                for e in &mut d.elements {
                    if ids.contains(&e.meta().id)
                        && let Element::Text(t) = e
                    {
                        let scale = size / t.font_size;
                        t.font_size = size;
                        t.width *= scale;
                        t.height *= scale;
                    }
                }
            });
            ui.close();
        }
    }
    pub(super) fn insert_menu_contents(&mut self, ui: &mut egui::Ui) {
        if ui.button("收藏所选为常用模板").clicked() {
            let elements = self.workspace.selected_elements();
            if !elements.is_empty() && self.preferences.templates.len() < 100 {
                self.preferences
                    .templates
                    .push(crate::preferences::CustomTemplate {
                        id: new_id(),
                        name: format!(
                            "{} · {}",
                            self.workspace.document.title,
                            self.preferences.templates.len() + 1
                        ),
                        elements,
                    });
                self.save_preferences();
                self.notice = "模板已加入常用模板库。".into();
            }
            ui.close();
        }
        if ui.button("模板库…").clicked() {
            self.template_dialog = true;
            ui.close();
        }
        if ui.button("思维导图 / 子主题 Tab").clicked() {
            self.add_topic(false);
            ui.close();
        }
        if ui.button("同级主题 Enter").clicked() {
            self.add_topic(true);
            ui.close();
        }
        if ui.button("整理所选导图").clicked() {
            self.layout_topics();
            ui.close();
        }
        if ui.button("Mermaid 文本…").clicked() {
            self.mermaid = Some("mindmap\n  root((中心主题))\n    分支一\n    分支二".into());
            ui.close();
        }
        if ui.button("保存所选为自定义模板…").clicked() {
            let elements = self.workspace.selected_elements();
            if !elements.is_empty() {
                let doc = Document {
                    elements,
                    ..Default::default()
                };
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("自定义模板.json")
                    .save_file()
                {
                    let result =
                        storage::encode(&doc).and_then(|v| storage::atomic_write(&path, &v));
                    self.result(result, "模板已保存。");
                }
            }
            ui.close();
        }
        if ui.button("插入自定义模板…").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("JSON", &["json"])
                .pick_file()
            {
                match storage::read_document(&path) {
                    Ok(doc) => self.add_elements(doc.elements),
                    Err(e) => self.notice = e,
                }
            }
            ui.close();
        }
    }
    pub(super) fn export_menu_contents(&mut self, ui: &mut egui::Ui) {
        for (format, ext, label) in [
            (Format::Png, "png", "PNG 图片"),
            (Format::Jpeg, "jpg", "JPEG 图片"),
            (Format::Pdf, "pdf", "PDF 文档"),
        ] {
            if ui.button(label).clicked() {
                self.export_image(format, ext);
                ui.close();
            }
        }
    }
    pub(super) fn advanced_dialogs(&mut self, ctx: &egui::Context) {
        if self.template_dialog {
            let mut open = true;
            let mut chosen = None;
            egui::Window::new("模板库")
                .open(&mut open)
                .resizable(false)
                .default_width(690.0)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(560.0)
                        .show(ui, |ui| {
                            egui::Grid::new("templates-grid")
                                .num_columns(2)
                                .spacing([18.0, 12.0])
                                .show(ui, |ui| {
                                    for (i, (id, label)) in
                                        crate::templates::BUILTINS.iter().enumerate()
                                    {
                                        ui.vertical(|ui| {
                                            let elements = crate::templates::create(id, "layer-1")
                                                .unwrap_or_default();
                                            let (rect, response) = ui.allocate_exact_size(
                                                egui::vec2(310.0, 150.0),
                                                egui::Sense::click(),
                                            );
                                            let painter = ui.painter_at(rect);
                                            painter.rect_filled(rect, 5.0, render::color(PAPER));
                                            if let Some(bounds) = crate::mindmap::bounds(&elements)
                                            {
                                                let mut view = Viewport::default();
                                                view.fit(bounds, [rect.width(), rect.height()]);
                                                for e in &elements {
                                                    render::element(
                                                        &painter,
                                                        e,
                                                        view,
                                                        rect.min,
                                                        &mut self.images,
                                                    );
                                                }
                                            }
                                            if response.clicked() || ui.button(*label).clicked() {
                                                chosen = Some(*id);
                                            }
                                        });
                                        if i % 2 == 1 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        });
                });
            if let Some(id) = chosen {
                match crate::templates::create(id, "layer-1") {
                    Ok(elements) => self.add_elements(elements),
                    Err(e) => self.notice = e,
                }
                open = false;
            }
            egui::Window::new("常用模板")
                .open(&mut open)
                .default_width(420.0)
                .show(ctx, |ui| {
                    let mut insert = None;
                    let mut remove = None;
                    for template in self.preferences.templates.clone() {
                        ui.horizontal(|ui| {
                            ui.label(&template.name);
                            if ui.button("插入").clicked() {
                                insert = Some(template.elements.clone());
                            }
                            if ui.small_button("删除").clicked() {
                                remove = Some(template.id.clone());
                            }
                        });
                    }
                    if self.preferences.templates.is_empty() {
                        ui.weak("选择画布内容后，在“插入”菜单中收藏模板。");
                    }
                    if let Some(elements) = insert {
                        self.add_elements(elements);
                    }
                    if let Some(id) = remove {
                        self.preferences.templates.retain(|t| t.id != id);
                        self.save_preferences();
                    }
                });
            self.template_dialog = open;
        }
        if let Some(source) = &mut self.mermaid {
            let mut open = true;
            let mut import = false;
            egui::Window::new("Mermaid 转为可编辑图表")
                .open(&mut open)
                .resizable(true)
                .default_width(540.0)
                .show(ctx, |ui| {
                    ui.label("支持 mindmap / flowchart / graph；导入后每个主题和连接都可编辑。");
                    ui.add_sized(
                        [520.0, 280.0],
                        egui::TextEdit::multiline(source)
                            .code_editor()
                            .char_limit(100_000),
                    );
                    import = ui.button("插入图表").clicked();
                });
            if import {
                let source = self.mermaid.take().unwrap();
                match crate::mindmap::import_mermaid(
                    source.trim_start_matches("mermaid").trim(),
                    "layer-1",
                ) {
                    Ok(elements) => self.add_elements(elements),
                    Err(e) => {
                        self.notice = e;
                        self.mermaid = Some(source);
                    }
                }
            } else if !open {
                self.mermaid = None;
            }
        }
    }
}
