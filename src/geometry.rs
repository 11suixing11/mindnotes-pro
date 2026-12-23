//! Pure world-space geometry; screen coordinates are confined to Viewport.
use crate::model::{Element, Point, ShapeKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Point,
    pub max: Point,
}
impl Bounds {
    pub fn from_points(a: Point, b: Point) -> Self {
        Self {
            min: [a[0].min(b[0]), a[1].min(b[1])],
            max: [a[0].max(b[0]), a[1].max(b[1])],
        }
    }
    pub fn width(self) -> f32 {
        self.max[0] - self.min[0]
    }
    pub fn height(self) -> f32 {
        self.max[1] - self.min[1]
    }
    pub fn center(self) -> Point {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
        ]
    }
    pub fn expand(self, amount: f32) -> Self {
        Self {
            min: [self.min[0] - amount, self.min[1] - amount],
            max: [self.max[0] + amount, self.max[1] + amount],
        }
    }
    pub fn contains(self, p: Point) -> bool {
        p[0] >= self.min[0] && p[0] <= self.max[0] && p[1] >= self.min[1] && p[1] <= self.max[1]
    }
    pub fn intersects(self, other: Self) -> bool {
        self.min[0] <= other.max[0]
            && self.max[0] >= other.min[0]
            && self.min[1] <= other.max[1]
            && self.max[1] >= other.min[1]
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            min: [self.min[0].min(other.min[0]), self.min[1].min(other.min[1])],
            max: [self.max[0].max(other.max[0]), self.max[1].max(other.max[1])],
        }
    }
    pub fn corners(self) -> Vec<Point> {
        vec![
            self.min,
            [self.max[0], self.min[1]],
            self.max,
            [self.min[0], self.max[1]],
        ]
    }
}
pub fn bounds_of_points(points: impl IntoIterator<Item = Point>) -> Option<Bounds> {
    points
        .into_iter()
        .map(|p| Bounds::from_points(p, p))
        .reduce(Bounds::union)
}
pub fn rotate(p: Point, center: Point, angle: f32) -> Point {
    let (s, c) = angle.sin_cos();
    let x = p[0] - center[0];
    let y = p[1] - center[1];
    [center[0] + x * c - y * s, center[1] + x * s + y * c]
}
pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
pub fn distance_to_segment(p: Point, a: Point, b: Point) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length_sq = dx * dx + dy * dy;
    if length_sq < f32::EPSILON {
        return distance(p, a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length_sq).clamp(0.0, 1.0);
    distance(p, [a[0] + t * dx, a[1] + t * dy])
}
fn segment_distance(a: Point, b: Point, c: Point, d: Point) -> f32 {
    let cross = |u: Point, v: Point, w: Point| {
        (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
    };
    if Bounds::from_points(a, b).intersects(Bounds::from_points(c, d))
        && cross(a, b, c) * cross(a, b, d) <= 0.0
        && cross(c, d, a) * cross(c, d, b) <= 0.0
    {
        return 0.0;
    }
    distance_to_segment(a, c, d)
        .min(distance_to_segment(b, c, d))
        .min(distance_to_segment(c, a, b))
        .min(distance_to_segment(d, a, b))
}
impl Element {
    pub fn local_bounds(&self) -> Bounds {
        match self {
            Self::Stroke(v) => bounds_of_points(v.points.iter().copied())
                .unwrap_or(Bounds::from_points([0.0; 2], [0.0; 2])),
            Self::Shape(v) => Bounds::from_points([v.x, v.y], [v.x + v.w, v.y + v.h]),
            Self::Text(v) => Bounds::from_points([v.x, v.y], [v.x + v.width, v.y + v.height]),
            Self::Image(v) => Bounds::from_points([v.x, v.y], [v.x + v.width, v.y + v.height]),
        }
    }
    pub fn line_width(&self) -> f32 {
        match self {
            Self::Stroke(v) => {
                v.size * crate::brushes::width(&v.brush) * if v.brush == "glow" { 4.0 } else { 1.7 }
            }
            Self::Shape(v) => v.size,
            _ => 0.0,
        }
    }
    pub fn bounds(&self) -> Bounds {
        let b = self.local_bounds();
        bounds_of_points(
            b.corners()
                .into_iter()
                .map(|p| rotate(p, b.center(), self.meta().rotation)),
        )
        .unwrap_or(b)
        .expand(self.line_width() * 0.5)
    }
    pub fn outline(&self) -> Vec<Point> {
        let bounds = self.local_bounds();
        let points = match self {
            Self::Stroke(v) => v.points.clone(),
            Self::Shape(v) => match v.kind {
                ShapeKind::Line | ShapeKind::Arrow => vec![[v.x, v.y], [v.x + v.w, v.y + v.h]],
                ShapeKind::Rectangle => {
                    let mut p = bounds.corners();
                    p.push(p[0]);
                    p
                }
                ShapeKind::Circle => (0..=64)
                    .map(|i| {
                        let a = std::f32::consts::TAU * i as f32 / 64.0;
                        [
                            bounds.center()[0] + bounds.width() * 0.5 * a.cos(),
                            bounds.center()[1] + bounds.height() * 0.5 * a.sin(),
                        ]
                    })
                    .collect(),
            },
            _ => {
                let mut p = bounds.corners();
                p.push(p[0]);
                p
            }
        };
        points
            .into_iter()
            .map(|p| rotate(p, bounds.center(), self.meta().rotation))
            .collect()
    }
    pub fn hit_test(&self, point: Point, tolerance: f32) -> bool {
        self.hit_segment(point, point, tolerance)
    }
    pub fn hit_segment(&self, start: Point, end: Point, tolerance: f32) -> bool {
        let radius = tolerance + self.line_width() * 0.5;
        if !self
            .bounds()
            .expand(tolerance)
            .intersects(Bounds::from_points(start, end))
        {
            return false;
        }
        let points = self.outline();
        if points.len() == 1 {
            return distance_to_segment(points[0], start, end) <= radius;
        }
        if points
            .windows(2)
            .any(|w| segment_distance(start, end, w[0], w[1]) <= radius)
        {
            return true;
        }
        let filled = match self {
            Self::Text(_) | Self::Image(_) => true,
            Self::Shape(v) => {
                v.fill_color.as_ref().is_some_and(|v| v != "transparent")
                    && matches!(v.kind, ShapeKind::Rectangle | ShapeKind::Circle)
            }
            _ => false,
        };
        if !filled {
            return false;
        }
        let b = self.local_bounds();
        let p = rotate(start, b.center(), -self.meta().rotation);
        if let Self::Shape(v) = self
            && v.kind == ShapeKind::Circle
        {
            let rx = (b.width() * 0.5).max(0.001);
            let ry = (b.height() * 0.5).max(0.001);
            return ((p[0] - b.center()[0]) / rx).powi(2) + ((p[1] - b.center()[1]) / ry).powi(2)
                <= 1.0;
        }
        b.contains(p)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub pan: Point,
    pub zoom: f32,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            pan: [0.0; 2],
            zoom: 1.0,
        }
    }
}
impl Viewport {
    pub fn to_screen(self, world: Point) -> Point {
        [
            world[0] * self.zoom + self.pan[0],
            world[1] * self.zoom + self.pan[1],
        ]
    }
    pub fn to_world(self, screen: Point) -> Point {
        [
            (screen[0] - self.pan[0]) / self.zoom,
            (screen[1] - self.pan[1]) / self.zoom,
        ]
    }
    pub fn zoom_at(&mut self, anchor: Point, factor: f32) {
        let world = self.to_world(anchor);
        self.zoom = (self.zoom * factor).clamp(0.1, 8.0);
        self.pan = [
            anchor[0] - world[0] * self.zoom,
            anchor[1] - world[1] * self.zoom,
        ];
    }
    pub fn fit(&mut self, bounds: Bounds, size: Point) {
        self.zoom = ((size[0] - 96.0) / bounds.width().max(1.0))
            .min((size[1] - 96.0) / bounds.height().max(1.0))
            .clamp(0.1, 2.0);
        self.pan = [
            size[0] * 0.5 - bounds.center()[0] * self.zoom,
            size[1] * 0.5 - bounds.center()[1] * self.zoom,
        ];
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    fn line() -> Element {
        Element::Shape(Shape {
            meta: Metadata::new("layer-1"),
            kind: ShapeKind::Line,
            x: 100.0,
            y: 100.0,
            w: -100.0,
            h: -100.0,
            color: "#000000".into(),
            size: 2.0,
            fill_color: None,
            start_binding: None,
            end_binding: None,
            extra: Extras::new(),
        })
    }
    #[test]
    fn negative_line_dimensions_and_fast_eraser_crossing() {
        let e = line();
        assert!(e.hit_test([50.0, 50.0], 1.0));
        assert!(!e.hit_test([90.0, 10.0], 2.0));
        assert!(e.hit_segment([0.0, 100.0], [100.0, 0.0], 1.0));
    }
    #[test]
    fn rotated_hit_testing_uses_actual_shape() {
        let mut e = line();
        e.meta_mut().rotation = std::f32::consts::FRAC_PI_2;
        assert!(e.hit_test([10.0, 90.0], 2.0));
        assert!(!e.hit_test([10.0, 10.0], 2.0));
    }
    #[test]
    fn zoom_keeps_world_point_under_cursor_including_clamped_zoom() {
        let mut v = Viewport {
            pan: [-137.0, 62.0],
            zoom: 1.7,
        };
        let anchor = [410.0, 300.0];
        let world = v.to_world(anchor);
        for factor in [2.0, 100.0, 0.0001, 1.3] {
            v.zoom_at(anchor, factor);
            assert!(distance(world, v.to_world(anchor)) < 0.002);
        }
    }
}
