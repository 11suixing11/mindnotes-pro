//! Shared brush geometry for native rendering and vector exports.
use crate::{
    geometry::distance,
    model::{Point, Stroke},
};
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub a: Point,
    pub b: Point,
    pub width: f32,
    pub alpha: f32,
}
pub const PRESETS: [(&str, &str); 9] = [
    ("pen", "钢笔"),
    ("highlighter", "荧光笔"),
    ("pencil", "铅笔"),
    ("calligraphy", "书法笔"),
    ("marker", "马克笔"),
    ("watercolor", "水彩笔"),
    ("crayon", "蜡笔"),
    ("dashed", "虚线笔"),
    ("glow", "发光笔"),
];
pub fn width(brush: &str) -> f32 {
    match brush {
        "highlighter" => 4.0,
        "pencil" => 0.6,
        "marker" => 2.2,
        "watercolor" => 3.2,
        "crayon" => 1.15,
        _ => 1.0,
    }
}
pub fn marks(stroke: &Stroke) -> Vec<Mark> {
    let pressures = stroke.extra.get("pressures").and_then(|p| p.as_array());
    let pressure = |i: usize| {
        pressures
            .and_then(|v| v.get(i))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.5)
            .clamp(0.0, 1.0) as f32
    };
    let mut out = vec![];
    let mut path_distance = 0.0;
    let pairs: Vec<_> = if stroke.points.len() == 1 {
        vec![(0, [stroke.points[0], stroke.points[0]])]
    } else {
        stroke
            .points
            .windows(2)
            .enumerate()
            .map(|(i, p)| (i, [p[0], p[1]]))
            .collect()
    };
    for (i, [a, b]) in pairs {
        let length = distance(a, b);
        let size = stroke.size * width(&stroke.brush);
        let p = pressure(i);
        let mut w = size;
        if matches!(stroke.brush.as_str(), "pen" | "pencil" | "calligraphy") {
            w *= 0.3 + p * 1.4;
        }
        if stroke.brush == "calligraphy" {
            w *= 0.35 + ((b[1] - a[1]).atan2(b[0] - a[0]) - 0.7).sin().abs();
        }
        let base = stroke.opacity
            * match stroke.brush.as_str() {
                "highlighter" => 0.3,
                "pencil" => 0.65,
                "marker" => 0.9,
                "watercolor" => 0.22,
                "crayon" => 0.78,
                _ => 1.0,
            };
        match stroke.brush.as_str() {
            "dashed" => {
                let period = size * 3.5;
                let mut used = 0.0;
                while used < length {
                    let phase = (path_distance + used).rem_euclid(period);
                    let step = (if phase < size * 2.0 {
                        size * 2.0 - phase
                    } else {
                        period - phase
                    })
                    .min(length - used)
                    .max(0.001);
                    if phase < size * 2.0 {
                        let at = |n: f32| {
                            [
                                a[0] + (b[0] - a[0]) * n / length,
                                a[1] + (b[1] - a[1]) * n / length,
                            ]
                        };
                        out.push(Mark {
                            a: at(used),
                            b: at(used + step),
                            width: w,
                            alpha: base,
                        });
                    }
                    used += step;
                }
            }
            "glow" => {
                for (factor, alpha) in [(4.0, 0.05), (2.5, 0.12), (1.4, 0.35), (0.6, 1.0)] {
                    out.push(Mark {
                        a,
                        b,
                        width: w * factor,
                        alpha: base * alpha,
                    });
                }
            }
            "watercolor" => {
                for (factor, alpha) in [(1.0, 0.35), (0.85, 0.5), (0.65, 0.65)] {
                    out.push(Mark {
                        a,
                        b,
                        width: w * factor,
                        alpha: base * alpha,
                    });
                }
            }
            "pencil" | "crayon" => {
                out.push(Mark {
                    a,
                    b,
                    width: w,
                    alpha: base * 0.5,
                });
                for j in 0..3 {
                    let jitter = ((i * 19 + j * 13) as f32 * 1.618).sin() * w * 0.22;
                    out.push(Mark {
                        a: [a[0] + jitter, a[1] - jitter],
                        b: [b[0] - jitter, b[1] + jitter],
                        width: w * 0.17,
                        alpha: base * 0.4,
                    });
                }
            }
            _ => out.push(Mark {
                a,
                b,
                width: w,
                alpha: base,
            }),
        }
        path_distance += length;
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    #[test]
    fn all_brushes_produce_finite_geometry_and_pressure_changes_pen_width() {
        let mut s = Stroke {
            meta: Metadata::new("layer-1"),
            points: vec![[0.0, 0.0], [20.0, 0.0], [40.0, 0.0]],
            color: "#000".into(),
            size: 3.0,
            brush: "pen".into(),
            opacity: 1.0,
            extra: Extras::from([("pressures".into(), serde_json::json!([0.1, 0.9, 0.5]))]),
        };
        let m = marks(&s);
        assert!(m[0].width < m[1].width);
        for (brush, _) in PRESETS {
            s.brush = brush.into();
            assert!(!marks(&s).is_empty());
            assert!(
                marks(&s)
                    .iter()
                    .all(|m| m.width.is_finite() && m.alpha >= 0.0 && m.alpha <= 1.0)
            );
        }
    }
}
