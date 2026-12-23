//! Clip a stroke against the full swept eraser capsule, interpolating boundary pressures.
use crate::{
    geometry::{distance, rotate},
    model::*,
};
fn circle_interval(p: Point, d: Point, c: Point, r: f32) -> Option<(f32, f32)> {
    let a = d[0] * d[0] + d[1] * d[1];
    if a < 1e-12 {
        return (distance(p, c) < r).then_some((0.0, 1.0));
    }
    let q = [p[0] - c[0], p[1] - c[1]];
    let b = 2.0 * (q[0] * d[0] + q[1] * d[1]);
    let c = q[0] * q[0] + q[1] * q[1] - r * r;
    let disc = b * b - 4.0 * a * c;
    if disc <= 0.0 {
        return None;
    }
    let root = disc.sqrt();
    let l = ((-b - root) / (2.0 * a)).max(0.0);
    let h = ((-b + root) / (2.0 * a)).min(1.0);
    (l < h).then_some((l, h))
}
fn slab(a: f32, d: f32, lo: f32, hi: f32) -> Option<(f32, f32)> {
    if d.abs() < 1e-9 {
        return (a >= lo && a <= hi).then_some((0.0, 1.0));
    }
    let x = (lo - a) / d;
    let y = (hi - a) / d;
    let l = x.min(y).max(0.0);
    let h = x.max(y).min(1.0);
    (l < h).then_some((l, h))
}
fn removed(p: Point, q: Point, a: Point, b: Point, r: f32) -> Vec<(f32, f32)> {
    let d = [q[0] - p[0], q[1] - p[1]];
    let mut intervals = vec![];
    for c in [a, b] {
        if let Some(i) = circle_interval(p, d, c, r) {
            intervals.push(i);
        }
    }
    let length = distance(a, b);
    if length > 1e-6 {
        let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let v = [-u[1], u[0]];
        let rel = [p[0] - a[0], p[1] - a[1]];
        let dot = |x: Point, y: Point| x[0] * y[0] + x[1] * y[1];
        if let (Some(x), Some(y)) = (
            slab(dot(rel, u), dot(d, u), 0.0, length),
            slab(dot(rel, v), dot(d, v), -r, r),
        ) {
            let i = (x.0.max(y.0), x.1.min(y.1));
            if i.0 < i.1 {
                intervals.push(i);
            }
        }
    }
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut merged: Vec<(f32, f32)> = vec![];
    for i in intervals {
        if let Some(last) = merged.last_mut()
            && i.0 <= last.1 + 1e-6
        {
            last.1 = last.1.max(i.1);
        } else {
            merged.push(i);
        }
    }
    merged
}
pub fn split(stroke: &Stroke, a: Point, b: Point, radius: f32) -> Option<Vec<Stroke>> {
    let element = Element::Stroke(stroke.clone());
    if !element.hit_segment(a, b, radius) {
        return None;
    }
    let center = element.local_bounds().center();
    let points: Vec<_> = stroke
        .points
        .iter()
        .map(|p| rotate(*p, center, stroke.meta.rotation))
        .collect();
    let pressures: Vec<f32> = stroke
        .extra
        .get("pressures")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_else(|| vec![0.5; points.len()]);
    let pressure = |i: usize| pressures.get(i).copied().unwrap_or(0.5);
    let radius = radius + stroke.size * 0.5;
    if points.len() == 1 {
        return Some(vec![]);
    }
    let mut parts: Vec<(Vec<Point>, Vec<f32>)> = vec![];
    let mut current = (vec![], vec![]);
    let flush = |current: &mut (Vec<Point>, Vec<f32>), parts: &mut Vec<(Vec<Point>, Vec<f32>)>| {
        if !current.0.is_empty() {
            parts.push(std::mem::take(current));
        }
    };
    for (i, pair) in points.windows(2).enumerate() {
        let intervals = removed(pair[0], pair[1], a, b, radius);
        let mut start = 0.0;
        let at = |t: f32| {
            [
                pair[0][0] + (pair[1][0] - pair[0][0]) * t,
                pair[0][1] + (pair[1][1] - pair[0][1]) * t,
            ]
        };
        let pr = |t: f32| pressure(i) + (pressure(i + 1) - pressure(i)) * t;
        for (lo, hi) in intervals.into_iter().chain(std::iter::once((1.0, 1.0))) {
            if lo > start + 1e-6 {
                let left = at(start);
                if current.0.last().is_none_or(|p| distance(*p, left) > 0.0001) {
                    current.0.push(left);
                    current.1.push(pr(start));
                }
                current.0.push(at(lo));
                current.1.push(pr(lo));
            }
            if hi > lo {
                flush(&mut current, &mut parts);
            }
            start = hi;
        }
    }
    flush(&mut current, &mut parts);
    Some(
        parts
            .into_iter()
            .enumerate()
            .map(|(i, (points, pressures))| {
                let mut out = stroke.clone();
                out.points = points;
                out.meta.rotation = 0.0;
                if i > 0 {
                    out.meta.id = new_id();
                }
                out.extra
                    .insert("pressures".into(), serde_json::json!(pressures));
                out
            })
            .collect(),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Stroke {
        Stroke {
            meta: Metadata::new("layer-1"),
            points: vec![[-100.0, 0.0], [100.0, 0.0]],
            color: "#000".into(),
            size: 2.0,
            brush: "pen".into(),
            opacity: 1.0,
            extra: Extras::from([("pressures".into(), serde_json::json!([0.2, 0.8]))]),
        }
    }
    #[test]
    fn swept_eraser_cuts_sparse_segment_and_interpolates_pressure() {
        let s = sample();
        let parts = split(&s, [0.0, -100.0], [0.0, 100.0], 9.0).unwrap();
        assert_eq!(parts.len(), 2);
        assert!((parts[0].points.last().unwrap()[0] + 10.0).abs() < 0.01);
        assert!((parts[1].points[0][0] - 10.0).abs() < 0.01);
        let p = parts[0].extra["pressures"]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .as_f64()
            .unwrap();
        assert!((p - 0.47).abs() < 0.001);
    }
    #[test]
    fn miss_is_noop_and_full_cover_removes_stroke() {
        let s = sample();
        assert!(split(&s, [0.0, 100.0], [20.0, 100.0], 2.0).is_none());
        assert!(
            split(&s, [-200.0, 0.0], [200.0, 0.0], 2.0)
                .unwrap()
                .is_empty()
        );
    }
}
