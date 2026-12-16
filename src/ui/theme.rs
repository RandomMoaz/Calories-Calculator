use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub const BG: Color32 = Color32::from_rgb(12, 13, 16);
pub const PANEL: Color32 = Color32::from_rgb(19, 21, 26);
pub const CARD: Color32 = Color32::from_rgb(27, 30, 37);
pub const CARD_HI: Color32 = Color32::from_rgb(36, 40, 49);
pub const STEEL: Color32 = Color32::from_rgb(52, 57, 68);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 230);
pub const MUTED: Color32 = Color32::from_rgb(140, 146, 158);

pub const ACCENT: Color32 = Color32::from_rgb(198, 255, 0); // neon lime
pub const ACCENT_DIM: Color32 = Color32::from_rgb(110, 140, 10);
pub const HOT: Color32 = Color32::from_rgb(255, 90, 31); // warning orange
pub const DANGER: Color32 = Color32::from_rgb(255, 64, 64);

pub const PROTEIN: Color32 = Color32::from_rgb(255, 77, 109);
pub const CARBS: Color32 = Color32::from_rgb(255, 184, 0);
pub const FAT: Color32 = Color32::from_rgb(61, 169, 252);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let mut v = Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = Color32::from_rgb(8, 9, 11);
        v.faint_bg_color = CARD;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT_DIM;
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.hyperlink_color = ACCENT;
        v.window_corner_radius = CornerRadius::same(12);

        let r = CornerRadius::same(8);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = r;
        }
        v.widgets.noninteractive.bg_fill = CARD;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, STEEL);
        v.widgets.inactive.bg_fill = CARD_HI;
        v.widgets.inactive.weak_bg_fill = CARD_HI;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, STEEL);
        v.widgets.hovered.bg_fill = STEEL;
        v.widgets.hovered.weak_bg_fill = STEEL;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        v.widgets.active.bg_fill = ACCENT_DIM;
        v.widgets.active.weak_bg_fill = ACCENT_DIM;
        v.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT);
        style.visuals = v;

        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 28.0;

        use FontFamily::{Monospace, Proportional};
        style.text_styles = [
            (TextStyle::Heading, FontId::new(26.0, Proportional)),
            (TextStyle::Body, FontId::new(15.0, Proportional)),
            (TextStyle::Button, FontId::new(15.0, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (TextStyle::Monospace, FontId::new(14.0, Monospace)),
        ]
        .into();
    });
}
