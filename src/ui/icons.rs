//! Small original vector symbols, drawn on a shared 24-point grid.
use eframe::egui::{self, Color32, Painter, Rect, Stroke};
#[derive(Clone, Copy)]
pub(crate) enum Icon {
    Select,
    Pen,
    Highlighter,
    Colors,
    Eraser,
    Hand,
    Text,
    Rectangle,
    Circle,
    Line,
    Arrow,
    Undo,
    Redo,
    Plus,
    Minus,
    More,
    Layers,
    Export,
    Monitor,
    Fit,
    Settings,
    Trash,
    Duplicate,
    Check,
    Chevron,
    App,
}
impl Icon {
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let at = |p: [f32; 2]| {
            rect.min + egui::vec2(p[0] * rect.width() / 24.0, p[1] * rect.height() / 24.0)
        };
        let stroke = Stroke::new(1.65 * rect.width() / 20.0, color);
        let path = |points: &[[f32; 2]]| {
            painter.add(egui::Shape::line(
                points.iter().map(|p| at(*p)).collect(),
                stroke,
            ));
        };
        let box_at = |a, b, r| {
            painter.rect_stroke(
                Rect::from_two_pos(at(a), at(b)),
                r,
                stroke,
                egui::StrokeKind::Inside,
            );
        };
        match self {
            Self::Select => path(&[
                [5.0, 3.0],
                [5.0, 20.0],
                [10.0, 15.0],
                [14.0, 22.0],
                [17.0, 20.0],
                [13.0, 13.0],
                [20.0, 12.0],
                [5.0, 3.0],
            ]),
            Self::Pen => {
                path(&[
                    [4.0, 20.0],
                    [5.0, 14.0],
                    [16.0, 3.0],
                    [21.0, 8.0],
                    [10.0, 19.0],
                    [4.0, 20.0],
                ]);
                path(&[[13.5, 5.5], [18.5, 10.5]]);
                path(&[[5.0, 14.0], [10.0, 19.0]]);
            }
            Self::Highlighter => {
                path(&[
                    [4.0, 16.0],
                    [14.0, 3.0],
                    [21.0, 9.0],
                    [10.0, 20.0],
                    [4.0, 16.0],
                ]);
                path(&[[3.0, 21.0], [13.0, 21.0]]);
                path(&[[7.0, 13.0], [14.0, 18.0]]);
            }
            Self::Colors => {
                painter.circle_stroke(rect.center(), rect.width() * 0.38, stroke);
                for (point, ink) in [
                    ([9.0, 8.0], Color32::from_rgb(229, 72, 77)),
                    ([16.0, 9.0], Color32::from_rgb(0, 122, 255)),
                    ([8.0, 15.0], Color32::from_rgb(48, 164, 108)),
                    ([16.0, 16.0], Color32::from_rgb(245, 165, 36)),
                ] {
                    painter.circle_filled(at(point), rect.width() * 0.09, ink);
                }
            }
            Self::Eraser => {
                path(&[
                    [3.0, 14.0],
                    [13.0, 3.0],
                    [22.0, 11.0],
                    [13.0, 21.0],
                    [10.0, 21.0],
                    [3.0, 14.0],
                ]);
                path(&[[8.0, 9.0], [17.0, 17.0]]);
                path(&[[11.0, 21.0], [22.0, 21.0]]);
            }
            Self::Hand => path(&[
                [7.0, 12.0],
                [7.0, 5.0],
                [9.5, 5.0],
                [9.5, 11.0],
                [9.5, 3.0],
                [12.0, 3.0],
                [12.0, 11.0],
                [12.0, 4.0],
                [14.5, 4.0],
                [14.5, 12.0],
                [14.5, 7.0],
                [17.0, 7.0],
                [17.0, 15.5],
                [15.0, 21.0],
                [8.0, 21.0],
                [3.0, 14.0],
                [3.5, 12.5],
                [5.0, 12.5],
                [7.0, 15.0],
            ]),
            Self::Text => {
                path(&[[3.0, 6.0], [3.0, 4.0], [21.0, 4.0], [21.0, 6.0]]);
                path(&[[12.0, 4.0], [12.0, 21.0]]);
                path(&[[8.0, 21.0], [16.0, 21.0]]);
            }
            Self::Rectangle => box_at([3.0, 5.0], [21.0, 20.0], 3.0),
            Self::Circle => {
                painter.circle_stroke(rect.center(), rect.width() * 0.38, stroke);
            }
            Self::Line => path(&[[4.0, 20.0], [20.0, 4.0]]),
            Self::Arrow => {
                path(&[[4.0, 20.0], [20.0, 4.0]]);
                path(&[[9.0, 4.0], [20.0, 4.0], [20.0, 15.0]]);
            }
            Self::Undo | Self::Redo => {
                let mut points = vec![
                    [4.0, 9.0],
                    [13.0, 9.0],
                    [17.0, 10.0],
                    [19.0, 13.0],
                    [19.0, 16.0],
                    [17.0, 19.0],
                    [13.0, 20.0],
                    [9.0, 20.0],
                ];
                let mut head = vec![[9.0, 4.0], [4.0, 9.0], [9.0, 14.0]];
                if matches!(self, Self::Redo) {
                    for p in points.iter_mut().chain(head.iter_mut()) {
                        p[0] = 24.0 - p[0];
                    }
                }
                path(&points);
                path(&head);
            }
            Self::Plus => {
                path(&[[12.0, 5.0], [12.0, 19.0]]);
                path(&[[5.0, 12.0], [19.0, 12.0]]);
            }
            Self::Minus => path(&[[5.0, 12.0], [19.0, 12.0]]),
            Self::More => {
                for x in [5.0, 12.0, 19.0] {
                    painter.circle_filled(at([x, 12.0]), 1.3 * rect.width() / 20.0, color);
                }
            }
            Self::Layers => {
                path(&[
                    [3.0, 8.0],
                    [12.0, 3.0],
                    [21.0, 8.0],
                    [12.0, 13.0],
                    [3.0, 8.0],
                ]);
                path(&[[3.0, 12.0], [12.0, 17.0], [21.0, 12.0]]);
                path(&[[3.0, 16.0], [12.0, 21.0], [21.0, 16.0]]);
            }
            Self::Export => {
                path(&[
                    [6.0, 10.0],
                    [3.0, 10.0],
                    [3.0, 21.0],
                    [21.0, 21.0],
                    [21.0, 10.0],
                    [18.0, 10.0],
                ]);
                path(&[[12.0, 15.0], [12.0, 2.0]]);
                path(&[[7.0, 7.0], [12.0, 2.0], [17.0, 7.0]]);
            }
            Self::Monitor => {
                box_at([2.0, 3.0], [22.0, 17.0], 2.0);
                path(&[[12.0, 17.0], [12.0, 22.0]]);
                path(&[[7.0, 22.0], [17.0, 22.0]]);
            }
            Self::Fit => {
                path(&[[9.0, 3.0], [3.0, 3.0], [3.0, 9.0]]);
                path(&[[15.0, 3.0], [21.0, 3.0], [21.0, 9.0]]);
                path(&[[21.0, 15.0], [21.0, 21.0], [15.0, 21.0]]);
                path(&[[9.0, 21.0], [3.0, 21.0], [3.0, 15.0]]);
            }
            Self::Settings => {
                for (y, x) in [(5.0, 9.0), (12.0, 16.0), (19.0, 7.0)] {
                    path(&[[3.0, y], [21.0, y]]);
                    painter.circle_filled(at([x, y]), 2.5 * rect.width() / 24.0, color);
                }
            }
            Self::Trash => {
                path(&[[3.0, 6.0], [21.0, 6.0]]);
                path(&[[9.0, 6.0], [9.0, 3.0], [15.0, 3.0], [15.0, 6.0]]);
                path(&[[5.0, 6.0], [6.0, 21.0], [18.0, 21.0], [19.0, 6.0]]);
                path(&[[10.0, 10.0], [10.0, 17.0]]);
                path(&[[14.0, 10.0], [14.0, 17.0]]);
            }
            Self::Duplicate => {
                box_at([8.0, 8.0], [22.0, 22.0], 2.0);
                path(&[
                    [16.0, 8.0],
                    [16.0, 2.0],
                    [2.0, 2.0],
                    [2.0, 16.0],
                    [8.0, 16.0],
                ]);
            }
            Self::Check => path(&[[4.0, 12.0], [9.0, 17.0], [20.0, 6.0]]),
            Self::Chevron => path(&[[6.0, 9.0], [12.0, 15.0], [18.0, 9.0]]),
            Self::App => {
                path(&[
                    [4.0, 18.0],
                    [4.0, 6.0],
                    [8.0, 6.0],
                    [12.0, 12.0],
                    [16.0, 6.0],
                    [20.0, 6.0],
                    [20.0, 18.0],
                ]);
            }
        }
    }
}
