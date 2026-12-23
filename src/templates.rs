//! Templates contain editable native elements, instantiated with fresh IDs by Workspace::paste.
use crate::model::*;
pub const BUILTINS: [(&str, &str); 9] = [
    ("mindmap", "思维导图"),
    ("flow", "流程图"),
    ("kanban", "看板"),
    ("swot", "SWOT 分析"),
    ("quadrants", "四象限"),
    ("meeting", "会议记录"),
    ("wireframe", "界面线框"),
    ("network", "网络图"),
    ("cornell", "康奈尔笔记"),
];
fn card(label: &str, x: f32, y: f32, w: f32, h: f32, color: &str, layer: &str) -> Vec<Element> {
    let mut meta = Metadata::new(layer);
    meta.group_id = Some(new_id());
    let shape = Element::Shape(Shape {
        meta: meta.clone(),
        kind: ShapeKind::Rectangle,
        x,
        y,
        w,
        h,
        color: color.into(),
        size: 2.0,
        fill_color: Some("#fffdf9".into()),
        start_binding: None,
        end_binding: None,
        extra: Extras::new(),
    });
    meta.id = new_id();
    vec![
        shape,
        Element::Text(Text {
            meta,
            x: x + 16.0,
            y: y + 16.0,
            width: w - 32.0,
            height: 34.0,
            content: label.into(),
            font_size: 22.0,
            color: "#2b241d".into(),
            extra: Extras::new(),
        }),
    ]
}
pub fn create(id: &str, layer: &str) -> Result<Vec<Element>, String> {
    if id == "mindmap" {
        return crate::mindmap::import_mermaid(
            "mindmap\n  root((中心主题))\n    想法一\n      具体行动\n    想法二\n    想法三",
            layer,
        );
    }
    if id == "flow" {
        return crate::mindmap::import_mermaid(
            "flowchart LR\nA[开始] --> B[分析问题] --> C[执行方案] --> D[完成]",
            layer,
        );
    }
    let mut elements = vec![];
    match id {
        "wireframe" => {
            elements.extend(card("应用标题", 0.0, 0.0, 760.0, 520.0, "#6f675c", layer));
            elements.extend(card("导航", 20.0, 80.0, 160.0, 410.0, "#90b4d0", layer));
            for i in 0..3 {
                elements.extend(card(
                    &format!("菜单 {}", i + 1),
                    35.0,
                    135.0 + i as f32 * 65.0,
                    130.0,
                    55.0,
                    "#b8a0d0",
                    layer,
                ));
            }
            elements.extend(card(
                "数据概览",
                210.0,
                80.0,
                245.0,
                160.0,
                "#90b888",
                layer,
            ));
            elements.extend(card(
                "统计信息",
                475.0,
                80.0,
                245.0,
                160.0,
                "#90b4d0",
                layer,
            ));
            elements.extend(card(
                "内容区 / 输入框",
                210.0,
                270.0,
                510.0,
                170.0,
                "#d0b888",
                layer,
            ));
        }
        "network" => {
            return crate::mindmap::import_mermaid(
                "flowchart LR\nA[客户端] --> B[网关]\nB --> C[服务]\nB --> D[数据库]",
                layer,
            );
        }
        "cornell" => {
            elements.extend(card(
                "康奈尔笔记 · 主题 / 日期",
                0.0,
                0.0,
                720.0,
                640.0,
                "#a9583e",
                layer,
            ));
            elements.extend(card(
                "提示 / 关键词",
                16.0,
                76.0,
                195.0,
                400.0,
                "#90b4d0",
                layer,
            ));
            elements.extend(card("笔记区", 230.0, 76.0, 474.0, 400.0, "#90b888", layer));
            elements.extend(card("总结", 16.0, 495.0, 688.0, 125.0, "#d0b888", layer));
        }
        "kanban" => {
            for (i, (label, color)) in [
                ("待办", "#b8a0d0"),
                ("进行中", "#90b4d0"),
                ("已完成", "#90b888"),
            ]
            .iter()
            .enumerate()
            {
                elements.extend(card(
                    label,
                    i as f32 * 280.0,
                    0.0,
                    250.0,
                    420.0,
                    color,
                    layer,
                ));
                elements.extend(card(
                    "写下任务",
                    i as f32 * 280.0 + 16.0,
                    76.0,
                    218.0,
                    100.0,
                    color,
                    layer,
                ));
            }
        }
        "swot" | "quadrants" => {
            let labels = if id == "swot" {
                [
                    "优势 Strengths",
                    "劣势 Weaknesses",
                    "机会 Opportunities",
                    "威胁 Threats",
                ]
            } else {
                ["重要且紧急", "重要不紧急", "不重要但紧急", "不重要不紧急"]
            };
            for (i, label) in labels.iter().enumerate() {
                elements.extend(card(
                    label,
                    (i % 2) as f32 * 380.0,
                    (i / 2) as f32 * 250.0,
                    360.0,
                    230.0,
                    ["#90b888", "#90b4d0", "#d0b888", "#d49898"][i],
                    layer,
                ));
            }
        }
        "meeting" => {
            elements.extend(card(
                "会议主题 / 日期 / 参会人",
                0.0,
                0.0,
                760.0,
                90.0,
                "#a9583e",
                layer,
            ));
            for (i, label) in ["议程与讨论", "决定与结论", "待办与负责人"]
                .iter()
                .enumerate()
            {
                elements.extend(card(
                    label,
                    0.0,
                    120.0 + i as f32 * 160.0,
                    760.0,
                    140.0,
                    "#90b4d0",
                    layer,
                ));
            }
        }
        _ => return Err("未知模板".into()),
    }
    Ok(elements)
}
