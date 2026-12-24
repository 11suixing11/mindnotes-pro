use super::*;
impl MindNotesApp {
    pub(super) fn keyboard(&mut self, ctx: &egui::Context) {
        if self.modal_open() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let control = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Copy => {
                    if let Some(action) = self.preferences.action_for(Key::C, control) {
                        self.run_action(action, ctx);
                    }
                }
                egui::Event::Cut => {
                    self.copy_selection(ctx);
                    self.workspace.delete_selection();
                }
                egui::Event::Paste(text) => match self.preferences.action_for(Key::V, control) {
                    Some("paste") => self.paste_text(&text, ctx),
                    Some(action) => self.run_action(action, ctx),
                    None => {}
                },
                egui::Event::PasteImage(image) => {
                    if self.preferences.action_for(Key::V, control) == Some("paste") {
                        let bytes: Vec<u8> = image
                            .pixels()
                            .iter()
                            .flat_map(|p| p.to_srgba_unmultiplied())
                            .collect();
                        let result =
                            self.paste_image(image.resolution()[0], image.resolution()[1], bytes);
                        self.result(result, "图片已粘贴。");
                    } else if let Some(action) = self.preferences.action_for(Key::V, control) {
                        self.run_action(action, ctx);
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if let Some(action) = self.preferences.action_for(key, modifiers) {
                        self.run_action(action, ctx);
                    } else if !modifiers.ctrl && !modifiers.command && !modifiers.alt {
                        match key {
                            Key::Escape => {
                                self.cancel_gesture();
                                self.workspace.selected.clear();
                            }
                            Key::Tab => self.add_topic(false),
                            Key::Enter => self.add_topic(true),
                            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => {
                                self.finish_gesture();
                                let step = if modifiers.shift { 10.0 } else { 1.0 };
                                let delta = match key {
                                    Key::ArrowUp => [0.0, -step],
                                    Key::ArrowDown => [0.0, step],
                                    Key::ArrowLeft => [-step, 0.0],
                                    _ => [step, 0.0],
                                };
                                let before = self.workspace.document.clone();
                                self.workspace.move_from(&before, delta);
                                self.workspace.finish_edit(before);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
    fn run_action(&mut self, action: &str, ctx: &egui::Context) {
        self.finish_gesture();
        match action {
            "select" => self.set_tool(Tool::Select),
            "pen" => self.set_tool(Tool::Pen),
            "eraser" => self.set_tool(Tool::Eraser),
            "pan" => self.set_tool(Tool::Pan),
            "text" => self.set_tool(Tool::Text),
            "rectangle" => self.set_tool(Tool::Rectangle),
            "circle" => self.set_tool(Tool::Circle),
            "line" => self.set_tool(Tool::Line),
            "arrow" => self.set_tool(Tool::Arrow),
            "undo" => self.workspace.undo(),
            "redo" => self.workspace.redo(),
            "copy" => self.copy_selection(ctx),
            "paste" => self.paste_clipboard(ctx),
            "all" => self.workspace.select_all(),
            "duplicate" => {
                let result = self.workspace.duplicate_selection();
                self.result(result, "");
            }
            "delete" => self.workspace.delete_selection(),
            "clear" => self.clear_canvas(),
            "group" => self.workspace.group(false),
            "ungroup" => self.workspace.group(true),
            "lock" => self.workspace.lock_selected(),
            "unlock" => self.workspace.unlock_all(),
            "save" => {
                self.save_now();
            }
            "import" => self.import_dialog(),
            "export" => self.export_json(),
            "fit" => self.fit_content(),
            "reset" => self.view = Viewport::default(),
            "zoom-in" => self.zoom_center(1.2),
            "zoom-out" => self.zoom_center(1.0 / 1.2),
            "snap" => self.grid_snap = !self.grid_snap,
            "eyedropper" => self.eyedropper(ctx),
            "help" => self.help = !self.help,
            _ => {}
        }
    }
}
