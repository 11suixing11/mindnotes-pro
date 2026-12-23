//! Persisted v4/v5 contracts. This module has no dependency on the GUI or filesystem.
use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type Point = [f32; 2];
pub type Extras = BTreeMap<String, Value>;
pub const MAX_ELEMENTS: usize = 10_000;
pub const MAX_POINTS: usize = 100_000;
pub const MAX_TOTAL_POINTS: usize = 1_000_000;
pub const MAX_JSON_BYTES: u64 = 25 * 1024 * 1024;
pub const PAPER: &str = "#faf9f5";

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
fn default_title() -> String {
    "未命名白板".into()
}
fn default_paper() -> String {
    PAPER.into()
}
fn one() -> f32 {
    1.0
}
fn pen() -> String {
    "pen".into()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    #[serde(default = "default_title")]
    pub title: String,
    pub elements: Vec<Element>,
    #[serde(default)]
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub active_layer_id: String,
    #[serde(default = "default_paper")]
    pub bg_color: String,
    #[serde(default)]
    pub background_style: Background,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background_image: Option<BackgroundImage>,
    #[serde(flatten)]
    pub extra: Extras,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            title: default_title(),
            elements: vec![],
            layers: vec![Layer::default()],
            active_layer_id: "layer-1".into(),
            bg_color: default_paper(),
            background_style: Background::Dots,
            background_image: None,
            extra: Extras::new(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub order: i32,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
    #[serde(flatten)]
    pub extra: Extras,
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            id: "layer-1".into(),
            name: "图层 1".into(),
            visible: true,
            locked: false,
            order: 0,
            created_at: 0,
            updated_at: 0,
            extra: Extras::new(),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Background {
    Plain,
    Grid,
    #[default]
    Dots,
    Ruled,
    Notebook,
}
impl Background {
    pub const ALL: [(Self, &'static str); 5] = [
        (Self::Plain, "纯色"),
        (Self::Dots, "点阵"),
        (Self::Grid, "方格"),
        (Self::Ruled, "横线"),
        (Self::Notebook, "笔记纸"),
    ];
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundImage {
    pub data_url: String,
    pub fit: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default)]
    pub locked: bool,
}
impl Metadata {
    pub fn new(layer: &str) -> Self {
        Self {
            id: new_id(),
            layer_id: Some(layer.into()),
            group_id: None,
            rotation: 0.0,
            locked: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Element {
    Stroke(Stroke),
    Shape(Shape),
    Text(Text),
    Image(Picture),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stroke {
    #[serde(flatten)]
    pub meta: Metadata,
    pub points: Vec<Point>,
    pub color: String,
    pub size: f32,
    #[serde(default = "pen")]
    pub brush: String,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeKind {
    Rectangle,
    Circle,
    Line,
    Arrow,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Binding {
    pub target_id: String,
    pub anchor_x: f32,
    pub anchor_y: f32,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    #[serde(flatten)]
    pub meta: Metadata,
    pub kind: ShapeKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: String,
    pub size: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_binding: Option<Binding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_binding: Option<Binding>,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Text {
    #[serde(flatten)]
    pub meta: Metadata,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub content: String,
    pub font_size: f32,
    pub color: String,
    #[serde(flatten)]
    pub extra: Extras,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Picture {
    #[serde(flatten)]
    pub meta: Metadata,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub data_url: String,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(flatten)]
    pub extra: Extras,
}
impl Element {
    pub fn meta(&self) -> &Metadata {
        match self {
            Self::Stroke(v) => &v.meta,
            Self::Shape(v) => &v.meta,
            Self::Text(v) => &v.meta,
            Self::Image(v) => &v.meta,
        }
    }
    pub fn meta_mut(&mut self) -> &mut Metadata {
        match self {
            Self::Stroke(v) => &mut v.meta,
            Self::Shape(v) => &mut v.meta,
            Self::Text(v) => &mut v.meta,
            Self::Image(v) => &mut v.meta,
        }
    }
    pub fn translate(&mut self, delta: Point) {
        match self {
            Self::Stroke(v) => {
                for p in &mut v.points {
                    p[0] += delta[0];
                    p[1] += delta[1];
                }
            }
            Self::Shape(v) => {
                v.x += delta[0];
                v.y += delta[1];
            }
            Self::Text(v) => {
                v.x += delta[0];
                v.y += delta[1];
            }
            Self::Image(v) => {
                v.x += delta[0];
                v.y += delta[1];
            }
        }
    }
    pub fn color_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::Stroke(v) => Some(&mut v.color),
            Self::Shape(v) => Some(&mut v.color),
            Self::Text(v) => Some(&mut v.color),
            Self::Image(_) => None,
        }
    }
    pub fn estimated_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match self {
                Self::Stroke(v) => v.points.len() * 8 + v.extra.to_string().len(),
                Self::Shape(v) => v.extra.to_string().len(),
                Self::Text(v) => v.content.len() + v.extra.to_string().len(),
                Self::Image(v) => v.data_url.len() + v.extra.to_string().len(),
            }
    }
}
// Keep unknown optional properties during a round trip (brush pressure, text styles, etc.).
trait ExtrasSize {
    fn to_string(&self) -> String;
}
impl ExtrasSize for Extras {
    fn to_string(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}
impl Document {
    pub fn visible(&self, element: &Element) -> bool {
        self.layers
            .iter()
            .find(|l| Some(&l.id) == element.meta().layer_id.as_ref())
            .is_none_or(|l| l.visible)
    }
    pub fn editable(&self, element: &Element) -> bool {
        !element.meta().locked
            && self
                .layers
                .iter()
                .find(|l| Some(&l.id) == element.meta().layer_id.as_ref())
                .is_none_or(|l| l.visible && !l.locked)
    }
    pub fn writable_layer(&self) -> Option<&str> {
        self.layers
            .iter()
            .find(|l| l.id == self.active_layer_id && l.visible && !l.locked)
            .map(|l| l.id.as_str())
    }
    pub fn render_order(&self) -> Vec<&Element> {
        let mut elements: Vec<_> = self.elements.iter().filter(|e| self.visible(e)).collect();
        elements.sort_by_key(|e| {
            self.layers
                .iter()
                .find(|l| Some(&l.id) == e.meta().layer_id.as_ref())
                .map_or(0, |l| l.order)
        });
        elements
    }
    pub fn estimated_bytes(&self) -> usize {
        self.elements
            .iter()
            .map(Element::estimated_bytes)
            .sum::<usize>()
            + self
                .background_image
                .as_ref()
                .map_or(0, |v| v.data_url.len())
            + self.extra.to_string().len()
            + self.layers.len() * 256
    }
    pub fn normalize_and_validate(&mut self) -> Result<(), String> {
        if self.title.trim().is_empty() {
            self.title = default_title();
        }
        if self.title.len() > 4096 || self.elements.len() > MAX_ELEMENTS || self.layers.len() > 500
        {
            return Err("文档标题、元素或图层数量超过限制".into());
        }
        if !valid_color(&self.bg_color) {
            return Err("画纸颜色格式无效".into());
        }
        if self.layers.is_empty() {
            self.layers.push(Layer::default());
        }
        let mut layer_ids = HashSet::new();
        for layer in &self.layers {
            if layer.id.is_empty() || !layer_ids.insert(layer.id.clone()) {
                return Err("图层 ID 为空或重复".into());
            }
        }
        if !layer_ids.contains(&self.active_layer_id) {
            self.active_layer_id = self.layers[0].id.clone();
        }
        let mut ids = HashSet::new();
        let mut point_count = 0;
        for element in &mut self.elements {
            let meta = element.meta_mut();
            if meta.id.is_empty()
                || meta.id.len() > 4096
                || !ids.insert(meta.id.clone())
                || !meta.rotation.is_finite()
            {
                return Err("元素 ID 为空、重复或旋转值无效".into());
            }
            if meta
                .layer_id
                .as_ref()
                .is_none_or(|id| !layer_ids.contains(id))
            {
                meta.layer_id = Some(self.active_layer_id.clone());
            }
            let numbers: Vec<f32> = match element {
                Element::Stroke(v) => {
                    point_count += v.points.len();
                    if v.points.is_empty()
                        || v.points.len() > MAX_POINTS
                        || point_count > MAX_TOTAL_POINTS
                        || !valid_color(&v.color)
                        || !valid_size(v.size)
                        || !valid_opacity(v.opacity)
                        || v.points.iter().flatten().any(|n| !valid_coord(*n))
                    {
                        return Err("笔迹坐标、颜色、粗细或点数无效".into());
                    }
                    vec![]
                }
                Element::Shape(v) => {
                    if !valid_color(&v.color)
                        || !valid_size(v.size)
                        || v.fill_color.as_ref().is_some_and(|c| !valid_color(c))
                    {
                        return Err("形状颜色或粗细无效".into());
                    }
                    for binding in [&v.start_binding, &v.end_binding].into_iter().flatten() {
                        if !binding.anchor_x.is_finite() || !binding.anchor_y.is_finite() {
                            return Err("箭头绑定坐标无效".into());
                        }
                    }
                    vec![v.x, v.y, v.w, v.h]
                }
                Element::Text(v) => {
                    if v.content.len() > 400_000
                        || !valid_size(v.font_size)
                        || !valid_color(&v.color)
                        || v.width < 0.0
                        || v.height < 0.0
                    {
                        return Err("文字内容、尺寸或颜色无效".into());
                    }
                    vec![v.x, v.y, v.width, v.height]
                }
                Element::Image(v) => {
                    validate_image_url(&v.data_url)?;
                    if v.width <= 0.0 || v.height <= 0.0 || !valid_opacity(v.opacity) {
                        return Err("图片尺寸或透明度无效".into());
                    }
                    vec![v.x, v.y, v.width, v.height]
                }
            };
            if numbers.into_iter().any(|n| !valid_coord(n)) {
                return Err("元素坐标超出范围".into());
            }
        }
        if let Some(v) = &self.background_image {
            validate_image_url(&v.data_url)?;
            if ![v.x, v.y, v.width, v.height].into_iter().all(valid_coord)
                || v.width <= 0.0
                || v.height <= 0.0
                || !["cover", "tile"].contains(&v.fit.as_str())
            {
                return Err("背景图片尺寸或铺设方式无效".into());
            }
        }
        Ok(())
    }
}
fn valid_coord(v: f32) -> bool {
    v.is_finite() && v.abs() <= 10_000_000.0
}
fn valid_size(v: f32) -> bool {
    v.is_finite() && v > 0.0 && v <= 1000.0
}
fn valid_opacity(v: f32) -> bool {
    v.is_finite() && (0.0..=1.0).contains(&v)
}
pub fn valid_color(value: &str) -> bool {
    value == "transparent"
        || value.strip_prefix('#').is_some_and(|v| {
            [3, 4, 6, 8].contains(&v.len()) && v.bytes().all(|c| c.is_ascii_hexdigit())
        })
}
fn validate_image_url(value: &str) -> Result<(), String> {
    if value.len() > 12 * 1024 * 1024
        || !value.starts_with("data:image/")
        || !value.contains(";base64,")
    {
        return Err("图片必须是 12 MB 以内的内嵌 base64 图片".into());
    }
    Ok(())
}
