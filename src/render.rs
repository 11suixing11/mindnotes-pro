//! egui rendering and a bounded, lazy raster-image cache.
use crate::{
    geometry::{Bounds, Viewport, rotate},
    model::{Background, Document, Element, Point, ShapeKind},
};
use base64::Engine;
use eframe::egui::{
    self, Color32, FontId, Painter, Pos2, Rect, Stroke, TextureHandle, Vec2,
    epaint::{Mesh, PathShape, TextShape},
};
use std::{collections::HashMap, io::Cursor};

pub const INK: Color32 = Color32::from_rgb(43, 36, 29);
pub const ACCENT: Color32 = Color32::from_rgb(0, 102, 220);
pub fn color(value: &str) -> Color32 {
    if value == "transparent" {
        return Color32::TRANSPARENT;
    }
    let Some(hex) = value.strip_prefix('#') else {
        return INK;
    };
    if ![3, 4, 6, 8].contains(&hex.len()) || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
        return INK;
    }
    let expanded;
    let hex = if hex.len() <= 4 {
        expanded = hex.chars().flat_map(|c| [c, c]).collect::<String>();
        &expanded
    } else {
        hex
    };
    let read = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
    if hex.len() == 6 {
        Color32::from_rgb(read(0), read(2), read(4))
    } else if hex.len() == 8 {
        Color32::from_rgba_unmultiplied(read(0), read(2), read(4), read(6))
    } else {
        INK
    }
}
pub fn color_hex(value: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", value.r(), value.g(), value.b())
}
pub fn screen(view: Viewport, origin: Pos2, point: Point) -> Pos2 {
    let p = view.to_screen(point);
    origin + Vec2::new(p[0], p[1])
}
pub fn screen_rect(view: Viewport, origin: Pos2, bounds: Bounds) -> Rect {
    Rect::from_two_pos(
        screen(view, origin, bounds.min),
        screen(view, origin, bounds.max),
    )
}
#[derive(Default)]
pub struct Images {
    entries: HashMap<String, Result<TextureHandle, String>>,
    bytes: usize,
}
impl Images {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }
    pub fn error_count(&self) -> usize {
        self.entries.values().filter(|v| v.is_err()).count()
    }
    fn texture(&mut self, ctx: &egui::Context, data_url: &str) -> Option<TextureHandle> {
        if !self.entries.contains_key(data_url) {
            let texture = decode_image(data_url).and_then(|image| {
                let bytes = image.pixels().len() * 4;
                if self.bytes + bytes > 128 * 1024 * 1024 {
                    return Err("图片缓存达到 128 MB 上限".into());
                }
                self.bytes += bytes;
                Ok(ctx.load_texture("board-image", image, egui::TextureOptions::LINEAR))
            });
            self.entries.insert(data_url.into(), texture);
        }
        self.entries
            .get(data_url)
            .and_then(|t| t.as_ref().ok())
            .cloned()
    }
    pub fn paint(&mut self, painter: &Painter, data: &str, rect: Rect, angle: f32, opacity: f32) {
        if let Some(texture) = self.texture(painter.ctx(), data) {
            let mut mesh = Mesh::with_texture(texture.id());
            mesh.add_rect_with_uv(
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE.gamma_multiply(opacity),
            );
            mesh.rotate(egui::emath::Rot2::from_angle(angle), rect.center());
            painter.add(mesh);
        } else {
            painter.rect_filled(rect, 4.0, Color32::from_rgb(238, 229, 217));
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "图片暂无法预览",
                FontId::proportional(14.0),
                INK,
            );
        }
    }
}
pub fn decode_image(data: &str) -> Result<egui::ColorImage, String> {
    let (header, body) = data.split_once(",").ok_or("图片数据无效")?;
    if !header.starts_with("data:image/") || !header.ends_with(";base64") {
        return Err("图片编码无效".into());
    }
    if body.len() > 12 * 1024 * 1024 {
        return Err("图片数据过大".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(body)
        .map_err(|e| e.to_string())?;
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    if image.width() as u64 * image.height() as u64 > 16_000_000 {
        return Err("图片超过 1600 万像素".into());
    }
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}
pub fn background(
    painter: &Painter,
    rect: Rect,
    document: &Document,
    view: Viewport,
    images: &mut Images,
) {
    let paper = color(&document.bg_color);
    painter.rect_filled(rect, 0.0, paper);
    if let Some(bg) = &document.background_image {
        let bounds = Bounds::from_points([bg.x, bg.y], [bg.x + bg.width, bg.y + bg.height]);
        if bg.fit == "tile" {
            let step = [bg.width * view.zoom, bg.height * view.zoom];
            // Very small imported tiles are bounded instead of creating millions of draw calls.
            if step[0] >= 8.0 && step[1] >= 8.0 {
                let anchor = screen(view, rect.min, [bg.x, bg.y]);
                let x0 = rect.left() + (anchor.x - rect.left()).rem_euclid(step[0]) - step[0];
                let y0 = rect.top() + (anchor.y - rect.top()).rem_euclid(step[1]) - step[1];
                for ix in 0..=((rect.width() / step[0]).ceil() as i32 + 1).min(256) {
                    for iy in 0..=((rect.height() / step[1]).ceil() as i32 + 1).min(256) {
                        images.paint(
                            painter,
                            &bg.data_url,
                            Rect::from_min_size(
                                Pos2::new(x0 + ix as f32 * step[0], y0 + iy as f32 * step[1]),
                                Vec2::new(step[0], step[1]),
                            ),
                            0.0,
                            1.0,
                        );
                    }
                }
            }
        } else {
            images.paint(
                painter,
                &bg.data_url,
                screen_rect(view, rect.min, bounds),
                0.0,
                1.0,
            );
        }
    }
    if document.background_style == Background::Plain {
        return;
    }
    let mut spacing = 24.0 * view.zoom;
    while spacing < 12.0 {
        spacing *= 2.0;
    }
    let dark = (paper.r() as u16 + paper.g() as u16 + paper.b() as u16) < 300;
    let grid = if dark {
        Color32::from_white_alpha(22)
    } else {
        Color32::from_rgba_unmultiplied(140, 118, 88, 25)
    };
    let x0 = rect.left() + view.pan[0].rem_euclid(spacing);
    let y0 = rect.top() + view.pan[1].rem_euclid(spacing);
    if document.background_style == Background::Dots {
        for x in 0..=(rect.width() / spacing) as i32 {
            for y in 0..=(rect.height() / spacing) as i32 {
                painter.circle_filled(
                    Pos2::new(x0 + x as f32 * spacing, y0 + y as f32 * spacing),
                    1.0,
                    grid,
                );
            }
        }
    } else {
        for y in 0..=(rect.height() / spacing) as i32 {
            let y = y0 + y as f32 * spacing;
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0, grid),
            );
        }
        if document.background_style == Background::Grid {
            for x in 0..=(rect.width() / spacing) as i32 {
                let x = x0 + x as f32 * spacing;
                painter.line_segment(
                    [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                    Stroke::new(1.0, grid),
                );
            }
        }
        if document.background_style == Background::Notebook {
            let x = screen(view, rect.min, [80.0, 0.0]).x;
            painter.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(169, 88, 62, 55)),
            );
        }
    }
}
pub fn element(
    painter: &Painter,
    element: &Element,
    view: Viewport,
    origin: Pos2,
    images: &mut Images,
) {
    if !screen_rect(view, origin, element.bounds())
        .expand(32.0)
        .intersects(painter.clip_rect())
    {
        return;
    }
    match element {
        Element::Stroke(v) => {
            let center = element.local_bounds().center();
            for mark in crate::brushes::marks(v) {
                let a = screen(view, origin, rotate(mark.a, center, v.meta.rotation));
                let b = screen(view, origin, rotate(mark.b, center, v.meta.rotation));
                let ink = color(&v.color).gamma_multiply(mark.alpha);
                let width = mark.width * view.zoom;
                painter.line_segment([a, b], Stroke::new(width, ink));
                painter.circle_filled(a, width * 0.5, ink);
                painter.circle_filled(b, width * 0.5, ink);
            }
        }
        Element::Shape(v) => {
            let mut points: Vec<_> = element
                .outline()
                .into_iter()
                .map(|p| screen(view, origin, p))
                .collect();
            let stroke = Stroke::new(v.size * view.zoom, color(&v.color));
            let closed = matches!(v.kind, ShapeKind::Rectangle | ShapeKind::Circle);
            // Geometry closes outlines for hit testing; epaint closes them itself.
            // A duplicate endpoint creates a near-zero edge and can tear the fill.
            if closed {
                points.pop();
            }
            let fill = if closed {
                v.fill_color
                    .as_deref()
                    .map(color)
                    .unwrap_or(Color32::TRANSPARENT)
            } else {
                Color32::TRANSPARENT
            };
            painter.add(PathShape {
                points: points.clone(),
                closed,
                fill,
                stroke: stroke.into(),
            });
            if v.kind == ShapeKind::Arrow && points.len() >= 2 {
                let end = points[1];
                let direction = (points[1] - points[0]).normalized();
                let length = (v.size * 4.0 + 8.0).min(30.0) * view.zoom;
                let side = Vec2::new(-direction.y, direction.x) * length * 0.45;
                painter.line(
                    vec![
                        end - direction * length + side,
                        end,
                        end - direction * length - side,
                    ],
                    stroke,
                );
            }
        }
        Element::Text(v) => {
            let ink = color(&v.color);
            let mut format = egui::TextFormat {
                font_id: FontId::new(
                    (v.font_size * view.zoom).max(1.0),
                    if v.extra.get("fontWeight").and_then(|v| v.as_str()) == Some("bold") {
                        egui::FontFamily::Name("MindNotes Bold".into())
                    } else {
                        egui::FontFamily::Proportional
                    },
                ),
                color: ink,
                ..Default::default()
            };
            format.italics = v.extra.get("fontStyle").and_then(|v| v.as_str()) == Some("italic");
            if v.extra.get("textDecoration").and_then(|v| v.as_str()) == Some("underline") {
                format.underline = Stroke::new(view.zoom, ink);
            }
            let mut job = egui::text::LayoutJob::simple_format(v.content.clone(), format);
            job.wrap.max_width = (v.width * view.zoom).max(1.0);
            if v.extra.get("textAlign").and_then(|v| v.as_str()) == Some("center") {
                job.halign = egui::Align::Center;
            }
            if v.extra.get("textAlign").and_then(|v| v.as_str()) == Some("right") {
                job.halign = egui::Align::RIGHT;
            }
            let galley = painter.layout_job(job);
            let align_offset = match v.extra.get("textAlign").and_then(|v| v.as_str()) {
                Some("center") => v.width * 0.5,
                Some("right") => v.width,
                _ => 0.0,
            };
            let p = rotate(
                [v.x + align_offset, v.y],
                element.local_bounds().center(),
                v.meta.rotation,
            );
            let pos = screen(view, origin, p);
            if let Some(bg) = v.extra.get("backgroundColor").and_then(|v| v.as_str()) {
                let points = element
                    .local_bounds()
                    .corners()
                    .into_iter()
                    .map(|p| {
                        screen(
                            view,
                            origin,
                            rotate(p, element.local_bounds().center(), v.meta.rotation),
                        )
                    })
                    .collect();
                painter.add(egui::Shape::convex_polygon(points, color(bg), Stroke::NONE));
            }
            painter.add(TextShape::new(pos, galley, ink).with_angle(v.meta.rotation));
        }
        Element::Image(v) => images.paint(
            painter,
            &v.data_url,
            screen_rect(view, origin, element.local_bounds()),
            v.meta.rotation,
            v.opacity,
        ),
    }
}
pub fn configure(ctx: &egui::Context) {
    crate::ui::configure(ctx);
    static FONTS: std::sync::OnceLock<egui::FontDefinitions> = std::sync::OnceLock::new();
    ctx.set_fonts(
        FONTS
            .get_or_init(|| {
                use resvg::usvg::fontdb::{Database, Family, Query, Weight};
                let mut fonts = egui::FontDefinitions::default();
                let mut db = Database::new();
                db.load_system_fonts();
                let mut names = vec![];
                for (name, families) in [
                    (
                        "mindnotes-bold-latin",
                        vec![
                            Family::Name("Segoe UI"),
                            Family::Name("Arial"),
                            Family::Name("Noto Sans"),
                            Family::SansSerif,
                        ],
                    ),
                    (
                        "mindnotes-bold-cjk",
                        vec![
                            Family::Name("Microsoft YaHei"),
                            Family::Name("Noto Sans CJK SC"),
                            Family::Name("PingFang SC"),
                        ],
                    ),
                ] {
                    if let Some(id) = db.query(&Query {
                        families: &families,
                        weight: Weight::BOLD,
                        ..Default::default()
                    }) && let Some(data) = db.with_face_data(id, |bytes, index| {
                        let mut data = egui::FontData::from_owned(bytes.to_vec());
                        data.index = index;
                        data
                    }) {
                        fonts
                            .font_data
                            .insert(name.into(), std::sync::Arc::new(data));
                        names.push(name.into());
                    }
                }
                // A usable family is always present, including on machines with no matching system face.
                names.extend(
                    fonts.families[&egui::FontFamily::Proportional]
                        .iter()
                        .cloned(),
                );
                fonts
                    .families
                    .insert(egui::FontFamily::Name("MindNotes Bold".into()), names);
                fonts
            })
            .clone(),
    );
    ctx.set_theme(egui::Theme::Light);
}
// A small procedural app icon; no external asset or image-generation dependency.
pub fn icon() -> egui::IconData {
    let mut pixels = vec![0; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let edge = (x as i32 - 16).abs().max((y as i32 - 16).abs());
            if edge > 15 {
                continue;
            }
            let m = (7..=10).contains(&x) && (8..=24).contains(&y)
                || (22..=25).contains(&x) && (8..=24).contains(&y)
                || (9..=16).contains(&x) && (y as i32 - (x as i32 + 1)).abs() <= 2
                || (16..=23).contains(&x) && (y as i32 - (33 - x as i32)).abs() <= 2;
            let c = if m {
                [247, 244, 238, 255]
            } else {
                [43, 36, 29, 255]
            };
            pixels[(y * 32 + x) * 4..(y * 32 + x + 1) * 4].copy_from_slice(&c);
        }
    }
    egui::IconData {
        rgba: pixels,
        width: 32,
        height: 32,
    }
}
