//! A native, independent pen launcher and compact screen-annotation dock.
#[cfg(test)]
mod tests {
    use super::*;
    fn session() -> (MindNotesApp, PathBuf) {
        let dir = std::env::temp_dir().join(format!("mindnotes-pen-{}", new_id()));
        let mut app = MindNotesApp::from_document(
            Document::default(),
            Some(Store::new(dir.join("board.json"))),
            String::new(),
        );
        app.displays.push(super::super::overlays::Display {
            index: 0,
            key: "screen".into(),
            label: "test".into(),
            selected: true,
            connected: true,
        });
        app.pen_command(Command::Expand);
        (app, dir)
    }
    #[test]
    fn all_pen_brushes_remain_independent_and_survive_new_sessions() {
        let (mut root, dir) = session();
        for (brush, _) in crate::brushes::PRESETS {
            root.preferences.floating_pen.brush = brush.into();
            root.sync_pen_style();
            assert_eq!(root.overlays[0].app.brush, brush);
            assert_eq!(root.brush, "pen");
        }
        root.preferences.floating_pen.brush = "pencil".into();
        root.save_preferences();
        let saved = crate::preferences::Preferences::load(&dir.join("preferences.json")).unwrap();
        root.apply_preferences(saved);
        root.pen_command(Command::Tool(Tool::Pen));
        assert_eq!(root.overlays[0].app.brush, "pencil");
        root.pen_command(Command::Highlighter);
        assert_eq!(root.overlays[0].app.brush, "highlighter");
        root.pen_command(Command::Tool(Tool::Pen));
        assert_eq!(root.overlays[0].app.brush, "pen");
        root.overlays.clear();
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn collapse_checkpoints_ink_clear_is_undoable_and_board_tools_are_independent() {
        let (mut root, dir) = session();
        let board_ink = root.ink;
        root.preferences.floating_pen.color = "#e5484d".into();
        root.pen_command(Command::Highlighter);
        assert!(root.overlays.iter().all(|o| !o.pass));
        assert_eq!(root.overlays[0].app.brush, "highlighter");
        assert_eq!(root.ink, board_ink);
        root.overlays[0]
            .app
            .workspace
            .edit(|d| d.elements = crate::templates::create("kanban", "layer-1").unwrap());
        let expected = root.overlays[0].app.workspace.document.elements.len();
        root.pen_command(Command::Collapse);
        assert!(root.floating_pen.collapsed);
        assert!(root.overlays[0].pass);
        assert_eq!(
            storage::read_document(&dir.join("annotation-screen.json"))
                .unwrap()
                .elements
                .len(),
            expected
        );
        root.pen_command(Command::Expand);
        root.pen_command(Command::Clear);
        assert!(root.overlays[0].app.workspace.document.elements.is_empty());
        root.pen_command(Command::Undo);
        assert_eq!(
            root.overlays[0].app.workspace.document.elements.len(),
            expected
        );
        assert!(root.workspace.document.elements.is_empty());
        root.overlays.clear();
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn failed_save_or_live_text_blocks_collapse_and_offscreen_launcher_is_recovered() {
        let (mut root, dir) = session();
        root.overlays[0].app.store = None;
        root.overlays[0].app.workspace.mark_dirty();
        root.pen_command(Command::Collapse);
        assert!(!root.floating_pen.collapsed);
        assert!(!root.overlays[0].pass);
        root.overlays[0].app.workspace.mark_saved();
        root.overlays[0].app.open_text(None, [1.0, 2.0]);
        root.pen_command(Command::Collapse);
        assert!(!root.floating_pen.collapsed);
        root.floating_pen.monitors =
            vec![Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 720.0))];
        let pos = root.floating_pen.clamp_position(Some([99000.0, -99000.0]));
        assert!(
            root.floating_pen.monitors[0]
                .contains_rect(Rect::from_min_size(pos, root.floating_pen.size()))
        );
        root.overlays.clear();
        std::fs::remove_dir_all(dir).unwrap();
    }
}
use super::*;
use crate::ui::{self as design, Icon, Palette};
use egui::{RichText, Sense, Stroke, Vec2};
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Colors,
    More,
    Clear,
}
pub(super) struct FloatingPen {
    pub enabled: bool,
    pub collapsed: bool,
    pub hide_board: bool,
    pub monitors: Vec<Rect>,
    tool: Tool,
    panel: Option<Panel>,
}
impl Default for FloatingPen {
    fn default() -> Self {
        Self {
            enabled: false,
            collapsed: true,
            hide_board: false,
            monitors: vec![],
            tool: Tool::Pen,
            panel: None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum Command {
    Expand,
    Collapse,
    Mouse,
    Tool(Tool),
    Highlighter,
    Undo,
    Redo,
    Clear,
    Board,
    Settings,
    Stop,
    Quit,
    Png,
    Json,
    ApplyScreens,
}
impl FloatingPen {
    fn size(&self) -> Vec2 {
        if self.collapsed {
            egui::vec2(80.0, 80.0)
        } else {
            egui::vec2(
                532.0,
                match self.panel {
                    None => 78.0,
                    Some(Panel::Clear) => 168.0,
                    Some(Panel::Colors) => 394.0,
                    Some(_) => 354.0,
                },
            )
        }
    }
    fn clamp_position(&self, position: Option<Point>) -> Pos2 {
        let screen = self
            .monitors
            .iter()
            .find(|r| position.is_some_and(|p| r.contains(p.into())))
            .or_else(|| self.monitors.first())
            .copied()
            .unwrap_or(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0)));
        let pos = position.map(Pos2::from).unwrap_or_else(|| {
            screen.min + egui::vec2(screen.width() - 100.0, screen.height() * 0.28)
        });
        let size = self.size();
        egui::pos2(
            pos.x.clamp(
                screen.left() + 8.0,
                (screen.right() - size.x - 8.0).max(screen.left() + 8.0),
            ),
            pos.y.clamp(
                screen.top() + 8.0,
                (screen.bottom() - size.y - 40.0).max(screen.top() + 8.0),
            ),
        )
    }
}
impl MindNotesApp {
    /// Start with only the movable pen button; the main board remains available from the dock.
    pub fn start_floating_pen(&mut self, ctx: &egui::Context) {
        self.floating_pen.enabled = true;
        self.floating_pen.collapsed = true;
        self.floating_pen.panel = None;
        self.hide_window(ctx);
        ctx.request_repaint();
    }
    pub(super) fn toggle_floating_pen(&mut self) {
        let command = if !self.floating_pen.enabled || self.floating_pen.collapsed {
            Command::Expand
        } else {
            Command::Collapse
        };
        self.pen_command(command);
    }
    pub(super) fn pen_mouse(&mut self) -> bool {
        if !self.checkpoint_overlays() {
            return false;
        }
        for overlay in &mut self.overlays {
            overlay.pass = true;
            overlay.app.passthrough = true;
        }
        true
    }
    fn pen_draw(&mut self, tool: Tool) {
        self.floating_pen.panel = None;
        if self.overlays.is_empty() {
            self.apply_annotation_displays();
        }
        self.floating_pen.enabled = true;
        self.floating_pen.collapsed = false;
        self.floating_pen.tool = tool;
        for overlay in &mut self.overlays {
            overlay.app.set_tool(tool);
            overlay.pass = false;
            overlay.app.passthrough = false;
        }
        self.sync_pen_style();
    }
    fn sync_pen_style(&mut self) {
        let pen = &self.preferences.floating_pen;
        for overlay in &mut self.overlays {
            overlay.app.ink = render::color(&pen.color);
            overlay.app.size = pen.size;
            overlay.app.brush = pen.brush.clone();
        }
    }
    fn pen_command(&mut self, command: Command) {
        match command {
            Command::Expand => {
                self.floating_pen.enabled = true;
                self.floating_pen.collapsed = false;
                self.floating_pen.panel = None;
                self.floating_pen.hide_board = true;
                if self.overlays.is_empty() {
                    self.apply_annotation_displays();
                }
                self.pen_mouse();
            }
            Command::Collapse => {
                if self.pen_mouse() {
                    self.floating_pen.collapsed = true;
                    self.floating_pen.panel = None;
                }
            }
            Command::Mouse => {
                self.pen_mouse();
            }
            Command::Tool(tool) => {
                if tool == Tool::Pen && self.preferences.floating_pen.brush == "highlighter" {
                    self.preferences.floating_pen.brush = "pen".into();
                }
                self.pen_draw(tool);
            }
            Command::Highlighter => {
                self.preferences.floating_pen.brush = "highlighter".into();
                self.pen_draw(Tool::Pen);
            }
            Command::Board | Command::Settings => {
                if self.pen_mouse() {
                    self.floating_pen.collapsed = true;
                    self.floating_pen.panel = None;
                }
            }
            Command::Stop => {
                if self.checkpoint_overlays() {
                    self.close_annotations(|_| true);
                    self.floating_pen.enabled = false;
                    self.floating_pen.panel = None;
                }
            }
            Command::Quit => {
                self.closing = true;
            }
            Command::ApplyScreens => {
                self.apply_annotation_displays();
                self.pen_mouse();
            }
            command => {
                let active = self.active_overlay.clone();
                if let Some(overlay) = self
                    .overlays
                    .iter_mut()
                    .find(|o| Some(&o.display.key) == active.as_ref())
                {
                    overlay.app.finish_gesture();
                    match command {
                        Command::Undo => overlay.app.workspace.undo(),
                        Command::Redo => overlay.app.workspace.redo(),
                        Command::Clear => {
                            overlay.app.workspace.edit(|d| d.elements.clear());
                            overlay.app.workspace.selected.clear();
                            overlay.app.images.clear();
                            self.floating_pen.panel = None;
                        }
                        Command::Png => overlay.app.export_image(crate::export::Format::Png, "png"),
                        Command::Json => overlay.app.export_json(),
                        _ => {}
                    }
                }
            }
        }
    }
    pub(super) fn floating_pen_window(&mut self, root: &egui::Context) {
        if !self.floating_pen.enabled {
            return;
        }
        if self.floating_pen.hide_board {
            self.floating_pen.hide_board = false;
            self.hide_window(root);
        }
        let p = Palette::new(self.preferences.dark);
        let id = egui::ViewportId::from_hash_of("annotation-toolbar");
        let size = self.floating_pen.size();
        let position = self
            .floating_pen
            .clamp_position(self.preferences.floating_pen.position);
        let builder = egui::ViewportBuilder::default()
            .with_title("MindNotes 批注工具栏")
            .with_decorations(false)
            .with_transparent(true)
            .with_inner_size(size)
            .with_min_inner_size(size)
            .with_max_inner_size(size)
            .with_position(position)
            .with_resizable(false)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop);
        let mut command = None;
        let mut actual_position = None;
        let before = self.preferences.floating_pen.clone();
        root.show_viewport_immediate(id, builder, |ui, _| {
            let ctx = ui.ctx().clone();
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                command = Some(Command::Collapse);
            }
            actual_position = ctx.input(|i| {
                if i.pointer.any_down() {
                    None
                } else {
                    i.viewport().outer_rect.map(|r| r.min)
                }
            });
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    if self.floating_pen.collapsed {
                        let button = Rect::from_min_size(
                            ui.min_rect().min + egui::vec2(10.0, 8.0),
                            Vec2::splat(56.0),
                        );
                        let response = ui.interact(
                            button,
                            ui.scope_id().with("pen-launcher"),
                            Sense::click_and_drag(),
                        );
                        ui.painter().rect_filled(button, 18.0, p.accent);
                        ui.painter().rect_stroke(
                            button,
                            18.0,
                            Stroke::new(1.0, Color32::from_white_alpha(80)),
                            egui::StrokeKind::Inside,
                        );
                        Icon::Pen.paint(ui.painter(), button.shrink(15.0), Color32::WHITE);
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, "展开悬浮笔")
                        });
                        if response.drag_started() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        if response
                            .on_hover_text("悬浮笔 · 点击展开，拖动移位 · Ctrl+Alt+W")
                            .clicked()
                        {
                            command = Some(Command::Expand);
                        }
                        let grip = Rect::from_min_size(
                            button.right_bottom() - egui::vec2(7.0, 7.0),
                            Vec2::splat(18.0),
                        );
                        ui.painter().rect_filled(grip, 6.0, p.surface);
                        Self::pen_grip(ui, grip, p);
                        if ui
                            .interact(grip, ui.scope_id().with("launcher-grip"), Sense::drag())
                            .drag_started()
                        {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                    } else {
                        egui::Frame::new()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(18)
                            .inner_margin(10)
                            .outer_margin(8)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    let (rect, drag) = ui
                                        .allocate_exact_size(egui::vec2(16.0, 36.0), Sense::drag());
                                    Self::pen_grip(ui, rect, p);
                                    if drag.on_hover_text("拖动悬浮工具栏").drag_started() {
                                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                                    }
                                    let pass = self.overlays.is_empty()
                                        || self.overlays.iter().all(|o| o.pass);
                                    let active_tool = self
                                        .overlays
                                        .iter()
                                        .find(|o| {
                                            Some(&o.display.key) == self.active_overlay.as_ref()
                                        })
                                        .map_or(self.floating_pen.tool, |o| o.app.tool);
                                    if design::icon_button_size(
                                        ui,
                                        Icon::Select,
                                        "鼠标 · 操作下面的界面 · Ctrl+Alt+P",
                                        pass,
                                        p,
                                        40.0,
                                    )
                                    .clicked()
                                    {
                                        command = Some(Command::Mouse);
                                    }
                                    if design::icon_button_size(
                                        ui,
                                        Icon::Pen,
                                        "画笔 · 在屏幕上标记",
                                        !pass
                                            && active_tool == Tool::Pen
                                            && self.preferences.floating_pen.brush != "highlighter",
                                        p,
                                        40.0,
                                    )
                                    .clicked()
                                    {
                                        command = Some(Command::Tool(Tool::Pen));
                                    }
                                    if design::icon_button_size(
                                        ui,
                                        Icon::Highlighter,
                                        "荧光笔 · 透明标记",
                                        !pass
                                            && active_tool == Tool::Pen
                                            && self.preferences.floating_pen.brush == "highlighter",
                                        p,
                                        40.0,
                                    )
                                    .clicked()
                                    {
                                        command = Some(Command::Highlighter);
                                    }
                                    if design::icon_button_size(
                                        ui,
                                        Icon::Eraser,
                                        "橡皮 · 擦除本屏笔迹",
                                        !pass && active_tool == Tool::Eraser,
                                        p,
                                        40.0,
                                    )
                                    .clicked()
                                    {
                                        command = Some(Command::Tool(Tool::Eraser));
                                    }
                                    design::divider(ui, p);
                                    let (can_undo, can_redo) = self
                                        .overlays
                                        .iter()
                                        .find(|o| {
                                            Some(&o.display.key) == self.active_overlay.as_ref()
                                        })
                                        .map_or((false, false), |o| {
                                            (o.app.workspace.can_undo(), o.app.workspace.can_redo())
                                        });
                                    ui.add_enabled_ui(can_undo, |ui| {
                                        if design::icon_button(
                                            ui,
                                            Icon::Undo,
                                            "撤销本屏笔迹",
                                            false,
                                            p,
                                        )
                                        .clicked()
                                        {
                                            command = Some(Command::Undo);
                                        }
                                    });
                                    ui.add_enabled_ui(can_redo, |ui| {
                                        if design::icon_button(
                                            ui,
                                            Icon::Redo,
                                            "重做本屏笔迹",
                                            false,
                                            p,
                                        )
                                        .clicked()
                                        {
                                            command = Some(Command::Redo);
                                        }
                                    });
                                    let colors = design::icon_button(
                                        ui,
                                        Icon::Colors,
                                        "颜色与粗细",
                                        self.floating_pen.panel == Some(Panel::Colors),
                                        p,
                                    );
                                    if colors.clicked() {
                                        self.floating_pen.panel =
                                            if self.floating_pen.panel == Some(Panel::Colors) {
                                                None
                                            } else {
                                                Some(Panel::Colors)
                                            };
                                    }
                                    if design::icon_button(
                                        ui,
                                        Icon::Trash,
                                        "清空本屏笔迹（可撤销）",
                                        false,
                                        p,
                                    )
                                    .clicked()
                                    {
                                        self.floating_pen.panel = Some(Panel::Clear);
                                    }
                                    if design::icon_button(ui, Icon::Monitor, "打开白板", false, p)
                                        .clicked()
                                    {
                                        command = Some(Command::Board);
                                    }
                                    if design::icon_button(
                                        ui,
                                        Icon::More,
                                        "屏幕、工具与导出",
                                        self.floating_pen.panel == Some(Panel::More),
                                        p,
                                    )
                                    .clicked()
                                    {
                                        self.floating_pen.panel =
                                            if self.floating_pen.panel == Some(Panel::More) {
                                                None
                                            } else {
                                                Some(Panel::More)
                                            };
                                    }
                                    if design::icon_button(
                                        ui,
                                        Icon::Minus,
                                        "收起成悬浮笔 · Ctrl+Alt+W",
                                        false,
                                        p,
                                    )
                                    .clicked()
                                    {
                                        command = Some(Command::Collapse);
                                    }
                                });
                                if let Some(panel) = self.floating_pen.panel {
                                    ui.add_space(7.0);
                                    ui.separator();
                                    ui.add_space(5.0);
                                    match panel {
                                        Panel::Colors => self.pen_colors(ui, p),
                                        Panel::More => {
                                            command = self.pen_more(ui, p).or(command);
                                        }
                                        Panel::Clear => {
                                            ui.label("清空当前屏幕的全部笔迹？清空后仍可撤销。");
                                            ui.horizontal(|ui| {
                                                if ui.button("取消").clicked() {
                                                    self.floating_pen.panel = None;
                                                }
                                                if design::pill(ui, None, "清空本屏", true, p)
                                                    .clicked()
                                                {
                                                    command = Some(Command::Clear);
                                                }
                                            });
                                        }
                                    }
                                }
                            });
                    }
                });
        });
        if let Some(pos) = actual_position {
            self.preferences.floating_pen.position = Some([pos.x, pos.y]);
        }
        if before.color != self.preferences.floating_pen.color
            || before.size != self.preferences.floating_pen.size
            || before.brush != self.preferences.floating_pen.brush
        {
            self.sync_pen_style();
        }
        if let Some(action) = command {
            self.pen_command(action);
            match action {
                Command::Board => self.show_window(root),
                Command::Settings => {
                    self.show_window(root);
                    self.settings_open = true;
                }
                Command::Stop if !self.floating_pen.enabled => self.show_window(root),
                _ => {}
            }
            root.request_repaint();
        }
        self.save_preferences();
    }
    fn pen_grip(ui: &egui::Ui, rect: Rect, p: Palette) {
        for y in [-5.0, 0.0, 5.0] {
            for x in [-2.0, 2.0] {
                ui.painter()
                    .circle_filled(rect.center() + egui::vec2(x, y), 1.0, p.muted);
            }
        }
    }
    fn pen_colors(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.label(RichText::new("笔迹颜色").size(12.0).color(p.secondary));
        ui.horizontal(|ui| {
            for color in [
                "#e5484d", "#f5a524", "#30a46c", "#007aff", "#8e4ec6", "#202020", "#ffffff",
            ] {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                ui.painter()
                    .circle_filled(rect.center(), 11.0, render::color(color));
                ui.painter().circle_stroke(
                    rect.center(),
                    if self.preferences.floating_pen.color == color {
                        15.0
                    } else {
                        11.0
                    },
                    Stroke::new(
                        1.5,
                        if self.preferences.floating_pen.color == color {
                            p.accent
                        } else {
                            p.border
                        },
                    ),
                );
                if response.on_hover_text(color).clicked() {
                    self.preferences.floating_pen.color = color.into();
                }
            }
            let mut ink = render::color(&self.preferences.floating_pen.color);
            if ui.color_edit_button_srgba(&mut ink).changed() {
                self.preferences.floating_pen.color = render::color_hex(ink);
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new("笔画粗细").size(12.0).color(p.secondary));
        ui.horizontal(|ui| {
            for width in [2.0, 3.0, 5.0, 8.0, 12.0] {
                if ui
                    .selectable_label(
                        self.preferences.floating_pen.size == width,
                        format!("{width:.0} pt"),
                    )
                    .clicked()
                {
                    self.preferences.floating_pen.size = width;
                }
            }
        });
        ui.add(
            egui::Slider::new(&mut self.preferences.floating_pen.size, 1.0..=32.0).suffix(" pt"),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new("笔刷").size(12.0).color(p.secondary));
            let label = crate::brushes::PRESETS
                .iter()
                .find(|b| b.0 == self.preferences.floating_pen.brush)
                .map_or("钢笔", |b| b.1);
            egui::ComboBox::from_id_salt("floating-pen-brush")
                .selected_text(label)
                .show_ui(ui, |ui| {
                    for (id, label) in crate::brushes::PRESETS {
                        ui.selectable_value(
                            &mut self.preferences.floating_pen.brush,
                            id.into(),
                            label,
                        );
                    }
                });
        });
        ui.checkbox(&mut self.preferences.pressure, "使用设备压感");
        ui.weak("选择颜色或粗细后，点击上方画笔或荧光笔开始标记。");
    }
    fn pen_more(&mut self, ui: &mut egui::Ui, p: Palette) -> Option<Command> {
        let mut command = None;
        egui::ScrollArea::vertical()
            .max_height(242.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("更多标记工具").small().color(p.secondary));
                    for tool in [
                        Tool::Select,
                        Tool::Text,
                        Tool::Rectangle,
                        Tool::Circle,
                        Tool::Line,
                        Tool::Arrow,
                    ] {
                        if ui.button(tool.name()).clicked() {
                            command = Some(Command::Tool(tool));
                        }
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("操作本屏");
                    if ui.button("PNG 笔迹…").clicked() {
                        command = Some(Command::Png);
                    }
                    if ui.button("JSON 备份…").clicked() {
                        command = Some(Command::Json);
                    }
                });
                if let Some(overlay) = self
                    .overlays
                    .iter_mut()
                    .find(|o| Some(&o.display.key) == self.active_overlay.as_ref())
                {
                    ui.horizontal(|ui| {
                        ui.menu_button("文件", |ui| overlay.app.file_actions(ui));
                        ui.menu_button("导出", |ui| overlay.app.export_menu_contents(ui));
                        ui.menu_button("插入与模板", |ui| {
                            overlay.app.insert_menu_contents(ui)
                        });
                        ui.menu_button("图层", |ui| overlay.app.layers_menu_contents(ui));
                        ui.menu_button("整理", |ui| overlay.app.edit_menu_contents(ui));
                        ui.menu_button("文字", |ui| overlay.app.text_menu_contents(ui));
                    });
                    self.preferences.templates = overlay.app.preferences.templates.clone();
                }
                ui.separator();
                ui.label(
                    RichText::new("会话屏幕 · 每屏独立保存")
                        .small()
                        .color(p.secondary),
                );
                for display in &mut self.displays {
                    ui.add_enabled_ui(display.connected, |ui| {
                        ui.checkbox(&mut display.selected, &display.label);
                    });
                }
                ui.horizontal(|ui| {
                    if ui.button("应用屏幕选择").clicked() {
                        command = Some(Command::ApplyScreens);
                    }
                    for overlay in &self.overlays {
                        if ui
                            .selectable_label(
                                self.active_overlay.as_ref() == Some(&overlay.display.key),
                                format!("操作屏幕 {}", overlay.display.index + 1),
                            )
                            .clicked()
                        {
                            self.active_overlay = Some(overlay.display.key.clone());
                        }
                    }
                });
                if let Some(overlay) = self
                    .overlays
                    .iter()
                    .find(|o| Some(&o.display.key) == self.active_overlay.as_ref())
                {
                    ui.label(
                        RichText::new(format!(
                            "屏幕 {} · {} 个标记 · {}",
                            overlay.display.index + 1,
                            overlay.app.workspace.document.elements.len(),
                            overlay.app.save_status()
                        ))
                        .small()
                        .color(p.secondary),
                    );
                    if let Some(error) = &overlay.app.save_error {
                        ui.colored_label(Color32::from_rgb(210, 64, 64), error);
                    }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("设置与快捷键").clicked() {
                        command = Some(Command::Settings);
                    }
                    if ui.button("关闭悬浮笔").clicked() {
                        command = Some(Command::Stop);
                    }
                    if ui.button("保存并退出程序").clicked() {
                        command = Some(Command::Quit);
                    }
                });
            });
        command
    }
}
