//! Mermaid's supported flowchart subset becomes ordinary editable shapes and text.
use super::*;
use crate::geometry::rotate;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Rect,
    Round,
    Circle,
    Diamond,
}
struct Node {
    id: String,
    label: String,
    style: Style,
}
struct Edge {
    from: usize,
    to: usize,
    label: Option<String>,
    arrow: bool,
}

fn clean(value: &str) -> String {
    value
        .trim()
        .trim_matches('"')
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
}
fn node<'a>(source: &'a str, nodes: &mut Vec<Node>) -> Result<(usize, &'a str), String> {
    let source = source.trim_start();
    let end = source
        .char_indices()
        .find(|(i, c)| {
            (!c.is_alphanumeric() && *c != '_' && *c != '-')
                || source[*i..].starts_with("--")
                || source[*i..].starts_with("-.")
        })
        .map_or(source.len(), |(i, _)| i);
    let id = &source[..end];
    if id.is_empty() {
        return Err(format!("无法识别节点：{source}"));
    }
    let mut rest = source[end..].trim_start();
    let mut explicit = None;
    for (open, close, style) in [
        ("((", "))", Style::Circle),
        ("[", "]", Style::Rect),
        ("(", ")", Style::Round),
        ("{", "}", Style::Diamond),
    ] {
        if let Some(inner) = rest.strip_prefix(open) {
            let mut quoted = false;
            let mut escaped = false;
            let mut found = None;
            for (i, c) in inner.char_indices() {
                if c == '"' && !escaped {
                    quoted = !quoted;
                }
                if !quoted && inner[i..].starts_with(close) {
                    found = Some(i);
                    break;
                }
                escaped = c == '\\' && !escaped;
            }
            let at = found.ok_or_else(|| format!("节点 {id} 缺少结束 {close}"))?;
            explicit = Some((clean(&inner[..at]), style));
            rest = inner[at + close.len()..].trim_start();
            break;
        }
    }
    if let Some(class) = rest.strip_prefix(":::") {
        let end = class
            .find(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
            .unwrap_or(class.len());
        rest = class[end..].trim_start();
    }
    let index = if let Some(index) = nodes.iter().position(|n| n.id == id) {
        index
    } else {
        if nodes.len() >= 500 {
            return Err("单次最多导入 500 个节点".into());
        }
        nodes.push(Node {
            id: id.into(),
            label: id.into(),
            style: Style::Rect,
        });
        nodes.len() - 1
    };
    if let Some((label, style)) = explicit {
        nodes[index].label = label;
        nodes[index].style = style;
    }
    Ok((index, rest))
}
fn edge(source: &str) -> Result<(bool, Option<String>, &str), String> {
    let (arrow, mut label, mut rest) = if let Some(rest) = source.strip_prefix("-.->") {
        (true, None, rest)
    } else if let Some(rest) = source.strip_prefix("-->") {
        (true, None, rest)
    } else if let Some(rest) = source.strip_prefix("==>") {
        (true, None, rest)
    } else if let Some(rest) = source
        .strip_prefix("---")
        .or_else(|| source.strip_prefix("==="))
        .or_else(|| source.strip_prefix("-.-"))
    {
        (false, None, rest)
    } else if let Some(tail) = source.strip_prefix("--") {
        if let Some(at) = tail.find("-->") {
            (true, Some(clean(&tail[..at])), &tail[at + 3..])
        } else {
            (false, None, tail)
        }
    } else {
        return Err(format!("暂不支持的 Mermaid 连接：{source}"));
    };
    rest = rest.trim_start();
    if let Some(tail) = rest.strip_prefix('|') {
        let end = tail.find('|').ok_or("箭头标签缺少结束 |")?;
        label = Some(clean(&tail[..end]));
        rest = tail[end + 1..].trim_start();
    }
    Ok((arrow, label.filter(|s| !s.is_empty()), rest))
}
fn statements(lines: &[&str]) -> Result<Vec<String>, String> {
    let mut statements = vec![];
    for line in lines {
        let mut start = 0;
        let mut depth = 0usize;
        let mut quoted = false;
        let mut pipe = false;
        let mut escaped = false;
        for (i, c) in line.char_indices() {
            if c == '"' && !escaped {
                quoted = !quoted;
            }
            if !quoted {
                if "[({".contains(c) && !pipe {
                    depth += 1;
                }
                if "])}".contains(c) && !pipe {
                    depth = depth.saturating_sub(1);
                }
                if c == '|' && depth == 0 {
                    pipe = !pipe;
                }
                if c == ';' && depth == 0 && !pipe {
                    if !line[start..i].trim().is_empty() {
                        statements.push(line[start..i].trim().into());
                    }
                    start = i + 1;
                }
            }
            escaped = c == '\\' && !escaped;
        }
        if quoted || depth > 0 || pipe {
            return Err("Mermaid 节点或标签缺少结束符".into());
        }
        if !line[start..].trim().is_empty() {
            statements.push(line[start..].trim().into());
        }
    }
    Ok(statements)
}
pub(super) fn import(lines: &[&str], layer: &str) -> Result<Vec<Element>, String> {
    let statements = statements(lines)?;
    let header: Vec<_> = statements
        .first()
        .ok_or("请输入 Mermaid 文本")?
        .split_whitespace()
        .collect();
    if !matches!(header.first(), Some(&"flowchart" | &"graph")) {
        return Err("当前支持 Mermaid mindmap / flowchart / graph".into());
    }
    let direction = header.get(1).copied().unwrap_or("TD");
    if header.len() > 2 || !["LR", "RL", "TD", "TB", "BT"].contains(&direction) {
        return Err("不支持的 Mermaid 布局方向".into());
    }
    let mut nodes = vec![];
    let mut edges = vec![];
    let mut subgraph = 0usize;
    for statement in statements.iter().skip(1) {
        let first = statement.split_whitespace().next().unwrap_or("");
        if first == "subgraph" {
            subgraph += 1;
            continue;
        }
        if first == "end" {
            subgraph = subgraph.saturating_sub(1);
            continue;
        }
        if subgraph > 0
            || [
                "style",
                "classDef",
                "class",
                "click",
                "linkStyle",
                "direction",
            ]
            .contains(&first)
            || statement.starts_with("%%")
        {
            continue;
        }
        let (mut from, mut rest) = node(statement, &mut nodes)?;
        while !rest.is_empty() && !rest.starts_with("%%") {
            let (arrow, label, tail) = edge(rest)?;
            let (to, tail) = node(tail, &mut nodes)?;
            if from != to {
                if edges.len() >= 2000 {
                    return Err("单次最多导入 2,000 条连线".into());
                }
                edges.push(Edge {
                    from,
                    to,
                    label,
                    arrow,
                });
            }
            from = to;
            rest = tail;
        }
    }
    if nodes.is_empty() {
        return Err("图表中没有可导入的节点".into());
    }
    layout(&nodes, &edges, direction, layer)
}
pub(super) fn import_mindmap(lines: &[&str], layer: &str) -> Result<Vec<Element>, String> {
    let mut nodes = vec![];
    let mut edges = vec![];
    let mut stack: Vec<(usize, usize)> = vec![];
    for raw in lines.iter().skip(1) {
        let depth = raw.len() - raw.trim_start().len();
        let raw = raw.trim();
        if raw.starts_with(":::") || raw.starts_with("%%") {
            continue;
        }
        let raw = raw.split("::icon(").next().unwrap_or(raw).trim();
        if raw.is_empty() {
            continue;
        }
        if nodes.len() >= 500 {
            return Err("单次最多导入 500 个主题".into());
        }
        while stack.last().is_some_and(|s| s.0 >= depth) {
            stack.pop();
        }
        let mut parsed = vec![];
        let (label, style) = match node(raw, &mut parsed) {
            Ok((index, "")) => (parsed[index].label.clone(), parsed[index].style),
            _ => (clean(raw), Style::Rect),
        };
        let index = nodes.len();
        if index > 0 && stack.is_empty() {
            return Err("mindmap 只能有一个根主题，请缩进子主题".into());
        }
        nodes.push(Node {
            id: index.to_string(),
            label,
            style: if index == 0 { Style::Circle } else { style },
        });
        if let Some((_, parent)) = stack.last() {
            edges.push(Edge {
                from: *parent,
                to: index,
                label: None,
                arrow: false,
            });
        }
        stack.push((depth, index));
    }
    if nodes.is_empty() {
        return Err("mindmap 中没有主题".into());
    }
    layout(&nodes, &edges, "LR", layer)
}
fn layout(
    nodes: &[Node],
    edges: &[Edge],
    direction: &str,
    layer: &str,
) -> Result<Vec<Element>, String> {
    let n = nodes.len();
    let mut incoming = vec![0usize; n];
    let mut outgoing = vec![vec![]; n];
    for e in edges {
        incoming[e.to] += 1;
        outgoing[e.from].push(e.to);
    }
    let mut ranks = vec![0usize; n];
    let mut done = vec![false; n];
    let mut queue: VecDeque<_> = (0..n).filter(|&i| incoming[i] == 0).collect();
    let mut remaining = n;
    while remaining > 0 {
        // A stable break point also handles a graph made entirely of cycles.
        if queue.is_empty() {
            queue.push_back((0..n).find(|&i| !done[i]).unwrap());
        }
        while let Some(i) = queue.pop_front() {
            if done[i] {
                continue;
            }
            done[i] = true;
            remaining -= 1;
            for &j in &outgoing[i] {
                if !done[j] {
                    ranks[j] = ranks[j].max(ranks[i] + 1);
                    incoming[j] = incoming[j].saturating_sub(1);
                    if incoming[j] == 0 {
                        queue.push_back(j);
                    }
                }
            }
        }
    }
    let sizes: Vec<_> = nodes
        .iter()
        .map(|node| {
            let width = node
                .label
                .lines()
                .map(|l| {
                    l.chars()
                        .map(|c| if c.is_ascii() { 10.0 } else { 19.0 })
                        .sum::<f32>()
                })
                .fold(0.0, f32::max)
                .clamp(100.0, 520.0);
            let height = (node.label.lines().count() as f32 * 25.0 + 28.0).max(64.0);
            match node.style {
                Style::Diamond => [
                    (width + 72.0).max(height * 1.5),
                    (width + 72.0).max(height * 1.5),
                ],
                Style::Circle => {
                    let d = (width + 44.0).max(height);
                    [d, d]
                }
                _ => [width + 40.0, height],
            }
        })
        .collect();
    let horizontal = matches!(direction, "LR" | "RL");
    let reverse = matches!(direction, "RL" | "BT");
    let mut positions = vec![[0.0, 0.0]; n];
    let mut cursor = 0.0;
    for rank in 0..=ranks.iter().copied().max().unwrap_or(0) {
        let group: Vec<_> = (0..n).filter(|&i| ranks[i] == rank).collect();
        let cross_total = group
            .iter()
            .map(|&i| sizes[i][usize::from(horizontal)])
            .sum::<f32>()
            + group.len().saturating_sub(1) as f32 * 48.0;
        let extent = group
            .iter()
            .map(|&i| sizes[i][usize::from(!horizontal)])
            .fold(0.0, f32::max);
        let mut cross = -cross_total * 0.5;
        for &i in &group {
            let along = if reverse {
                -cursor - sizes[i][usize::from(!horizontal)]
            } else {
                cursor
            };
            positions[i] = if horizontal {
                [along, cross]
            } else {
                [cross, along]
            };
            cross += sizes[i][usize::from(horizontal)] + 48.0;
        }
        cursor += extent + 104.0;
    }
    let mut result = vec![];
    let mut shapes = vec![];
    for (i, node) in nodes.iter().enumerate() {
        let [x, y] = positions[i];
        let [w, h] = sizes[i];
        let mut elements = topic(&node.label, [x, y], None, layer, i);
        for element in &mut elements {
            match element {
                Element::Shape(s) => {
                    s.w = w;
                    s.h = h;
                    if node.style == Style::Diamond {
                        let side = w / std::f32::consts::SQRT_2;
                        s.x = x + (w - side) * 0.5;
                        s.y = y + (h - side) * 0.5;
                        s.w = side;
                        s.h = side;
                        s.meta.rotation = std::f32::consts::FRAC_PI_4;
                    } else if matches!(node.style, Style::Circle | Style::Round) {
                        s.kind = ShapeKind::Circle;
                    }
                    shapes.push(s.clone());
                }
                Element::Text(t) => {
                    let text_height = node.label.lines().count().max(1) as f32 * 25.0;
                    t.x = x + 18.0;
                    t.y = y + (h - text_height) * 0.5;
                    t.width = w - 36.0;
                    t.height = text_height;
                }
                _ => {}
            }
        }
        result.extend(elements);
    }
    for edge in edges {
        let a = &shapes[edge.from];
        let b = &shapes[edge.to];
        let (start, start_binding) = anchor(a, b);
        let (end, end_binding) = anchor(b, a);
        result.push(Element::Shape(Shape {
            meta: Metadata::new(layer),
            kind: if edge.arrow {
                ShapeKind::Arrow
            } else {
                ShapeKind::Line
            },
            x: start[0],
            y: start[1],
            w: end[0] - start[0],
            h: end[1] - start[1],
            color: "#64748b".into(),
            size: 2.0,
            fill_color: None,
            start_binding: Some(start_binding),
            end_binding: Some(end_binding),
            extra: Extras::new(),
        }));
        if let Some(label) = &edge.label {
            let width = (label.chars().count() as f32 * 16.0 + 12.0).max(40.0);
            result.push(Element::Text(Text {
                meta: Metadata::new(layer),
                x: (start[0] + end[0] - width) * 0.5,
                y: (start[1] + end[1]) * 0.5 - 12.0,
                width,
                height: 26.0,
                content: label.clone(),
                font_size: 16.0,
                color: "#475569".into(),
                extra: Extras::from([
                    ("textAlign".into(), serde_json::json!("center")),
                    ("backgroundColor".into(), serde_json::json!("#fffdf9")),
                ]),
            }));
        }
    }
    Ok(result)
}
fn anchor(shape: &Shape, target: &Shape) -> (Point, Binding) {
    let center = [shape.x + shape.w * 0.5, shape.y + shape.h * 0.5];
    let toward = [target.x + target.w * 0.5, target.y + target.h * 0.5];
    let local = rotate(toward, center, -shape.meta.rotation);
    let dx = (local[0] - center[0]) / (shape.w * 0.5).max(0.001);
    let dy = (local[1] - center[1]) / (shape.h * 0.5).max(0.001);
    let denominator = if shape.kind == ShapeKind::Circle {
        dx.hypot(dy)
    } else {
        dx.abs().max(dy.abs())
    }
    .max(0.001);
    let ax = 0.5 + dx / denominator * 0.5;
    let ay = 0.5 + dy / denominator * 0.5;
    (
        rotate(
            [shape.x + ax * shape.w, shape.y + ay * shape.h],
            center,
            shape.meta.rotation,
        ),
        Binding {
            target_id: shape.meta.id.clone(),
            anchor_x: ax,
            anchor_y: ay,
        },
    )
}
