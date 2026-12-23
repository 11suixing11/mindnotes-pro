//! Document transactions, selection and bounded undo history, independent of egui.
mod advanced;
use crate::{
    geometry::{Bounds, rotate},
    model::*,
};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct SavedHistory {
    pub version: u32,
    pub undo: Vec<Document>,
    pub redo: Vec<Document>,
}

const MAX_HISTORY: usize = 64;
const HISTORY_BYTES: usize = 64 * 1024 * 1024;
struct Snapshot {
    document: Document,
    bytes: usize,
}
impl Snapshot {
    fn new(document: Document) -> Self {
        let bytes = document.estimated_bytes();
        Self { document, bytes }
    }
}
#[derive(Default)]
struct History {
    undo: VecDeque<Snapshot>,
    redo: VecDeque<Snapshot>,
}
impl History {
    fn trim(&mut self) {
        while self.undo.len() + self.redo.len() > MAX_HISTORY
            || self
                .undo
                .iter()
                .chain(self.redo.iter())
                .map(|s| s.bytes)
                .sum::<usize>()
                > HISTORY_BYTES
        {
            if self.undo.len() >= self.redo.len() {
                self.undo.pop_front();
            } else {
                self.redo.pop_front();
            }
        }
    }
    fn commit(&mut self, before: Document) {
        self.redo.clear();
        self.undo.push_back(Snapshot::new(before));
        self.trim();
    }
}
pub struct Workspace {
    pub document: Document,
    pub selected: HashSet<String>,
    history: History,
    revision: u64,
    saved_revision: u64,
}
impl Workspace {
    pub fn new(document: Document) -> Self {
        Self {
            document,
            selected: HashSet::new(),
            history: History::default(),
            revision: 0,
            saved_revision: 0,
        }
    }
    pub fn dirty(&self) -> bool {
        self.revision != self.saved_revision
    }
    pub fn mark_saved(&mut self) {
        self.saved_revision = self.revision;
    }
    pub fn mark_dirty(&mut self) {
        self.revision += 1;
    }
    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
    pub(crate) fn restore_history(&mut self, saved: SavedHistory) {
        self.history.undo = saved.undo.into_iter().map(Snapshot::new).collect();
        self.history.redo = saved.redo.into_iter().map(Snapshot::new).collect();
        self.history.trim();
    }
    pub(crate) fn history_for_save(&self, budget: usize) -> Result<SavedHistory, String> {
        let mut saved = SavedHistory {
            version: 1,
            ..Default::default()
        };
        let mut remaining = budget.saturating_sub(128);
        let mut undo = self.history.undo.iter().rev();
        let mut redo = self.history.redo.iter().rev();
        // Keep a contiguous chain from the current document on each side.
        // Alternating retains the nearest undo and redo even when disk space is limited.
        loop {
            let mut advanced = false;
            for (iter, target) in [(&mut undo, &mut saved.undo), (&mut redo, &mut saved.redo)] {
                if let Some(snapshot) = iter.next() {
                    let bytes = serde_json::to_vec(&snapshot.document)
                        .map_err(|e| e.to_string())?
                        .len()
                        + 1;
                    if bytes <= remaining {
                        remaining -= bytes;
                        target.push(snapshot.document.clone());
                        advanced = true;
                    } else {
                        // Older states must not jump over a missing intermediate state.
                        for _ in iter.by_ref() {}
                    }
                }
            }
            if !advanced {
                break;
            }
        }
        saved.undo.reverse();
        saved.redo.reverse();
        Ok(saved)
    }
    pub fn finish_edit(&mut self, before: Document) -> bool {
        if before == self.document {
            return false;
        }
        self.history.commit(before);
        self.revision += 1;
        self.prune_selection();
        true
    }
    pub fn edit(&mut self, edit: impl FnOnce(&mut Document)) {
        let before = self.document.clone();
        edit(&mut self.document);
        self.finish_edit(before);
    }
    pub fn undo(&mut self) {
        if let Some(snapshot) = self.history.undo.pop_back() {
            let current = std::mem::replace(&mut self.document, snapshot.document);
            self.history.redo.push_back(Snapshot::new(current));
            self.history.trim();
            self.revision += 1;
            self.prune_selection();
        }
    }
    pub fn redo(&mut self) {
        if let Some(snapshot) = self.history.redo.pop_back() {
            let current = std::mem::replace(&mut self.document, snapshot.document);
            self.history.undo.push_back(Snapshot::new(current));
            self.history.trim();
            self.revision += 1;
            self.prune_selection();
        }
    }
    pub fn prune_selection(&mut self) {
        self.selected.retain(|id| {
            self.document
                .elements
                .iter()
                .any(|e| &e.meta().id == id && self.document.editable(e))
        });
    }
    pub fn add(&mut self, element: Element) -> Result<(), String> {
        if self.document.elements.len() >= MAX_ELEMENTS {
            return Err("已达到 10,000 个元素的上限".into());
        }
        let points = self
            .document
            .elements
            .iter()
            .chain(std::iter::once(&element))
            .map(|e| {
                if let Element::Stroke(v) = e {
                    v.points.len()
                } else {
                    0
                }
            })
            .sum::<usize>();
        if points > MAX_TOTAL_POINTS {
            return Err("笔迹总点数超过 1,000,000 上限".into());
        }
        let id = element.meta().id.clone();
        self.edit(|doc| doc.elements.push(element));
        self.selected = HashSet::from([id]);
        Ok(())
    }
    pub fn select_all(&mut self) {
        self.selected = self
            .document
            .elements
            .iter()
            .filter(|e| self.document.editable(e))
            .map(|e| e.meta().id.clone())
            .collect();
    }
    pub fn select_at(&mut self, point: Point, tolerance: f32, additive: bool) -> bool {
        let hit = self
            .document
            .render_order()
            .into_iter()
            .rev()
            .find(|e| self.document.editable(e) && e.hit_test(point, tolerance))
            .map(|e| (e.meta().id.clone(), e.meta().group_id.clone()));
        if let Some((id, group)) = hit {
            let ids: HashSet<_> = self
                .document
                .elements
                .iter()
                .filter(|e| {
                    self.document.editable(e)
                        && (e.meta().id == id || group.is_some() && e.meta().group_id == group)
                })
                .map(|e| e.meta().id.clone())
                .collect();
            if additive {
                if self.selected.contains(&id) {
                    self.selected.retain(|id| !ids.contains(id));
                } else {
                    self.selected.extend(ids);
                }
            } else if !self.selected.contains(&id) {
                self.selected = ids;
            }
            true
        } else {
            if !additive {
                self.selected.clear();
            }
            false
        }
    }
    pub fn delete_selection(&mut self) {
        let ids = self.selected.clone();
        let editable: HashSet<_> = self
            .document
            .elements
            .iter()
            .filter(|e| self.document.editable(e))
            .map(|e| e.meta().id.clone())
            .collect();
        self.edit(|doc| {
            doc.elements
                .retain(|e| !ids.contains(&e.meta().id) || !editable.contains(&e.meta().id))
        });
    }
    pub fn duplicate_selection(&mut self) -> Result<(), String> {
        let sources: Vec<_> = self
            .document
            .elements
            .iter()
            .filter(|e| self.selected.contains(&e.meta().id) && self.document.editable(e))
            .cloned()
            .collect();
        if sources.len() + self.document.elements.len() > MAX_ELEMENTS {
            return Err("复制后元素数量将超过上限".into());
        }
        let ids: HashMap<_, _> = sources
            .iter()
            .map(|e| (e.meta().id.clone(), new_id()))
            .collect();
        let mut groups = HashMap::new();
        let copies: Vec<_> = sources
            .into_iter()
            .map(|mut e| {
                let meta = e.meta_mut();
                meta.id = ids[&meta.id].clone();
                if let Some(group) = &mut meta.group_id {
                    *group = groups.entry(group.clone()).or_insert_with(new_id).clone();
                }
                e.translate([24.0, 24.0]);
                if let Element::Shape(v) = &mut e {
                    for binding in [&mut v.start_binding, &mut v.end_binding] {
                        if let Some(b) = binding {
                            if let Some(new_id) = ids.get(&b.target_id) {
                                b.target_id = new_id.clone();
                            } else {
                                *binding = None;
                            }
                        }
                    }
                }
                e
            })
            .collect();
        self.edit(|doc| doc.elements.extend(copies));
        self.selected = ids.into_values().collect();
        Ok(())
    }
    pub fn move_from(&mut self, before: &Document, delta: Point) {
        for (element, original) in self.document.elements.iter_mut().zip(&before.elements) {
            if self.selected.contains(&original.meta().id) && before.editable(original) {
                *element = original.clone();
                element.translate(delta);
                if let Element::Shape(v) = element {
                    for binding in [&mut v.start_binding, &mut v.end_binding] {
                        if binding
                            .as_ref()
                            .is_some_and(|b| !self.selected.contains(&b.target_id))
                        {
                            *binding = None;
                        }
                    }
                }
            }
        }
        let targets: HashMap<_, _> = self
            .document
            .elements
            .iter()
            .filter(|e| matches!(e, Element::Shape(_)))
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
    pub fn erase_between(&mut self, start: Point, end: Point, radius: f32) {
        let ids: HashSet<_> = self
            .document
            .elements
            .iter()
            .filter(|e| self.document.editable(e) && e.hit_segment(start, end, radius))
            .map(|e| e.meta().id.clone())
            .collect();
        self.document
            .elements
            .retain(|e| !ids.contains(&e.meta().id));
    }
    pub fn selection_bounds(&self) -> Option<Bounds> {
        self.document
            .elements
            .iter()
            .filter(|e| self.selected.contains(&e.meta().id))
            .map(Element::bounds)
            .reduce(Bounds::union)
    }
    pub fn visible_bounds(&self) -> Option<Bounds> {
        self.document
            .elements
            .iter()
            .filter(|e| self.document.visible(e))
            .map(Element::bounds)
            .chain(
                self.document
                    .background_image
                    .iter()
                    .map(|b| Bounds::from_points([b.x, b.y], [b.x + b.width, b.y + b.height])),
            )
            .reduce(Bounds::union)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn stroke(x: f32) -> Element {
        Element::Stroke(Stroke {
            meta: Metadata::new("layer-1"),
            points: vec![[x, 0.0], [x, 100.0]],
            color: "#000".into(),
            size: 2.0,
            brush: "pen".into(),
            opacity: 1.0,
            extra: Extras::new(),
        })
    }
    #[test]
    fn erase_gesture_undo_redo_and_new_edit_invalidates_redo() {
        let mut w = Workspace::new(Document::default());
        w.add(stroke(10.0)).unwrap();
        w.add(stroke(20.0)).unwrap();
        let before = w.document.clone();
        w.erase_between([0.0, 50.0], [30.0, 50.0], 1.0);
        w.finish_edit(before.clone());
        assert!(w.document.elements.is_empty());
        w.undo();
        assert_eq!(w.document, before);
        w.redo();
        assert!(w.document.elements.is_empty());
        w.undo();
        w.add(stroke(30.0)).unwrap();
        assert!(!w.can_redo());
    }
    #[test]
    fn locked_and_hidden_layers_are_protected_from_selection_and_eraser() {
        let mut doc = Document::default();
        doc.elements.push(stroke(10.0));
        doc.layers[0].locked = true;
        let mut w = Workspace::new(doc);
        w.select_all();
        assert!(w.selected.is_empty());
        w.erase_between([0.0, 50.0], [30.0, 50.0], 10.0);
        assert_eq!(w.document.elements.len(), 1);
        w.document.layers[0].locked = false;
        w.document.layers[0].visible = false;
        assert!(!w.select_at([10.0, 50.0], 1.0, false));
    }
    #[test]
    fn import_and_background_changes_are_undoable_together() {
        let mut w = Workspace::new(Document::default());
        let original = w.document.clone();
        w.edit(|d| {
            d.title = "导入文档".into();
            d.bg_color = "#123456".into();
            d.elements.push(stroke(0.0));
        });
        w.undo();
        assert_eq!(w.document, original);
        w.redo();
        assert_eq!(w.document.title, "导入文档");
        assert_eq!(w.document.bg_color, "#123456");
    }
}
