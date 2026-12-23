//! Full-document raster export through Rust SVG parsing and rasterization; PDF embeds the result.
use crate::model::Document;
use std::io::{Cursor, Write};
#[derive(Clone, Copy)]
pub enum Format {
    Png,
    Jpeg,
    Pdf,
}
pub fn raster(document: &Document) -> Result<image::RgbaImage, String> {
    raster_with_background(document, true)
}
pub fn raster_with_background(
    document: &Document,
    include_background: bool,
) -> Result<image::RgbaImage, String> {
    let svg = crate::svg::export_with_background(document, include_background)?;
    let options = resvg::usvg::Options {
        font_family: "Microsoft YaHei".into(),
        languages: vec!["zh-CN".into(), "en".into()],
        ..Default::default()
    };
    let fonts = resvg::usvg::FontdbResolver::system();
    let resolvers = resvg::usvg::Resolvers {
        font: &fonts,
        image_href: resvg::usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _, _| None),
            ..Default::default()
        },
    };
    let tree =
        resvg::usvg::Tree::from_str(&svg, &options, &resolvers).map_err(|e| e.to_string())?;
    let w = tree.size().width();
    let h = tree.size().height();
    let scale = (8192.0 / w)
        .min(8192.0 / h)
        .min((32_000_000.0 / (w * h)).sqrt())
        .min(1.0);
    let width = (w * scale).ceil().max(1.0) as u32;
    let height = (h * scale).ceil().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).ok_or("无法创建导出画布")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mut data = pixmap.data().to_vec();
    for pixel in data.as_chunks_mut::<4>().0 {
        let alpha = pixel[3] as f32 / 255.0;
        if alpha > 0.0 {
            for c in &mut pixel[..3] {
                *c = (*c as f32 / alpha).round().min(255.0) as u8;
            }
        }
    }
    image::RgbaImage::from_raw(width, height, data).ok_or("导出图像格式无效".into())
}
pub fn encode(document: &Document, format: Format) -> Result<Vec<u8>, String> {
    encode_with_background(document, format, true)
}
pub fn encode_with_background(
    document: &Document,
    format: Format,
    include_background: bool,
) -> Result<Vec<u8>, String> {
    let mut rgba = raster_with_background(document, include_background)?;
    let width = rgba.width();
    let height = rgba.height();
    let mut out = Cursor::new(vec![]);
    match format {
        Format::Png => image::DynamicImage::ImageRgba8(rgba)
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?,
        Format::Jpeg | Format::Pdf => {
            for pixel in rgba.pixels_mut() {
                let alpha = pixel[3] as u32;
                for c in &mut pixel.0[..3] {
                    *c = ((*c as u32 * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
                }
                pixel[3] = 255;
            }
            let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 92)
                .encode(rgb.as_raw(), width, height, image::ExtendedColorType::Rgb8)
                .map_err(|e| e.to_string())?;
        }
    }
    let data = out.into_inner();
    Ok(if matches!(format, Format::Pdf) {
        pdf(&data, width, height)
    } else {
        data
    })
}
fn pdf(jpeg: &[u8], width: u32, height: u32) -> Vec<u8> {
    let w = width as f32 * 0.75;
    let h = height as f32 * 0.75;
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![0];
    let content = format!("q {w} 0 0 {h} 0 0 cm /Im0 Do Q\n");
    let objects=[b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>").into_bytes(),
        [format!("<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",jpeg.len()).into_bytes(),jpeg.to_vec(),b"\nendstream".to_vec()].concat(),
        format!("<< /Length {} >>\nstream\n{content}endstream",content.len()).into_bytes()];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj", i + 1).unwrap();
        out.extend(object);
        out.extend(b"\nendobj\n");
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", offsets.len()).unwrap();
    for offset in &offsets[1..] {
        writeln!(out, "{offset:010} 00000 n ").unwrap();
    }
    write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        offsets.len()
    )
    .unwrap();
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_image_alone_can_fit_and_export_without_creating_elements() {
        use base64::Engine;
        let mut encoded = Cursor::new(vec![]);
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            2,
            2,
            image::Rgba([10, 20, 30, 255]),
        ))
        .write_to(&mut encoded, image::ImageFormat::Png)
        .unwrap();
        let doc = Document {
            background_image: Some(crate::model::BackgroundImage {
                data_url: format!(
                    "data:image/png;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(encoded.into_inner())
                ),
                fit: "cover".into(),
                x: -200.0,
                y: -100.0,
                width: 400.0,
                height: 200.0,
                extra: Default::default(),
            }),
            ..Default::default()
        };
        let workspace = crate::workspace::Workspace::new(doc.clone());
        let bounds = workspace.visible_bounds().unwrap();
        assert_eq!(bounds.width(), 400.0);
        let rgba = raster(&doc).unwrap();
        assert_eq!(rgba.width(), 448);
        assert_eq!(rgba.get_pixel(100, 100).0, [10, 20, 30, 255]);
        assert!(
            raster_with_background(&doc, false).is_err(),
            "excluding the only content must report an empty canvas"
        );
    }
    #[test]
    fn transparent_export_omits_paper_and_jpeg_composites_over_white() {
        let doc = crate::storage::parse(include_bytes!("../examples/sample-board.json")).unwrap();
        let rgba = raster_with_background(&doc, false).unwrap();
        assert_eq!(rgba.get_pixel(0, 0)[3], 0);
        let svg = crate::svg::export_with_background(&doc, false).unwrap();
        assert!(!svg.contains("paper-grid"));
        let jpeg = encode_with_background(&doc, Format::Jpeg, false).unwrap();
        let decoded = image::load_from_memory(&jpeg).unwrap().to_rgb8();
        assert!(decoded.get_pixel(0, 0).0.iter().all(|v| *v >= 250));
        assert!(rgba.pixels().any(|p| p[3] > 0));
    }
    #[test]
    fn raster_and_pdf_export_visible_document_and_preserve_negative_coordinates() {
        let doc = crate::storage::parse(include_bytes!("../examples/sample-board.json")).unwrap();
        let png = encode(&doc, Format::Png).unwrap();
        let decoded = image::load_from_memory(&png).unwrap();
        assert!(decoded.width() > 500);
        let pdf = encode(&doc, Format::Pdf).unwrap();
        assert!(pdf.starts_with(b"%PDF-1.4"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Subtype /Image"));
        let marker = text.rfind("startxref\n").unwrap() + 10;
        let end = text[marker..].find('\n').unwrap() + marker;
        let offset: usize = text[marker..end].parse().unwrap();
        assert_eq!(&pdf[offset..offset + 4], b"xref");
    }
}
