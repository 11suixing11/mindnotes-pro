use super::*;
use crate::ui::{Icon, Palette};
impl MindNotesApp {
    pub(super) fn welcome(&mut self, ctx: &egui::Context, p: Palette) -> Vec<Rect> {
        let compact = self.canvas_rect.height() < 650.0;
        let center = self.canvas_rect.center() + egui::vec2(0.0, if compact { -8.0 } else { 12.0 });
        let paper = render::color(&self.workspace.document.bg_color);
        let paper_dark =
            (paper.r() as f32 * 0.2126 + paper.g() as f32 * 0.7152 + paper.b() as f32 * 0.0722)
                < 125.0
                && paper.a() > 0;
        let content = Palette::new(paper_dark);
        let painter = ctx.layer_painter(egui::LayerId::background());
        let art = center - egui::vec2(0.0, if compact { 120.0 } else { 160.0 });
        painter.circle_filled(
            art,
            if compact { 38.0 } else { 51.0 },
            if paper_dark {
                Color32::from_rgb(35, 46, 65)
            } else {
                Color32::from_rgb(233, 240, 252)
            },
        );
        for (offset, size, color) in [
            ([-38.0, 6.0], [43.0, 49.0], "#90b888"),
            ([36.0, -6.0], [43.0, 49.0], "#b8a0d0"),
        ] {
            let rect = Rect::from_center_size(
                art + egui::vec2(offset[0], offset[1]),
                egui::vec2(size[0], size[1]),
            );
            painter.rect_filled(rect, 9.0, p.surface);
            painter.rect_stroke(
                rect,
                9.0,
                egui::Stroke::new(1.0, p.border),
                egui::StrokeKind::Inside,
            );
            for y in [0.0, 7.0, 14.0] {
                let start = rect.min + egui::vec2(9.0, 15.0 + y);
                painter.line_segment(
                    [start, start + egui::vec2(23.0 - y * 0.5, 0.0)],
                    egui::Stroke::new(2.0, render::color(color)),
                );
            }
        }
        let note = Rect::from_center_size(art, egui::vec2(49.0, 60.0));
        painter.rect_filled(note, 11.0, p.surface);
        painter.rect_stroke(
            note,
            11.0,
            egui::Stroke::new(1.0, p.border),
            egui::StrokeKind::Inside,
        );
        Icon::Pen.paint(&painter, note.shrink2(egui::vec2(12.0, 15.0)), p.accent);
        painter.text(
            center - egui::vec2(0.0, if compact { 50.0 } else { 66.0 }),
            egui::Align2::CENTER_CENTER,
            "给想法，一点空间。",
            egui::FontId::proportional(if compact { 26.0 } else { 29.0 }),
            content.text,
        );
        painter.text(
            center - egui::vec2(0.0, if compact { 16.0 } else { 22.0 }),
            egui::Align2::CENTER_CENTER,
            "随手写下灵感，或从一张模板开始。",
            egui::FontId::proportional(13.0),
            content.secondary,
        );
        let mut exclusions = vec![];
        for (index, (id, label, caption)) in [
            ("mindmap", "思维导图", "连接零散的灵感"),
            ("kanban", "任务看板", "让下一步更清晰"),
            ("meeting", "会议记录", "记下讨论与决定"),
        ]
        .into_iter()
        .enumerate()
        {
            let pos = center + egui::vec2((index as f32 - 1.0) * 177.0 - 80.0, 17.0);
            let card = egui::Area::new(egui::Id::unique(("welcome-card", id)))
                .fixed_pos(pos)
                .order(egui::Order::Middle)
                .movable(false)
                .show(ctx, |ui| {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(160.0, if compact { 116.0 } else { 136.0 }),
                        egui::Sense::click(),
                    );
                    ui.painter().rect_filled(rect, 14.0, p.surface);
                    ui.painter().rect_stroke(
                        rect,
                        14.0,
                        egui::Stroke::new(
                            1.0,
                            if response.hovered() {
                                p.accent.gamma_multiply(0.5)
                            } else {
                                p.border
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                    let preview = Rect::from_min_max(
                        rect.min + egui::vec2(13.0, 10.0),
                        rect.min + egui::vec2(147.0, if compact { 66.0 } else { 76.0 }),
                    );
                    ui.painter().rect_filled(preview, 7.0, render::color(PAPER));
                    if let Ok(elements) = crate::templates::create(id, "layer-1")
                        && let Some(bounds) = crate::mindmap::bounds(&elements)
                    {
                        let zoom = ((preview.width() - 12.0) / bounds.width().max(1.0))
                            .min((preview.height() - 12.0) / bounds.height().max(1.0));
                        let view = Viewport {
                            zoom,
                            pan: [
                                preview.width() * 0.5 - bounds.center()[0] * zoom,
                                preview.height() * 0.5 - bounds.center()[1] * zoom,
                            ],
                        };
                        let painter = ui.painter().with_clip_rect(preview);
                        for element in elements {
                            render::element(
                                &painter,
                                &element,
                                view,
                                preview.min,
                                &mut self.images,
                            );
                        }
                    }
                    ui.painter().text(
                        rect.min + egui::vec2(14.0, if compact { 81.0 } else { 93.0 }),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(13.0),
                        p.text,
                    );
                    ui.painter().text(
                        rect.min + egui::vec2(14.0, if compact { 102.0 } else { 115.0 }),
                        egui::Align2::LEFT_CENTER,
                        caption,
                        egui::FontId::proportional(11.0),
                        p.secondary,
                    );
                    response
                        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                        && let Ok(elements) = crate::templates::create(id, "layer-1")
                    {
                        self.add_elements(elements);
                    }
                });
            exclusions.push(card.response.rect);
        }
        painter.text(
            center + egui::vec2(0.0, if compact { 148.0 } else { 184.0 }),
            egui::Align2::CENTER_CENTER,
            "B  书写     T  文字     ·     也可以拖入图片与备份",
            egui::FontId::proportional(11.0),
            content.muted,
        );
        exclusions
    }
}
