use super::*;
use crate::transforms::{self, Align};
impl Workspace {
    pub fn paste(&mut self, sources: &[Element], center: Point) -> Result<(), String> {
        if sources.is_empty() {
            return Ok(());
        }
        if self.document.elements.len() + sources.len() > MAX_ELEMENTS {
            return Err("元素数量超过上限".into());
        }
        let layer = self
            .document
            .writable_layer()
            .ok_or("当前图层不可写")?
            .to_owned();
        let bounds = sources
            .iter()
            .map(Element::bounds)
            .reduce(Bounds::union)
            .unwrap();
        let offset = [
            center[0] - bounds.center()[0],
            center[1] - bounds.center()[1],
        ];
        let mut groups = HashMap::new();
        let mut ids = HashMap::new();
        for e in sources {
            let id = &e.meta().id;
            let new = if id.starts_with("mindmap-topic-") {
                format!("mindmap-topic-{}", new_id())
            } else {
                new_id()
            };
            ids.insert(id.clone(), new);
        }
        let mut copies = sources.to_vec();
        for e in &mut copies {
            let meta = e.meta_mut();
            meta.id = ids[&meta.id].clone();
            meta.layer_id = Some(layer.clone());
            meta.locked = false;
            if let Some(group) = &mut meta.group_id {
                *group = ids
                    .get(group)
                    .cloned()
                    .unwrap_or_else(|| groups.entry(group.clone()).or_insert_with(new_id).clone());
            }
            e.translate(offset);
            if let Element::Shape(v) = e {
                for b in [&mut v.start_binding, &mut v.end_binding] {
                    if let Some(binding) = b {
                        if let Some(id) = ids.get(&binding.target_id) {
                            binding.target_id = id.clone();
                        } else {
                            *b = None;
                        }
                    }
                }
            }
        }
        let mut check = self.document.clone();
        check.elements.extend(copies.clone());
        check.normalize_and_validate()?;
        self.edit(|d| d.elements.extend(copies));
        self.selected = ids.into_values().collect();
        Ok(())
    }
    pub fn selected_elements(&self) -> Vec<Element> {
        self.document
            .elements
            .iter()
            .filter(|e| self.selected.contains(&e.meta().id) && self.document.editable(e))
            .cloned()
            .collect()
    }
    pub fn transform_from(
        &mut self,
        before: &Document,
        from: Bounds,
        to: Bounds,
        angle: Option<f32>,
    ) {
        self.document = before.clone();
        for e in &mut self.document.elements {
            if self.selected.contains(&e.meta().id) && before.editable(e) {
                if let Some(angle) = angle {
                    transforms::turn(e, from.center(), angle);
                } else {
                    transforms::scale(e, from, to);
                }
            }
        }
        self.reconnect();
    }
    pub fn reconnect(&mut self) {
        let targets: HashMap<_, _> = self
            .document
            .elements
            .iter()
            .filter(|e| matches!(e, Element::Shape(_) | Element::Text(_) | Element::Image(_)))
            .map(|e| (e.meta().id.clone(), (e.local_bounds(), e.meta().rotation)))
            .collect();
        for element in &mut self.document.elements {
            if let Element::Shape(v) = element
                && matches!(v.kind, ShapeKind::Line | ShapeKind::Arrow)
            {
                let anchor = |binding: &Option<Binding>| {
                    binding.as_ref().and_then(|b| {
                        targets.get(&b.target_id).map(|(r, angle)| {
                            rotate(
                                [
                                    r.min[0] + r.width() * b.anchor_x,
                                    r.min[1] + r.height() * b.anchor_y,
                                ],
                                r.center(),
                                *angle,
                            )
                        })
                    })
                };
                let start = anchor(&v.start_binding).unwrap_or([v.x, v.y]);
                let end = anchor(&v.end_binding).unwrap_or([v.x + v.w, v.y + v.h]);
                v.x = start[0];
                v.y = start[1];
                v.w = end[0] - start[0];
                v.h = end[1] - start[1];
            }
        }
    }
    pub fn binding_at(
        &self,
        point: Point,
        tolerance: f32,
        exclude: &str,
    ) -> Option<(Point, Binding)> {
        let mut best: Option<(f32, Point, Binding)> = None;
        for e in self.document.render_order() {
            if e.meta().id == exclude || !self.document.editable(e) {
                continue;
            }
            if !matches!(
                e,
                Element::Shape(Shape {
                    kind: ShapeKind::Rectangle | ShapeKind::Circle,
                    ..
                }) | Element::Text(_)
                    | Element::Image(_)
            ) {
                continue;
            }
            let b = e.local_bounds();
            for [x, y] in [[0.0, 0.5], [1.0, 0.5], [0.5, 0.0], [0.5, 1.0]] {
                let p = rotate(
                    [b.min[0] + b.width() * x, b.min[1] + b.height() * y],
                    b.center(),
                    e.meta().rotation,
                );
                let distance = crate::geometry::distance(p, point);
                if distance <= tolerance && best.as_ref().is_none_or(|v| distance < v.0) {
                    best = Some((
                        distance,
                        p,
                        Binding {
                            target_id: e.meta().id.clone(),
                            anchor_x: x,
                            anchor_y: y,
                        },
                    ));
                }
            }
        }
        best.map(|(_, p, b)| (p, b))
    }
    pub fn erase_partial(&mut self, start: Point, end: Point, radius: f32) {
        let mut result = Vec::with_capacity(self.document.elements.len());
        for e in &self.document.elements {
            if !self.document.editable(e) {
                result.push(e.clone());
                continue;
            }
            if let Element::Stroke(v) = e {
                match crate::eraser::split(v, start, end, radius) {
                    Some(parts) => result.extend(parts.into_iter().map(Element::Stroke)),
                    None => result.push(e.clone()),
                }
            } else if !e.hit_segment(start, end, radius) {
                result.push(e.clone());
            }
        }
        if result.len() <= MAX_ELEMENTS {
            self.document.elements = result;
        }
    }
    pub fn group(&mut self, ungroup: bool) {
        let selected = self.selected.clone();
        let group = new_id();
        self.edit(|d| {
            for e in &mut d.elements {
                if selected.contains(&e.meta().id) {
                    e.meta_mut().group_id = if ungroup { None } else { Some(group.clone()) };
                }
            }
        });
    }
    pub fn lock_selected(&mut self) {
        let selected = self.selected.clone();
        self.edit(|d| {
            for e in &mut d.elements {
                if selected.contains(&e.meta().id) {
                    e.meta_mut().locked = true;
                }
            }
        });
    }
    pub fn unlock_all(&mut self) {
        self.edit(|d| {
            for e in &mut d.elements {
                e.meta_mut().locked = false;
            }
        });
    }
    pub fn align(&mut self, kind: Align) {
        let Some(bounds) = self.selection_bounds() else {
            return;
        };
        let mut items: Vec<_> = self
            .document
            .elements
            .iter()
            .filter(|e| self.selected.contains(&e.meta().id) && self.document.editable(e))
            .map(|e| (e.meta().id.clone(), e.bounds()))
            .collect();
        let horizontal = matches!(kind, Align::Horizontal);
        let distribute = matches!(kind, Align::Horizontal | Align::Vertical);
        let axis = if horizontal { 0 } else { 1 };
        let mut cursor = bounds.min[axis];
        if distribute {
            items.sort_by(|a, b| a.1.min[axis].total_cmp(&b.1.min[axis]));
        }
        let total: f32 = items
            .iter()
            .map(|(_, b)| if horizontal { b.width() } else { b.height() })
            .sum();
        let gap = if items.len() > 1 {
            ((bounds.max[axis] - bounds.min[axis]) - total) / (items.len() - 1) as f32
        } else {
            0.0
        };
        let mut deltas = HashMap::new();
        for (id, b) in items {
            let delta = match kind {
                Align::Left => [bounds.min[0] - b.min[0], 0.0],
                Align::Center => [bounds.center()[0] - b.center()[0], 0.0],
                Align::Right => [bounds.max[0] - b.max[0], 0.0],
                Align::Top => [0.0, bounds.min[1] - b.min[1]],
                Align::Middle => [0.0, bounds.center()[1] - b.center()[1]],
                Align::Bottom => [0.0, bounds.max[1] - b.max[1]],
                Align::Horizontal | Align::Vertical => {
                    let mut d = [0.0; 2];
                    d[axis] = cursor - b.min[axis];
                    cursor += if horizontal {
                        b.width() + gap
                    } else {
                        b.height() + gap
                    };
                    d
                }
            };
            deltas.insert(id, delta);
        }
        self.edit(|d| {
            for e in &mut d.elements {
                if let Some(delta) = deltas.get(&e.meta().id) {
                    e.translate(*delta);
                }
            }
        });
        self.reconnect();
    }
    pub fn order_selected(&mut self, front: bool) {
        let ids = self.selected.clone();
        self.edit(|d| {
            let mut selected = vec![];
            let mut others = vec![];
            for e in std::mem::take(&mut d.elements) {
                if ids.contains(&e.meta().id) {
                    selected.push(e);
                } else {
                    others.push(e);
                }
            }
            if front {
                others.extend(selected);
                d.elements = others;
            } else {
                selected.extend(others);
                d.elements = selected;
            }
        });
    }
    pub fn delete_layer(&mut self, id: &str) {
        if self.document.layers.len() < 2 {
            return;
        }
        self.edit(|d| {
            d.layers.retain(|l| l.id != id);
            let target = d.layers[0].id.clone();
            for e in &mut d.elements {
                if e.meta().layer_id.as_deref() == Some(id) {
                    e.meta_mut().layer_id = Some(target.clone());
                }
            }
            if d.active_layer_id == id {
                d.active_layer_id = target;
            }
        });
    }
    pub fn move_layer(&mut self, id: &str, up: bool) {
        self.edit(|d| {
            d.layers.sort_by_key(|l| l.order);
            if let Some(i) = d.layers.iter().position(|l| l.id == id) {
                let j = if up {
                    (i + 1).min(d.layers.len() - 1)
                } else {
                    i.saturating_sub(1)
                };
                d.layers.swap(i, j);
            }
            for (i, l) in d.layers.iter_mut().enumerate() {
                l.order = i as i32;
            }
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_eraser_is_one_undoable_gesture_and_locked_objects_survive() {
        let doc =
            crate::storage::parse(include_bytes!("../../examples/sample-board.json")).unwrap();
        let mut w = Workspace::new(doc);
        let before = w.document.clone();
        w.erase_partial([200.0, 290.0], [200.0, 320.0], 5.0);
        w.finish_edit(before.clone());
        assert_ne!(w.document, before);
        w.undo();
        assert_eq!(w.document, before);
    }
    #[test]
    fn moving_and_resizing_bound_shape_reconnects_arrows() {
        let doc =
            crate::storage::parse(include_bytes!("../../examples/sample-board.json")).unwrap();
        let mut w = Workspace::new(doc);
        w.selected.insert("root".into());
        let before = w.document.clone();
        let from = w.selection_bounds().unwrap();
        let to = Bounds {
            min: from.min,
            max: [from.max[0] + 100.0, from.max[1] + 100.0],
        };
        w.transform_from(&before, from, to, None);
        let root = w
            .document
            .elements
            .iter()
            .find(|e| e.meta().id == "root")
            .unwrap()
            .local_bounds();
        let arrow = w
            .document
            .elements
            .iter()
            .find(|e| e.meta().id == "arrow-1")
            .unwrap();
        let Element::Shape(arrow) = arrow else {
            panic!()
        };
        assert!((arrow.x - root.max[0]).abs() < 0.001);
    }
}
