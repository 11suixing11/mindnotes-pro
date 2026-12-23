//! Native lifecycle only; the document and drawing code know nothing about the tray.
use eframe::egui;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use std::sync::{
    Arc,
    mpsc::{self, Receiver},
};
use tray_icon::{
    MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

#[derive(Clone, Copy)]
pub enum Action {
    Toggle,
    Show,
    Quit,
    Annotations,
    Passthrough,
    Floating,
}
pub struct Desktop {
    receiver: Receiver<Action>,
    tray: Option<TrayIcon>,
    _hotkeys: Option<GlobalHotKeyManager>,
    pub warnings: Vec<String>,
}
impl Desktop {
    pub fn new(ctx: &egui::Context) -> Self {
        let (sender, receiver) = mpsc::channel();
        let mut warnings = vec![];
        let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyM);
        let annotation_key = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyD);
        let pass_key = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP);
        let floating_key = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyW);
        let hotkeys = GlobalHotKeyManager::new().and_then(|manager| {
            manager.register(hotkey)?;
            if let Err(e) = manager.register(floating_key) {
                warnings.push(format!("悬浮笔快捷键不可用：{e}"));
            }
            if let Err(e) = manager.register(annotation_key) {
                warnings.push(format!("桌面批注快捷键不可用：{e}"));
            }
            if let Err(e) = manager.register(pass_key) {
                warnings.push(format!("穿透快捷键不可用：{e}"));
            }
            Ok(manager)
        });
        let hotkeys = match hotkeys {
            Ok(manager) => Some(manager),
            Err(e) => {
                warnings.push(format!("全局快捷键不可用：{e}"));
                None
            }
        };
        let tx = sender.clone();
        let wake = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state == HotKeyState::Pressed {
                let action = if event.id == hotkey.id() {
                    Some(Action::Toggle)
                } else if event.id == annotation_key.id() {
                    Some(Action::Annotations)
                } else if event.id == pass_key.id() {
                    Some(Action::Passthrough)
                } else if event.id == floating_key.id() {
                    Some(Action::Floating)
                } else {
                    None
                };
                if let Some(action) = action {
                    let _ = tx.send(action);
                }
                wake.request_repaint();
            }
        }));
        let show = MenuItem::new("打开白板", true, None);
        let quit = MenuItem::new("保存并退出", true, None);
        let annotations = MenuItem::new("开启 / 关闭桌面批注", true, None);
        let passthrough = MenuItem::new("批注点击穿透 / 恢复编辑", true, None);
        let floating = MenuItem::new("悬浮笔（收起 / 展开）", true, None);
        let floating_id = floating.id().clone();
        let annotation_id = annotations.id().clone();
        let pass_id = passthrough.id().clone();
        let show_id = show.id().clone();
        let quit_id = quit.id().clone();
        let tx = sender.clone();
        let wake = ctx.clone();
        MenuEvent::set_event_handler(Some(Arc::new(move |event| {
            let action = if event.id == show_id {
                Some(Action::Show)
            } else if event.id == quit_id {
                Some(Action::Quit)
            } else if event.id == annotation_id {
                Some(Action::Annotations)
            } else if event.id == pass_id {
                Some(Action::Passthrough)
            } else if event.id == floating_id {
                Some(Action::Floating)
            } else {
                None
            };
            if let Some(action) = action {
                let _ = tx.send(action);
                wake.request_repaint();
            }
        })));
        let tx = sender;
        let wake = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if matches!(
                event,
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                let _ = tx.send(Action::Show);
                wake.request_repaint();
            }
        }));
        let icon = crate::render::icon();
        let tray = (|| -> Result<TrayIcon, String> {
            let menu = Menu::with_items(&[&floating, &show, &annotations, &passthrough, &quit])
                .map_err(|e| e.to_string())?;
            let icon = tray_icon::Icon::from_rgba(icon.rgba, icon.width, icon.height)
                .map_err(|e| e.to_string())?;
            TrayIconBuilder::new()
                .with_tooltip("MindNotes · Ctrl+Alt+M 显示 / 收起")
                .with_menu(Box::new(menu))
                .with_icon(icon)
                .build()
                .map_err(|e| e.to_string())
        })();
        let tray = match tray {
            Ok(tray) => Some(tray),
            Err(e) => {
                warnings.push(format!("托盘不可用：{e}"));
                None
            }
        };
        Self {
            receiver,
            tray,
            _hotkeys: hotkeys,
            warnings,
        }
    }
    pub fn can_hide(&self) -> bool {
        self.tray.is_some()
    }
    pub fn actions(&self) -> Vec<Action> {
        self.receiver.try_iter().collect()
    }
}
