use super::*;
use crate::geometry::distance;
use eframe::egui::{CursorIcon, PointerButton, Sense, Stroke};

impl MindNotesApp {
    fn world(&self, position: Pos2) -> Point {
        let local = position - self.canvas_rect.min;
        self.view.to_world([local.x, local.y])
    }
    pub(super) fn canvas(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let (response, painter) =
                    ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
                self.canvas_rect = response.rect;
                if self.fit_next && self.canvas_rect.width() > 1.0 {
                    self.fit_content();
                    self.fit_next = false;
                }
                let ctx = ui.ctx().clone();
                let available = !self.modal_open() && !self.passthrough;
                if available {
                    let multi = ctx.input(|i| i.multi_touch());
                    if let Some(touch) = multi.filter(|_| !self.annotation) {
                        self.cancel_gesture();
                        let anchor = [
                            touch.center_pos.x - self.canvas_rect.left(),
                            touch.center_pos.y - self.canvas_rect.top(),
                        ];
                        self.view.zoom_at(anchor, touch.zoom_delta);
                        self.view.pan[0] += touch.translation_delta.x;
                        self.view.pan[1] += touch.translation_delta.y;
                    }
                    if !self.annotation && response.hovered() && self.gesture.is_none() {
                        let (wheel, zoom, shift, pointer) = ctx.input(|i| {
                            (
                                i.smooth_scroll_delta,
                                i.zoom_delta(),
                                i.modifiers.shift,
                                i.pointer.hover_pos(),
                            )
                        });
                        if let Some(pointer) = pointer {
                            if shift {
                                self.view.pan[0] += wheel.x + wheel.y;
                            } else if zoom != 1.0 {
                                self.view.zoom_at(
                                    [
                                        pointer.x - response.rect.left(),
                                        pointer.y - response.rect.top(),
                                    ],
                                    zoom,
                                );
                            } else if wheel.y != 0.0 {
                                self.view.zoom_at(
                                    [
                                        pointer.x - response.rect.left(),
                                        pointer.y - response.rect.top(),
                                    ],
                                    (wheel.y * 0.002).exp(),
                                );
                            }
                        }
                    }
                    for event in ctx.input(|i| i.events.clone()) {
                        match event {
                            egui::Event::Touch { force, .. } => {
                                self.pressure =
                                    force.map_or(0.5, |f| self.preferences.pressure_value(f));
                            }
                            egui::Event::PointerButton {
                                pos,
                                button,
                                pressed: true,
                                modifiers,
                            } if response.rect.contains(pos)
                                && response.contains_pointer()
                                && !self
                                    .canvas_exclusions
                                    .iter()
                                    .any(|rect| rect.contains(pos))
                                && multi.is_none()
                                && (self.preferences.touch_draw
                                    || !ctx.input(|i| i.any_touches())) =>
                            {
                                if !ctx.input(|i| i.any_touches()) {
                                    self.pressure = 0.5;
                                }
                                self.begin_gesture(
                                    pos,
                                    button,
                                    modifiers.shift,
                                    ctx.input(|i| i.key_down(Key::Space)),
                                );
                            }
                            egui::Event::PointerMoved(pos) => {
                                self.update_gesture(pos, ctx.input(|i| i.modifiers.shift))
                            }
                            egui::Event::PointerButton {
                                button,
                                pressed: false,
                                ..
                            } => {
                                let matching = match &self.gesture {
                                    Some(Gesture::Pan { button: active, .. }) => *active == button,
                                    Some(Gesture::Erase { button: active, .. }) => {
                                        *active == button
                                    }
                                    Some(_) => button == PointerButton::Primary,
                                    None => false,
                                };
                                if matching {
                                    self.finish_gesture();
                                }
                            }
                            egui::Event::PointerGone => self.finish_gesture(),
                            _ => {}
                        }
                    }
                    if !ctx.input(|i| i.raw.focused) {
                        self.finish_gesture();
                    }
                    if self.tool == Tool::Select
                        && response.double_clicked()
                        && let Some(pos) = response.interact_pointer_pos()
                    {
                        let point = self.world(pos);
                        let text = self
                            .workspace
                            .document
                            .render_order()
                            .into_iter()
                            .rev()
                            .find(|e| {
                                self.workspace.document.editable(e)
                                    && e.hit_test(point, 4.0 / self.view.zoom)
                            })
                            .and_then(|e| {
                                if let Element::Text(t) = e {
                                    Some(t.clone())
                                } else {
                                    None
                                }
                            });
                        if let Some(text) = text {
                            self.open_text(Some(text), point);
                        }
                    }
                    let drops = ctx.input(|i| i.raw.dropped_files.clone());
                    for file in drops {
                        let path = file.path();
                        if path
                            .extension()
                            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                        {
                            self.import_path(path);
                            break;
                        } else {
                            let center = self.view.to_world([
                                response.rect.width() * 0.5,
                                response.rect.height() * 0.5,
                            ]);
                            self.insert_image(path, center);
                        }
                    }
                }
                if !self.annotation {
                    render::background(
                        &painter,
                        response.rect,
                        &self.workspace.document,
                        self.view,
                        &mut self.images,
                    );
                }
                for element in self.workspace.document.render_order() {
                    render::element(
                        &painter,
                        element,
                        self.view,
                        response.rect.min,
                        &mut self.images,
                    );
                }
                if let Some(Gesture::Draw { element, .. }) = &self.gesture {
                    render::element(
                        &painter,
                        element,
                        self.view,
                        response.rect.min,
                        &mut self.images,
                    );
                }
                if !self.passthrough
                    && let Some(bounds) = self.workspace.selection_bounds()
                {
                    let rect =
                        render::screen_rect(self.view, response.rect.min, bounds).expand(5.0);
                    painter.rect_stroke(
                        rect,
                        3.0,
                        Stroke::new(1.0, render::ACCENT),
                        egui::StrokeKind::Outside,
                    );
                    if self.tool == Tool::Select {
                        use crate::transforms::Handle;
                        let bounds = bounds.expand(1.0 / self.view.zoom);
                        for handle in Handle::ALL {
                            let p = render::screen(
                                self.view,
                                response.rect.min,
                                handle.point(bounds, 26.0 / self.view.zoom),
                            );
                            if handle == Handle::Rotate {
                                painter.line_segment(
                                    [
                                        render::screen(
                                            self.view,
                                            response.rect.min,
                                            Handle::N.point(bounds, 0.0),
                                        ),
                                        p,
                                    ],
                                    Stroke::new(1.0, render::ACCENT),
                                );
                                painter.circle_filled(p, 5.0, render::ACCENT);
                            } else {
                                painter.rect_filled(
                                    Rect::from_center_size(p, egui::vec2(7.0, 7.0)),
                                    1.0,
                                    Color32::WHITE,
                                );
                                painter.rect_stroke(
                                    Rect::from_center_size(p, egui::vec2(7.0, 7.0)),
                                    1.0,
                                    Stroke::new(1.0, render::ACCENT),
                                    egui::StrokeKind::Inside,
                                );
                            }
                        }
                    }
                }
                if let Some(Gesture::Marquee { start, end, .. }) = &self.gesture {
                    let rect = render::screen_rect(
                        self.view,
                        response.rect.min,
                        Bounds::from_points(*start, *end),
                    );
                    painter.rect_filled(rect, 0.0, render::ACCENT.gamma_multiply(0.08));
                    painter.rect_stroke(
                        rect,
                        0.0,
                        Stroke::new(1.0, render::ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                if response.hovered() && available {
                    ctx.set_cursor_icon(match self.tool {
                        Tool::Select => {
                            if matches!(self.gesture, Some(Gesture::Move { .. })) {
                                CursorIcon::Grabbing
                            } else {
                                CursorIcon::Default
                            }
                        }
                        Tool::Pan => {
                            if self.gesture.is_some() {
                                CursorIcon::Grabbing
                            } else {
                                CursorIcon::Grab
                            }
                        }
                        Tool::Text => CursorIcon::Text,
                        _ => CursorIcon::Crosshair,
                    });
                    if self.tool == Tool::Eraser
                        && let Some(pos) = ctx.input(|i| i.pointer.hover_pos())
                    {
                        painter.circle_stroke(
                            pos,
                            self.eraser_radius,
                            Stroke::new(1.0, render::ACCENT),
                        );
                    }
                }
            });
    }
    fn begin_gesture(&mut self, position: Pos2, button: PointerButton, shift: bool, space: bool) {
        if self.gesture.is_some() {
            return;
        }
        if button == PointerButton::Middle
            || button == PointerButton::Secondary
                && self.preferences.secondary_button == crate::preferences::SecondaryButton::Pan
            || button == PointerButton::Primary && (self.tool == Tool::Pan || space)
        {
            self.gesture = Some(Gesture::Pan {
                last: position,
                button,
            });
            return;
        }
        let secondary_eraser = button == PointerButton::Secondary
            && self.preferences.secondary_button == crate::preferences::SecondaryButton::Eraser;
        if button != PointerButton::Primary && !secondary_eraser {
            return;
        }
        let point = self.world(position);
        if secondary_eraser {
            let before = self.workspace.document.clone();
            self.erase(point, point);
            self.gesture = Some(Gesture::Erase {
                before,
                last: point,
                button,
            });
            return;
        }
        match self.tool {
            Tool::Select => {
                if let Some(bounds) = self.workspace.selection_bounds() {
                    for handle in crate::transforms::Handle::ALL {
                        if distance(
                            point,
                            handle
                                .point(bounds.expand(1.0 / self.view.zoom), 26.0 / self.view.zoom),
                        ) * self.view.zoom
                            < 9.0
                        {
                            self.gesture = Some(Gesture::Transform {
                                before: self.workspace.document.clone(),
                                bounds,
                                start: point,
                                handle,
                            });
                            return;
                        }
                    }
                }
                if self.workspace.select_at(point, 5.0 / self.view.zoom, shift) {
                    if !self.workspace.selected.is_empty() {
                        self.gesture = Some(Gesture::Move {
                            before: self.workspace.document.clone(),
                            start: point,
                        });
                    }
                } else {
                    self.gesture = Some(Gesture::Marquee {
                        start: point,
                        end: point,
                        base: self.workspace.selected.clone(),
                    });
                }
            }
            Tool::Eraser => {
                let before = self.workspace.document.clone();
                self.erase(point, point);
                self.gesture = Some(Gesture::Erase {
                    before,
                    last: point,
                    button,
                });
            }
            Tool::Text => {
                if self.workspace.document.writable_layer().is_some() {
                    self.open_text(None, point);
                } else {
                    self.notice = "请先选择可见且未锁定的图层。".into();
                }
            }
            Tool::Pan => {}
            tool => {
                let Some(layer) = self.workspace.document.writable_layer() else {
                    self.notice = "当前图层隐藏或已锁定。".into();
                    return;
                };
                let meta = Metadata::new(layer);
                let color = render::color_hex(self.ink);
                let element = if tool == Tool::Pen {
                    Element::Stroke(crate::model::Stroke {
                        meta,
                        points: vec![point],
                        color,
                        size: self.size,
                        brush: self.brush.clone(),
                        opacity: 1.0,
                        extra: Extras::from([(
                            "pressures".into(),
                            serde_json::json!([self.pressure]),
                        )]),
                    })
                } else {
                    let kind = match tool {
                        Tool::Rectangle => ShapeKind::Rectangle,
                        Tool::Circle => ShapeKind::Circle,
                        Tool::Line => ShapeKind::Line,
                        _ => ShapeKind::Arrow,
                    };
                    Element::Shape(Shape {
                        meta,
                        kind,
                        x: point[0],
                        y: point[1],
                        w: 0.0,
                        h: 0.0,
                        size: self.size,
                        fill_color: if self.fill { Some(color.clone()) } else { None },
                        color,
                        start_binding: None,
                        end_binding: None,
                        extra: Extras::new(),
                    })
                };
                self.workspace.selected.clear();
                self.gesture = Some(Gesture::Draw {
                    element,
                    start: point,
                });
            }
        }
    }
    fn update_gesture(&mut self, position: Pos2, shift: bool) {
        let Some(mut gesture) = self.gesture.take() else {
            return;
        };
        let point = self.world(position);
        match &mut gesture {
            Gesture::Pan { last, .. } => {
                let delta = position - *last;
                self.view.pan[0] += delta.x;
                self.view.pan[1] += delta.y;
                *last = position;
            }
            Gesture::Draw { element, start } => match element {
                Element::Stroke(stroke) => {
                    if stroke.points.len() < MAX_POINTS
                        && stroke
                            .points
                            .last()
                            .is_none_or(|p| distance(*p, point) * self.view.zoom >= 0.6)
                    {
                        let p = stroke.points.last().copied().map_or(point, |last| {
                            let s = self.preferences.smoothing;
                            [
                                last[0] * s + point[0] * (1.0 - s),
                                last[1] * s + point[1] * (1.0 - s),
                            ]
                        });
                        stroke.points.push(p);
                        if let Some(v) = stroke
                            .extra
                            .get_mut("pressures")
                            .and_then(|v| v.as_array_mut())
                        {
                            v.push(serde_json::json!(self.pressure));
                        }
                    }
                }
                Element::Shape(shape) => {
                    let mut delta = [point[0] - start[0], point[1] - start[1]];
                    if shift {
                        if matches!(shape.kind, ShapeKind::Rectangle | ShapeKind::Circle) {
                            let size = delta[0].abs().max(delta[1].abs());
                            delta = [
                                size * if delta[0] < 0.0 { -1.0 } else { 1.0 },
                                size * if delta[1] < 0.0 { -1.0 } else { 1.0 },
                            ];
                        } else {
                            let angle = (delta[1].atan2(delta[0]) / std::f32::consts::FRAC_PI_4)
                                .round()
                                * std::f32::consts::FRAC_PI_4;
                            let length = delta[0].hypot(delta[1]);
                            delta = [length * angle.cos(), length * angle.sin()];
                        }
                    }
                    shape.w = delta[0];
                    shape.h = delta[1];
                    if matches!(shape.kind, ShapeKind::Line | ShapeKind::Arrow) {
                        shape.start_binding = None;
                        shape.end_binding = None;
                        if let Some((p, b)) =
                            self.workspace
                                .binding_at(*start, 12.0 / self.view.zoom, &shape.meta.id)
                        {
                            shape.x = p[0];
                            shape.y = p[1];
                            shape.start_binding = Some(b);
                        } else {
                            shape.x = start[0];
                            shape.y = start[1];
                        }
                        let end = [start[0] + delta[0], start[1] + delta[1]];
                        if let Some((p, b)) =
                            self.workspace
                                .binding_at(end, 12.0 / self.view.zoom, &shape.meta.id)
                        {
                            shape.w = p[0] - shape.x;
                            shape.h = p[1] - shape.y;
                            shape.end_binding = Some(b);
                        } else {
                            shape.w = end[0] - shape.x;
                            shape.h = end[1] - shape.y;
                        }
                    }
                }
                _ => {}
            },
            Gesture::Move { before, start } => {
                let mut delta = [point[0] - start[0], point[1] - start[1]];
                if self.grid_snap {
                    delta = delta.map(|v| (v / 24.0).round() * 24.0);
                }
                self.workspace.move_from(before, delta);
            }
            Gesture::Transform {
                before,
                bounds,
                start,
                handle,
            } => {
                let delta = [point[0] - start[0], point[1] - start[1]];
                let angle = if *handle == crate::transforms::Handle::Rotate {
                    let c = bounds.center();
                    let a = (point[1] - c[1]).atan2(point[0] - c[0])
                        - (start[1] - c[1]).atan2(start[0] - c[0]);
                    Some(if shift {
                        (a / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4
                    } else {
                        a
                    })
                } else {
                    None
                };
                self.workspace.transform_from(
                    before,
                    *bounds,
                    handle.resize(*bounds, delta, shift),
                    angle,
                );
            }
            Gesture::Erase { last, .. } => {
                self.erase(*last, point);
                *last = point;
            }
            Gesture::Marquee { start, end, base } => {
                *end = point;
                let bounds = Bounds::from_points(*start, *end);
                self.workspace.selected = base.clone();
                self.workspace.selected.extend(
                    self.workspace
                        .document
                        .elements
                        .iter()
                        .filter(|e| {
                            self.workspace.document.editable(e) && bounds.intersects(e.bounds())
                        })
                        .map(|e| e.meta().id.clone()),
                );
            }
        }
        self.gesture = Some(gesture);
    }
}
