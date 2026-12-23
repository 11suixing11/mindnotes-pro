//! Shared native UI tokens and vector controls. Content colors remain document-owned.
pub(crate) mod icons;
use eframe::egui::{self, Color32, FontId, Margin, Response, Sense, Stroke, Ui, Vec2};
pub(crate) use icons::Icon;
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub text: Color32,
    pub secondary: Color32,
    pub muted: Color32,
    pub surface: Color32,
    pub bar: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub accent: Color32,
    pub tint: Color32,
}
impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                text: Color32::from_rgb(242, 242, 247),
                secondary: Color32::from_rgb(174, 174, 184),
                muted: Color32::from_rgb(142, 142, 152),
                surface: Color32::from_rgb(38, 38, 42),
                bar: Color32::from_rgb(29, 29, 32),
                border: Color32::from_white_alpha(24),
                hover: Color32::from_white_alpha(16),
                accent: Color32::from_rgb(92, 163, 255),
                tint: Color32::from_rgb(43, 64, 91),
            }
        } else {
            Self {
                text: Color32::from_rgb(29, 29, 31),
                secondary: Color32::from_rgb(110, 110, 115),
                muted: Color32::from_rgb(134, 134, 139),
                surface: Color32::from_rgb(255, 255, 255),
                bar: Color32::from_rgb(250, 250, 252),
                border: Color32::from_black_alpha(18),
                hover: Color32::from_black_alpha(8),
                accent: Color32::from_rgb(0, 102, 220),
                tint: Color32::from_rgb(232, 241, 255),
            }
        }
    }
}
pub(crate) fn surface(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(16)
        .inner_margin(Margin::symmetric(8, 7))
        .shadow(egui::epaint::Shadow {
            offset: [0, 5],
            blur: 22,
            spread: 0,
            color: Color32::from_black_alpha(18),
        })
}
pub(crate) fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    p: Palette,
) -> Response {
    icon_button_size(ui, icon, label, selected, p, 36.0)
}
pub(crate) fn icon_button_size(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    p: Palette,
    side: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    let fill = if selected {
        p.tint
    } else if response.hovered() && ui.is_enabled() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect.shrink(1.0), 10.0, fill);
    let color = if !ui.is_enabled() {
        p.muted.gamma_multiply(0.4)
    } else if selected {
        p.accent
    } else {
        p.text
    };
    icon.paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), Vec2::splat(19.0)),
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}
pub(crate) fn pill(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    primary: bool,
    p: Palette,
) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.into(),
        FontId::proportional(13.0),
        if primary { Color32::WHITE } else { p.text },
    );
    let width = galley.size().x + 26.0 + if icon.is_some() { 23.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 34.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    let fill = if primary {
        p.accent
    } else if response.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 10.0, fill);
    let x = rect.left() + 13.0;
    if let Some(icon) = icon {
        icon.paint(
            ui.painter(),
            egui::Rect::from_center_size(egui::pos2(x + 8.0, rect.center().y), Vec2::splat(17.0)),
            if primary { Color32::WHITE } else { p.text },
        );
    }
    ui.painter().galley(
        egui::pos2(
            x + if icon.is_some() { 23.0 } else { 0.0 },
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        p.text,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
pub(crate) fn divider(ui: &mut Ui, p: Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(15.0, 24.0), Sense::hover());
    ui.painter().line_segment(
        [rect.center_top(), rect.center_bottom()],
        Stroke::new(1.0, p.border),
    );
}
pub(crate) fn configure(ctx: &egui::Context) {
    for (theme, dark) in [(egui::Theme::Light, false), (egui::Theme::Dark, true)] {
        let p = Palette::new(dark);
        let mut style = (*ctx.style_of(theme)).clone();
        style.visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        style.visuals.override_text_color = Some(p.text);
        style.visuals.panel_fill = p.bar;
        style.visuals.window_fill = p.surface;
        style.visuals.extreme_bg_color = if dark {
            Color32::from_rgb(24, 24, 27)
        } else {
            Color32::from_rgb(245, 245, 247)
        };
        style.visuals.faint_bg_color = p.hover;
        style.visuals.selection.bg_fill = p.tint;
        style.visuals.selection.stroke = Stroke::new(1.0, p.accent);
        style.visuals.hyperlink_color = p.accent;
        style.visuals.window_corner_radius = 16.into();
        style.visuals.menu_corner_radius = 12.into();
        style.visuals.window_stroke = Stroke::new(1.0, p.border);
        style.visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 8],
            blur: 32,
            spread: 0,
            color: Color32::from_black_alpha(if dark { 55 } else { 24 }),
        };
        for visuals in [
            &mut style.visuals.widgets.noninteractive,
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            visuals.corner_radius = 8.into();
            visuals.fg_stroke = Stroke::new(1.0, p.text);
            visuals.bg_stroke = Stroke::NONE;
            visuals.expansion = 0.0;
        }
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.secondary);
        style.visuals.widgets.inactive.bg_fill = p.hover;
        style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.hovered.bg_fill = p.hover;
        style.visuals.widgets.hovered.weak_bg_fill = p.hover;
        style.visuals.widgets.active.bg_fill = p.tint;
        style.visuals.widgets.active.weak_bg_fill = p.tint;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.accent);
        style.visuals.widgets.open.bg_fill = p.tint;
        style.visuals.widgets.open.weak_bg_fill = p.tint;
        style.visuals.widgets.open.fg_stroke = Stroke::new(1.0, p.accent);
        style.spacing.button_padding = egui::vec2(11.0, 7.0);
        style.spacing.item_spacing = egui::vec2(6.0, 7.0);
        style.spacing.interact_size = egui::vec2(32.0, 30.0);
        style.spacing.window_margin = Margin::same(18);
        style.spacing.menu_margin = Margin::same(8);
        style.spacing.slider_width = 150.0;
        style.animation_time = 0.12;
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(22.0));
        ctx.set_style_of(theme, style);
    }
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
}
