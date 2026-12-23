//! Selection transforms and arrangement in world coordinates.
use crate::{
    geometry::{Bounds, rotate},
    model::*,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Nw,
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Rotate,
}
impl Handle {
    pub const ALL: [Self; 9] = [
        Self::Nw,
        Self::N,
        Self::Ne,
        Self::E,
        Self::Se,
        Self::S,
        Self::Sw,
        Self::W,
        Self::Rotate,
    ];
    pub fn point(self, b: Bounds, offset: f32) -> Point {
        let c = b.center();
        match self {
            Self::Nw => b.min,
            Self::N => [c[0], b.min[1]],
            Self::Ne => [b.max[0], b.min[1]],
            Self::E => [b.max[0], c[1]],
            Self::Se => b.max,
            Self::S => [c[0], b.max[1]],
            Self::Sw => [b.min[0], b.max[1]],
            Self::W => [b.min[0], c[1]],
            Self::Rotate => [c[0], b.min[1] - offset],
        }
    }
    pub fn resize(self, b: Bounds, delta: Point, uniform: bool) -> Bounds {
        let mut out = b;
        if matches!(self, Self::Nw | Self::W | Self::Sw) {
            out.min[0] = (b.min[0] + delta[0]).min(b.max[0] - 2.0);
        }
        if matches!(self, Self::Ne | Self::E | Self::Se) {
            out.max[0] = (b.max[0] + delta[0]).max(b.min[0] + 2.0);
        }
        if matches!(self, Self::Nw | Self::N | Self::Ne) {
            out.min[1] = (b.min[1] + delta[1]).min(b.max[1] - 2.0);
        }
        if matches!(self, Self::Sw | Self::S | Self::Se) {
            out.max[1] = (b.max[1] + delta[1]).max(b.min[1] + 2.0);
        }
        if uniform {
            let sx = out.width() / b.width().max(0.001);
            let sy = out.height() / b.height().max(0.001);
            let scale = if matches!(self, Self::N | Self::S) {
                sy
            } else if matches!(self, Self::W | Self::E) {
                sx
            } else {
                sx.max(sy)
            };
            let w = b.width() * scale;
            let h = b.height() * scale;
            if matches!(self, Self::Nw | Self::W | Self::Sw) {
                out.min[0] = b.max[0] - w;
            } else {
                out.max[0] = out.min[0] + w;
            }
            if matches!(self, Self::Nw | Self::N | Self::Ne) {
                out.min[1] = b.max[1] - h;
            } else {
                out.max[1] = out.min[1] + h;
            }
        }
        out
    }
}
pub fn scale(element: &mut Element, from: Bounds, to: Bounds) {
    let sx = to.width() / from.width().max(0.001);
    let sy = to.height() / from.height().max(0.001);
    let map = |p: Point| {
        [
            to.min[0] + (p[0] - from.min[0]) * sx,
            to.min[1] + (p[1] - from.min[1]) * sy,
        ]
    };
    let angle = element.meta().rotation;
    let center = element.local_bounds().center();
    match element {
        Element::Stroke(v) => {
            for p in &mut v.points {
                *p = map(rotate(*p, center, angle));
            }
            v.meta.rotation = 0.0;
            v.size = (v.size * (sx * sy).sqrt()).clamp(0.1, 1000.0);
        }
        Element::Shape(v) => {
            let p = map([v.x, v.y]);
            v.x = p[0];
            v.y = p[1];
            v.w *= sx;
            v.h *= sy;
        }
        Element::Text(v) => {
            let p = map([v.x, v.y]);
            v.x = p[0];
            v.y = p[1];
            v.width *= sx;
            v.height *= sy;
            v.font_size = (v.font_size * sy).clamp(1.0, 1000.0);
        }
        Element::Image(v) => {
            let p = map([v.x, v.y]);
            v.x = p[0];
            v.y = p[1];
            v.width *= sx;
            v.height *= sy;
        }
    }
}
pub fn turn(element: &mut Element, center: Point, angle: f32) {
    let old = element.local_bounds().center();
    let new = rotate(old, center, angle);
    element.translate([new[0] - old[0], new[1] - old[1]]);
    element.meta_mut().rotation = (element.meta().rotation + angle) % std::f32::consts::TAU;
}
#[derive(Clone, Copy, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
    Top,
    Middle,
    Bottom,
    Horizontal,
    Vertical,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opposite_corner_stays_fixed_and_square_ratio_is_preserved() {
        let b = Bounds::from_points([10.0, 20.0], [110.0, 70.0]);
        let n = Handle::Nw.resize(b, [-100.0, -5.0], true);
        assert_eq!(n.max, b.max);
        assert!((n.width() / n.height() - 2.0).abs() < 0.001);
    }
}
