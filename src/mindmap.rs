//! Editable mind maps use ordinary grouped shapes, text, and bound connectors.
mod mermaid;
use crate::{geometry::Bounds, model::*};
use std::collections::{HashMap, HashSet};
pub const PREFIX: &str = "mindmap-topic-";
#[derive(Clone)]
pub struct Topic {
    pub shape: Shape,
    pub text: Text,
    pub parent: Option<String>,
}
pub fn topics(elements: &[Element]) -> Vec<Topic> {
    elements
        .iter()
        .filter_map(|e| {
            let Element::Shape(shape) = e else {
                return None;
            };
            if !matches!(shape.kind, ShapeKind::Rectangle | ShapeKind::Circle)
                || !shape.meta.id.starts_with(PREFIX)
            {
                return None;
            }
            let text = elements.iter().find_map(|e| {
                if let Element::Text(t) = e
                    && t.meta.group_id == shape.meta.group_id
                {
                    Some(t.clone())
                } else {
                    None
                }
            })?;
            let parent = elements.iter().find_map(|e| {
                if let Element::Shape(s) = e
                    && matches!(s.kind, ShapeKind::Line | ShapeKind::Arrow)
                    && s.end_binding
                        .as_ref()
                        .is_some_and(|b| b.target_id == shape.meta.id)
                {
                    s.start_binding.as_ref().map(|b| b.target_id.clone())
                } else {
                    None
                }
            });
            Some(Topic {
                shape: shape.clone(),
                text,
                parent,
            })
        })
        .collect()
}
pub fn selected(elements: &[Element], ids: &HashSet<String>) -> Option<Topic> {
    topics(elements)
        .into_iter()
        .find(|t| ids.contains(&t.shape.meta.id) || ids.contains(&t.text.meta.id))
}
pub fn topic(
    label: &str,
    pos: Point,
    parent: Option<&Topic>,
    layer: &str,
    index: usize,
) -> Vec<Element> {
    let id = format!("{PREFIX}{}", new_id());
    let mut meta = Metadata::new(layer);
    meta.id = id.clone();
    meta.group_id = Some(id.clone());
    let color = if parent.is_none() {
        "#a9583e"
    } else {
        ["#90b888", "#90b4d0", "#b8a0d0", "#d49898", "#d0b888"][index % 5]
    };
    let shape = Shape {
        meta: meta.clone(),
        kind: ShapeKind::Rectangle,
        x: pos[0],
        y: pos[1],
        w: 200.0,
        h: 64.0,
        color: color.into(),
        size: 2.0,
        fill_color: Some("#fffdf9".into()),
        start_binding: None,
        end_binding: None,
        extra: Extras::new(),
    };
    meta.id = format!("{id}-text");
    let text = Text {
        meta,
        x: pos[0] + 12.0,
        y: pos[1] + 19.0,
        width: 176.0,
        height: 30.0,
        content: label.into(),
        font_size: 20.0,
        color: "#2b241d".into(),
        extra: Extras::from([("textAlign".into(), serde_json::json!("center"))]),
    };
    let mut elements = vec![];
    if let Some(parent) = parent {
        let x = parent.shape.x + parent.shape.w;
        let y = parent.shape.y + parent.shape.h * 0.5;
        let mut meta = Metadata::new(layer);
        meta.id = format!("{id}-branch");
        elements.push(Element::Shape(Shape {
            meta,
            kind: ShapeKind::Line,
            x,
            y,
            w: pos[0] - x,
            h: pos[1] + 32.0 - y,
            color: color.into(),
            size: 2.0,
            fill_color: None,
            start_binding: Some(Binding {
                target_id: parent.shape.meta.id.clone(),
                anchor_x: 1.0,
                anchor_y: 0.5,
            }),
            end_binding: Some(Binding {
                target_id: id,
                anchor_x: 0.0,
                anchor_y: 0.5,
            }),
            extra: Extras::new(),
        }));
    }
    elements.extend([Element::Shape(shape), Element::Text(text)]);
    elements
}
pub fn layout(document: &mut Document, root_id: &str) -> Result<(), String> {
    let list = topics(&document.elements);
    let map: HashMap<_, _> = list.iter().map(|t| (t.shape.meta.id.clone(), t)).collect();
    let mut root = map.get(root_id).ok_or("请先选中思维导图主题")?;
    let mut visited = HashSet::new();
    while let Some(parent) = root.parent.as_ref().and_then(|p| map.get(p)) {
        if !visited.insert(root.shape.meta.id.clone()) {
            return Err("思维导图包含循环连接".into());
        }
        root = parent;
    }
    let mut children: HashMap<String, Vec<String>> = HashMap::new();
    let boxes: HashMap<_, _> = list
        .iter()
        .map(|t| {
            (
                t.shape.meta.id.clone(),
                Element::Shape(t.shape.clone())
                    .bounds()
                    .union(Element::Text(t.text.clone()).bounds()),
            )
        })
        .collect();
    for t in &list {
        if let Some(p) = &t.parent {
            children
                .entry(p.clone())
                .or_default()
                .push(t.shape.meta.id.clone());
        }
    }
    fn measure(
        id: &str,
        children: &HashMap<String, Vec<String>>,
        boxes: &HashMap<String, Bounds>,
        heights: &mut HashMap<String, f32>,
        active: &mut HashSet<String>,
    ) -> Result<f32, String> {
        if !active.insert(id.into()) || active.len() > 500 {
            return Err("思维导图包含循环或深度超过 500".into());
        }
        let mut h = 0.0;
        if let Some(kids) = children.get(id) {
            for kid in kids {
                h += measure(kid, children, boxes, heights, active)? + 32.0;
            }
            h = (h - 32.0).max(boxes[id].height());
        } else {
            h = boxes[id].height();
        }
        active.remove(id);
        heights.insert(id.into(), h);
        Ok(h)
    }
    let mut heights = HashMap::new();
    measure(
        &root.shape.meta.id,
        &children,
        &boxes,
        &mut heights,
        &mut HashSet::new(),
    )?;
    fn place(
        id: &str,
        x: f32,
        top: f32,
        children: &HashMap<String, Vec<String>>,
        boxes: &HashMap<String, Bounds>,
        heights: &HashMap<String, f32>,
        positions: &mut HashMap<String, Point>,
    ) {
        positions.insert(
            id.into(),
            [x, top + (heights[id] - boxes[id].height()) * 0.5],
        );
        let mut y = top;
        if let Some(kids) = children.get(id) {
            for kid in kids {
                place(
                    kid,
                    x + boxes[id].width() + 96.0,
                    y,
                    children,
                    boxes,
                    heights,
                    positions,
                );
                y += heights[kid] + 32.0;
            }
        }
    }
    let mut positions = HashMap::new();
    place(
        &root.shape.meta.id,
        boxes[&root.shape.meta.id].min[0],
        boxes[&root.shape.meta.id].center()[1] - heights[&root.shape.meta.id] * 0.5,
        &children,
        &boxes,
        &heights,
        &mut positions,
    );
    let deltas: HashMap<_, _> = list
        .iter()
        .filter_map(|t| {
            positions.get(&t.shape.meta.id).map(|p| {
                (
                    t.shape.meta.id.clone(),
                    [
                        p[0] - boxes[&t.shape.meta.id].min[0],
                        p[1] - boxes[&t.shape.meta.id].min[1],
                    ],
                )
            })
        })
        .collect();
    for e in &mut document.elements {
        if let Some(group) = &e.meta().group_id
            && let Some(d) = deltas.get(group)
        {
            e.translate(*d);
        }
    }
    reconnect(document);
    Ok(())
}
fn reconnect(document: &mut Document) {
    let targets: HashMap<_, _> = document
        .elements
        .iter()
        .map(|e| (e.meta().id.clone(), (e.local_bounds(), e.meta().rotation)))
        .collect();
    for e in &mut document.elements {
        if let Element::Shape(s) = e
            && let (Some(a), Some(b)) = (&s.start_binding, &s.end_binding)
            && let (Some(ar), Some(br)) = (targets.get(&a.target_id), targets.get(&b.target_id))
        {
            let from = crate::geometry::rotate(
                [
                    ar.0.min[0] + ar.0.width() * a.anchor_x,
                    ar.0.min[1] + ar.0.height() * a.anchor_y,
                ],
                ar.0.center(),
                ar.1,
            );
            let to = crate::geometry::rotate(
                [
                    br.0.min[0] + br.0.width() * b.anchor_x,
                    br.0.min[1] + br.0.height() * b.anchor_y,
                ],
                br.0.center(),
                br.1,
            );
            s.x = from[0];
            s.y = from[1];
            s.w = to[0] - from[0];
            s.h = to[1] - from[1];
        }
    }
}
pub fn import_mermaid(source: &str, layer: &str) -> Result<Vec<Element>, String> {
    if source.len() > 100_000 {
        return Err("图表源文本过长".into());
    }
    let lines: Vec<_> = source
        .lines()
        .map(str::trim_end)
        .filter(|l| {
            !l.trim().is_empty()
                && !l.trim().starts_with("%%")
                && !l.trim().starts_with(char::from(96))
        })
        .collect();
    let first = lines.first().ok_or("请输入 Mermaid 文本")?.trim();
    if first == "mindmap" {
        return mermaid::import_mindmap(&lines, layer);
    }
    mermaid::import(&lines, layer)
}
pub fn bounds(elements: &[Element]) -> Option<Bounds> {
    elements.iter().map(Element::bounds).reduce(Bounds::union)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mermaid_shapes_branch_labels_directions_and_cycles_are_editable() {
        let source = "flowchart TD\nA[开始]-->B{有效?}\nB-->|是|C(处理)\nB-->|否|D[错误]\nC-->E((结束))\nD-->E";
        let elements = import_mermaid(source, "layer-1").unwrap();
        let t = topics(&elements);
        assert_eq!(t.len(), 5);
        assert!(t.iter().any(|t| t.text.content == "有效?"
            && (t.shape.meta.rotation - std::f32::consts::FRAC_PI_4).abs() < 0.001));
        assert!(
            t.iter()
                .any(|t| t.text.content == "结束" && t.shape.kind == ShapeKind::Circle)
        );
        for label in ["是", "否"] {
            assert!(
                elements
                    .iter()
                    .any(|e| matches!(e,Element::Text(t) if t.content==label))
            );
        }
        for (i, a) in t.iter().enumerate() {
            for b in t.iter().skip(i + 1) {
                assert!(
                    !Element::Shape(a.shape.clone())
                        .bounds()
                        .intersects(Element::Shape(b.shape.clone()).bounds())
                );
            }
        }
        let mut doc = Document {
            elements,
            ..Default::default()
        };
        doc.normalize_and_validate().unwrap();
        let export = crate::svg::export(&doc).unwrap();
        assert!(
            export.contains("是") && export.contains("<ellipse") && export.contains("rotate(45")
        );
        for direction in ["LR", "RL", "TD", "BT"] {
            let elements = import_mermaid(
                &format!("graph {direction}\n A --> B --> C\n C -->|回退|B"),
                "layer-1",
            )
            .unwrap();
            let t = topics(&elements);
            assert_eq!(t.len(), 3);
            let delta = if matches!(direction, "LR" | "RL") {
                t[1].shape.x - t[0].shape.x
            } else {
                t[1].shape.y - t[0].shape.y
            };
            assert_eq!(delta > 0.0, matches!(direction, "LR" | "TD"));
        }
        let elements =
            import_mermaid("graph LR; A[\"x; y --> z\"] --> B; B((完成))", "layer-1").unwrap();
        let t = topics(&elements);
        assert_eq!(t[0].text.content, "x; y --> z");
        assert_eq!(t[1].shape.kind, ShapeKind::Circle);
        assert!(import_mermaid("graph LR\nA[缺少结束", "layer-1").is_err());
    }
    #[test]
    fn mermaid_mindmap_produces_editable_nonoverlapping_tree() {
        let elements = import_mermaid(
            "mindmap\n  root((项目))\n    分支一\n      细节\n    分支二",
            "layer-1",
        )
        .unwrap();
        let t = topics(&elements);
        assert_eq!(t.len(), 4);
        assert_eq!(t.iter().filter(|t| t.parent.is_none()).count(), 1);
        assert!((t[1].shape.y - t[3].shape.y).abs() >= 64.0);
    }
    #[test]
    fn graph_parser_preserves_labels_and_rejects_unrecognized_syntax() {
        let e = import_mermaid("flowchart LR\nA[开始] --> B[结束]", "layer-1").unwrap();
        assert_eq!(topics(&e).len(), 2);
        assert!(
            e.iter()
                .any(|e| matches!(e,Element::Text(t)if t.content=="开始"))
        );
        assert!(import_mermaid("sequenceDiagram", "layer-1").is_err());
    }
}
