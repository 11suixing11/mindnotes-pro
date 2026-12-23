//! Full-document SVG export, including visible layers and embedded raster images.
use crate::{geometry::Bounds, model::*};
use std::fmt::Write;
fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
pub fn export(document: &Document) -> Result<String, String> {
    export_with_background(document, true)
}
pub fn export_with_background(
    document: &Document,
    include_background: bool,
) -> Result<String, String> {
    let elements = document.render_order();
    let bounds = elements
        .iter()
        .map(|e| e.bounds())
        .chain(
            document
                .background_image
                .iter()
                .filter(|_| include_background)
                .map(|b| Bounds::from_points([b.x, b.y], [b.x + b.width, b.y + b.height])),
        )
        .reduce(Bounds::union)
        .ok_or("画布中没有可导出的内容")?
        .expand(24.0);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{} {} {} {}\">\n",
        bounds.width().ceil(),
        bounds.height().ceil(),
        bounds.min[0],
        bounds.min[1],
        bounds.width(),
        bounds.height()
    );
    writeln!(svg, "<title>{}</title>", xml(&document.title)).unwrap();
    if include_background {
        writeln!(
            svg,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
            bounds.min[0],
            bounds.min[1],
            bounds.width(),
            bounds.height(),
            xml(&document.bg_color)
        )
        .unwrap();
        if let Some(bg) = &document.background_image {
            if bg.fit == "tile" {
                writeln!(svg,"<defs><pattern id=\"paper-image\" patternUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"><image width=\"{}\" height=\"{}\" href=\"{}\" preserveAspectRatio=\"none\"/></pattern></defs>",bg.x,bg.y,bg.width,bg.height,bg.width,bg.height,xml(&bg.data_url)).unwrap();
                writeln!(
                    svg,
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#paper-image)\"/>",
                    bounds.min[0],
                    bounds.min[1],
                    bounds.width(),
                    bounds.height()
                )
                .unwrap();
            } else {
                writeln!(svg,"<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" href=\"{}\" preserveAspectRatio=\"xMidYMid slice\"/>",bg.x,bg.y,bg.width,bg.height,xml(&bg.data_url)).unwrap();
            }
        }
        if document.background_style != Background::Plain {
            let pattern = match document.background_style {
                Background::Dots => {
                    "<circle cx=\"0\" cy=\"0\" r=\"1\" fill=\"#8c7658\" fill-opacity=\"0.12\"/>"
                }
                Background::Grid => {
                    "<path d=\"M 24 0 L 0 0 0 24\" fill=\"none\" stroke=\"#8c7658\" stroke-opacity=\"0.1\"/>"
                }
                _ => "<path d=\"M 0 0 H 24\" stroke=\"#8c7658\" stroke-opacity=\"0.1\"/>",
            };
            writeln!(svg,"<defs><pattern id=\"paper-grid\" patternUnits=\"userSpaceOnUse\" width=\"24\" height=\"24\">{pattern}</pattern></defs>").unwrap();
            writeln!(
                svg,
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#paper-grid)\"/>",
                bounds.min[0],
                bounds.min[1],
                bounds.width(),
                bounds.height()
            )
            .unwrap();
            if document.background_style == Background::Notebook {
                writeln!(
                    svg,
                    "<path d=\"M 80 {} V {}\" stroke=\"#a9583e\" stroke-opacity=\"0.22\"/>",
                    bounds.min[1], bounds.max[1]
                )
                .unwrap();
            }
        }
    }
    for element in elements {
        let center = element.local_bounds().center();
        writeln!(
            svg,
            "<g transform=\"rotate({} {} {})\">",
            element.meta().rotation.to_degrees(),
            center[0],
            center[1]
        )
        .unwrap();
        match element {
            Element::Stroke(v) => {
                for m in crate::brushes::marks(v) {
                    if m.a == m.b {
                        writeln!(
                            svg,
                            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" opacity=\"{}\"/>",
                            m.a[0],
                            m.a[1],
                            m.width * 0.5,
                            xml(&v.color),
                            m.alpha
                        )
                        .unwrap();
                    } else {
                        writeln!(svg,"<path d=\"M {} {} L {} {}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\" opacity=\"{}\"/>",m.a[0],m.a[1],m.b[0],m.b[1],xml(&v.color),m.width,m.alpha).unwrap();
                    }
                }
            }
            Element::Shape(v) => {
                let style = format!(
                    "stroke=\"{}\" stroke-width=\"{}\" fill=\"{}\" stroke-linejoin=\"round\"",
                    xml(&v.color),
                    v.size,
                    xml(v.fill_color.as_deref().unwrap_or("none"))
                );
                let b = element.local_bounds();
                match v.kind {
                    ShapeKind::Rectangle => {
                        writeln!(
                            svg,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" {style}/>",
                            b.min[0],
                            b.min[1],
                            b.width(),
                            b.height()
                        )
                        .unwrap();
                    }
                    ShapeKind::Circle => {
                        writeln!(
                            svg,
                            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" {style}/>",
                            b.center()[0],
                            b.center()[1],
                            b.width() * 0.5,
                            b.height() * 0.5
                        )
                        .unwrap();
                    }
                    ShapeKind::Line | ShapeKind::Arrow => {
                        writeln!(svg,"<path d=\"M {} {} l {} {}\" stroke=\"{}\" stroke-width=\"{}\" fill=\"none\" stroke-linecap=\"round\"/>",v.x,v.y,v.w,v.h,xml(&v.color),v.size).unwrap();
                        let length = v.w.hypot(v.h);
                        if v.kind == ShapeKind::Arrow && length > 0.0 {
                            let head = (v.size * 4.0 + 8.0).min(30.0);
                            let dx = v.w / length;
                            let dy = v.h / length;
                            let end = [v.x + v.w, v.y + v.h];
                            writeln!(svg,"<path d=\"M {} {} L {} {} L {} {}\" stroke=\"{}\" stroke-width=\"{}\" fill=\"none\"/>",
                                end[0]-dx*head-dy*head*0.45,end[1]-dy*head+dx*head*0.45,end[0],end[1],
                                end[0]-dx*head+dy*head*0.45,end[1]-dy*head-dx*head*0.45,xml(&v.color),v.size).unwrap();
                        }
                    }
                }
            }
            Element::Text(v) => {
                if let Some(background) = v
                    .extra
                    .get("backgroundColor")
                    .and_then(|v| v.as_str())
                    .filter(|s| *s != "transparent")
                {
                    writeln!(
                        svg,
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                        v.x,
                        v.y,
                        v.width,
                        v.height,
                        xml(background)
                    )
                    .unwrap();
                }
                let style = |key: &str, expected: &str| {
                    v.extra.get(key).and_then(|v| v.as_str()) == Some(expected)
                };
                let weight = if style("fontWeight", "bold") {
                    "bold"
                } else {
                    "normal"
                };
                let italic = if style("fontStyle", "italic") {
                    "italic"
                } else {
                    "normal"
                };
                let decoration = if style("textDecoration", "underline") {
                    "underline"
                } else {
                    "none"
                };
                let (x, anchor) = match v.extra.get("textAlign").and_then(|v| v.as_str()) {
                    Some("center") => (v.x + v.width * 0.5, "middle"),
                    Some("right") => (v.x + v.width, "end"),
                    _ => (v.x, "start"),
                };
                writeln!(svg,"<text x=\"{}\" y=\"{}\" text-anchor=\"{anchor}\" fill=\"{}\" font-size=\"{}\" font-family=\"Microsoft YaHei, Noto Sans CJK SC, sans-serif\" font-weight=\"{weight}\" font-style=\"{italic}\" text-decoration=\"{decoration}\" dominant-baseline=\"text-before-edge\" xml:space=\"preserve\">",x,v.y,xml(&v.color),v.font_size).unwrap();
                for (i, line) in v.content.split('\n').enumerate() {
                    writeln!(
                        svg,
                        "<tspan x=\"{}\" dy=\"{}\">{}</tspan>",
                        x,
                        if i == 0 { 0.0 } else { v.font_size * 1.25 },
                        xml(line)
                    )
                    .unwrap();
                }
                svg.push_str("</text>\n");
            }
            Element::Image(v) => {
                writeln!(svg,"<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" opacity=\"{}\" href=\"{}\" preserveAspectRatio=\"none\"/>",v.x,v.y,v.width,v.height,v.opacity,xml(&v.data_url)).unwrap();
            }
        }
        svg.push_str("</g>\n");
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn svg_escapes_user_text_and_omits_hidden_layers() {
        let mut doc = Document {
            title: "<&\"'".into(),
            ..Default::default()
        };
        doc.elements.push(Element::Text(Text {
            meta: Metadata::new("layer-1"),
            x: -10.0,
            y: 5.0,
            width: 150.0,
            height: 30.0,
            content: "<script> & content".into(),
            font_size: 20.0,
            color: "#000".into(),
            extra: Extras::new(),
        }));
        let svg = export(&doc).unwrap();
        assert!(svg.contains("&lt;script&gt; &amp; content"));
        assert!(!svg.contains("<script>"));
        doc.layers[0].visible = false;
        assert!(export(&doc).is_err());
    }
}
