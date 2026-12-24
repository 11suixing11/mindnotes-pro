//! User preferences are native JSON; no browser or JavaScript runtime is involved.
use crate::{
    model::{Document, Element},
    storage,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub key: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
}
impl Shortcut {
    pub fn matches(&self, key: eframe::egui::Key, mods: eframe::egui::Modifiers) -> bool {
        eframe::egui::Key::from_name(&self.key) == Some(key)
            && self.ctrl == (mods.command || mods.ctrl)
            && self.shift == mods.shift
            && self.alt == mods.alt
    }
    pub fn label(&self) -> String {
        format!(
            "{}{}{}{}",
            if self.ctrl { "Ctrl+" } else { "" },
            if self.shift { "Shift+" } else { "" },
            if self.alt { "Alt+" } else { "" },
            self.key
        )
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecondaryButton {
    #[default]
    Pan,
    Eraser,
    Ignore,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomTemplate {
    pub id: String,
    pub name: String,
    pub elements: Vec<Element>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PenPreferences {
    pub color: String,
    pub size: f32,
    pub brush: String,
    pub position: Option<[f32; 2]>,
}
impl Default for PenPreferences {
    fn default() -> Self {
        Self {
            color: "#e5484d".into(),
            size: 3.0,
            brush: "pen".into(),
            position: None,
        }
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub dark: bool,
    pub brush: String,
    pub color: String,
    pub size: f32,
    pub font_size: f32,
    pub partial_eraser: bool,
    pub grid_snap: bool,
    pub touch_draw: bool,
    pub pressure: bool,
    pub pressure_sensitivity: f32,
    pub secondary_button: SecondaryButton,
    pub smoothing: f32,
    pub export_background: bool,
    pub shortcuts: BTreeMap<String, Shortcut>,
    pub templates: Vec<CustomTemplate>,
    pub floating_pen: PenPreferences,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            dark: false,
            brush: "pen".into(),
            color: "#2b241d".into(),
            size: 3.0,
            font_size: 24.0,
            partial_eraser: true,
            grid_snap: false,
            touch_draw: true,
            pressure: true,
            pressure_sensitivity: 0.5,
            secondary_button: SecondaryButton::Pan,
            smoothing: 0.0,
            export_background: true,
            shortcuts: BTreeMap::new(),
            templates: vec![],
            floating_pen: PenPreferences::default(),
        }
    }
}
impl Preferences {
    pub fn binding(&self, id: &str) -> Option<Shortcut> {
        self.shortcuts.get(id).cloned().or_else(|| {
            ACTIONS
                .iter()
                .find(|a| a.0 == id)
                .map(|a| default_shortcut(a.2))
        })
    }
    pub fn action_for(
        &self,
        key: eframe::egui::Key,
        mods: eframe::egui::Modifiers,
    ) -> Option<&'static str> {
        ACTIONS
            .iter()
            .find_map(|(id, _, _)| {
                self.binding(id)
                    .filter(|s| s.matches(key, mods))
                    .map(|_| *id)
            })
            .or_else(|| {
                ALIASES.iter().find_map(|(id, binding)| {
                    (!self.shortcuts.contains_key(*id)
                        && default_shortcut(binding).matches(key, mods))
                    .then_some(*id)
                })
            })
    }
    pub fn pressure_value(&self, force: f32) -> f32 {
        if self.pressure {
            force
                .clamp(0.0, 1.0)
                .powf(2.0_f32.powf(1.0 - 2.0 * self.pressure_sensitivity))
        } else {
            0.5
        }
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let p: Self =
            serde_json::from_slice(&storage::read_limited(path)?).map_err(|e| e.to_string())?;
        p.validate()?;
        Ok(p)
    }
    pub fn validate(&self) -> Result<(), String> {
        if !crate::model::valid_color(&self.floating_pen.color)
            || !self.floating_pen.size.is_finite()
            || !(1.0..=32.0).contains(&self.floating_pen.size)
            || !crate::brushes::PRESETS
                .iter()
                .any(|p| p.0 == self.floating_pen.brush)
            || self
                .floating_pen
                .position
                .is_some_and(|p| p.iter().any(|v| !v.is_finite() || v.abs() > 100_000.0))
        {
            return Err("悬浮笔设置中的颜色、尺寸或位置无效".into());
        }
        if !crate::model::valid_color(&self.color)
            || !self.size.is_finite()
            || !(0.1..=1000.0).contains(&self.size)
            || !self.font_size.is_finite()
            || !(1.0..=1000.0).contains(&self.font_size)
            || !(0.0..=0.9).contains(&self.smoothing)
            || !(0.0..=1.0).contains(&self.pressure_sensitivity)
            || !crate::brushes::PRESETS.iter().any(|p| p.0 == self.brush)
        {
            return Err("设置中的颜色或尺寸无效".into());
        }
        if self.templates.len() > 100 {
            return Err("自定义模板最多 100 个".into());
        }
        let mut template_ids = std::collections::HashSet::new();
        for template in &self.templates {
            if template.id.is_empty()
                || !template_ids.insert(&template.id)
                || template.name.trim().is_empty()
            {
                return Err("模板名称或标识无效".into());
            }
            let mut d = Document {
                elements: template.elements.clone(),
                ..Default::default()
            };
            d.normalize_and_validate()?;
        }
        let mut seen = std::collections::HashSet::new();
        for (id, s) in &self.shortcuts {
            let key = eframe::egui::Key::from_name(&s.key);
            if !ACTIONS.iter().any(|a| a.0 == id)
                || key.is_none()
                || matches!(
                    key,
                    Some(
                        eframe::egui::Key::Tab
                            | eframe::egui::Key::Escape
                            | eframe::egui::Key::Space
                            | eframe::egui::Key::Enter
                    )
                )
            {
                return Err("快捷键使用了保留或未知按键".into());
            }
        }
        for (id, binding) in ACTIONS
            .iter()
            .map(|a| (a.0, self.binding(a.0).unwrap()))
            .chain(
                ALIASES
                    .iter()
                    .filter(|a| !self.shortcuts.contains_key(a.0))
                    .map(|a| (a.0, default_shortcut(a.1))),
            )
        {
            let key = eframe::egui::Key::from_name(&binding.key).ok_or("未知按键")?;
            let signature = (key, binding.ctrl, binding.shift, binding.alt);
            if !seen.insert(signature) {
                return Err("快捷键配置中有重复绑定".into());
            }
            if binding.alt && !binding.ctrl && binding.key.len() == 1
                || (!binding.ctrl
                    && matches!(
                        key,
                        eframe::egui::Key::ArrowUp
                            | eframe::egui::Key::ArrowDown
                            | eframe::egui::Key::ArrowLeft
                            | eframe::egui::Key::ArrowRight
                    ))
            {
                return Err(format!("{id} 使用了系统菜单或画布移动保留键"));
            }
        }
        Ok(())
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        if data.len() > 25 * 1024 * 1024 {
            return Err("设置与模板数据超过 25 MB".into());
        }
        storage::atomic_write(path, &data)
    }
}
const ALIASES: [(&str, &str); 4] = [
    ("delete", "Backspace"),
    ("redo", "Ctrl+Shift+Z"),
    ("zoom-in", "="),
    ("zoom-in", "Shift++"),
];
pub const ACTIONS: [(&str, &str, &str); 31] = [
    ("select", "选择工具", "V"),
    ("pen", "画笔工具", "B"),
    ("eraser", "橡皮工具", "E"),
    ("pan", "平移工具", "H"),
    ("text", "文字工具", "T"),
    ("rectangle", "矩形", "R"),
    ("circle", "椭圆", "O"),
    ("line", "直线", "L"),
    ("arrow", "箭头", "A"),
    ("undo", "撤销", "Ctrl+Z"),
    ("redo", "重做", "Ctrl+Y"),
    ("copy", "复制", "Ctrl+C"),
    ("paste", "粘贴", "Ctrl+V"),
    ("all", "全选", "Ctrl+A"),
    ("duplicate", "复制一份", "Ctrl+D"),
    ("delete", "删除", "Delete"),
    ("clear", "一键清屏", "Ctrl+Shift+Delete"),
    ("group", "组合", "Ctrl+G"),
    ("ungroup", "取消组合", "Ctrl+Shift+G"),
    ("lock", "锁定所选", "Ctrl+L"),
    ("unlock", "解锁全部", "Ctrl+Shift+L"),
    ("save", "保存", "Ctrl+S"),
    ("import", "导入 JSON", "Ctrl+O"),
    ("export", "导出 JSON", "Ctrl+Shift+S"),
    ("fit", "适应内容", "F"),
    ("reset", "恢复视图", "0"),
    ("zoom-in", "放大", "+"),
    ("zoom-out", "缩小", "-"),
    ("snap", "网格吸附", "Shift+G"),
    ("eyedropper", "吸取样式", "Q"),
    ("help", "快捷键帮助", "F1"),
];
pub fn default_shortcut(text: &str) -> Shortcut {
    let ctrl = text.contains("Ctrl+");
    let shift = text.contains("Shift+");
    let alt = text.contains("Alt+");
    let key = if text.ends_with('+') {
        "+"
    } else {
        text.rsplit('+').next().unwrap_or(text)
    };
    Shortcut {
        key: key.into(),
        ctrl,
        shift,
        alt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Key, Modifiers};
    #[test]
    fn shortcuts_match_symbols_and_exact_modifiers_and_reject_effective_conflicts() {
        let mut p = Preferences::default();
        p.validate().unwrap();
        assert_eq!(p.action_for(Key::Plus, Modifiers::NONE), Some("zoom-in"));
        assert_eq!(p.action_for(Key::G, Modifiers::SHIFT), Some("snap"));
        assert_eq!(p.action_for(Key::B, Modifiers::ALT), None);
        p.shortcuts.insert("pen".into(), default_shortcut("Ctrl+K"));
        p.validate().unwrap();
        assert_eq!(p.action_for(Key::B, Modifiers::NONE), None);
        assert_eq!(p.action_for(Key::K, Modifiers::CTRL), Some("pen"));
        p.shortcuts.insert("pen".into(), default_shortcut("V"));
        assert!(
            p.validate().is_err(),
            "must reject conflicts with an unchanged default"
        );
        p.shortcuts
            .insert("pen".into(), default_shortcut("Ctrl+Shift+Z"));
        assert!(
            p.validate().is_err(),
            "must reject conflicts with redo aliases"
        );
    }
    #[test]
    fn saved_settings_roundtrip_templates_and_validate_pressure() {
        let path =
            std::env::temp_dir().join(format!("mindnotes-prefs-{}.json", crate::model::new_id()));
        let mut p = Preferences {
            dark: true,
            brush: "pencil".into(),
            pressure_sensitivity: 0.75,
            ..Default::default()
        };
        p.templates.push(CustomTemplate {
            id: "mine".into(),
            name: "常用模板".into(),
            elements: crate::templates::create("kanban", "layer-1").unwrap(),
        });
        p.save(&path).unwrap();
        let loaded = Preferences::load(&path).unwrap();
        assert!(p == loaded);
        assert!(p.pressure_value(0.25) > 0.25);
        p.pressure = false;
        assert_eq!(p.pressure_value(0.9), 0.5);
        p.smoothing = f32::NAN;
        assert!(p.validate().is_err());
        std::fs::remove_file(path).unwrap();
    }
}
