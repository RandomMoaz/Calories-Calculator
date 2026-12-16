use std::f32::consts::{PI, TAU};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, Ui, vec2,
};

use super::theme::*;

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, STEEL))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(16)
        .show(ui, |ui| ui.vertical(add).inner)
        .inner
}

pub fn section_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(13.0).color(ACCENT).strong());
}

pub fn heading(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(30.0).strong().color(TEXT));
    ui.label(RichText::new(subtitle).color(MUTED));
    ui.add_space(8.0);
}

/// Big neon call-to-action button.
pub fn power_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(17.0).strong().color(Color32::BLACK))
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(10)
            .min_size(vec2(200.0, 44.0)),
    )
}

pub fn stat_card(ui: &mut Ui, width: f32, label: &str, value: String, unit: &str, color: Color32) {
    ui.allocate_ui(vec2(width, 96.0), |ui| {
        egui::Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, STEEL))
            .corner_radius(14)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(width - 28.0);
                ui.label(RichText::new(label.to_uppercase()).size(12.0).color(MUTED));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(value).size(30.0).strong().color(color));
                    ui.label(RichText::new(unit).color(MUTED));
                });
            });
    });
}

fn arc_points(center: Pos2, radius: f32, start: f32, sweep: f32) -> Vec<Pos2> {
    let n = ((sweep.abs() / TAU) * 120.0).ceil().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = start + sweep * i as f32 / n as f32;
            center + vec2(a.cos(), a.sin()) * radius
        })
        .collect()
}

/// Calorie progress ring. Turns orange then red when the user goes over.
pub fn calorie_ring(ui: &mut Ui, size: f32, eaten: f32, target: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.40;
    let thick = size * 0.085;

    p.circle_stroke(c, r, Stroke::new(thick, CARD_HI));

    let frac = if target > 0.0 { eaten / target } else { 0.0 };
    // lime while on track / on target, orange when slightly over, red when way over
    let color = if frac > 1.15 {
        DANGER
    } else if frac > 1.03 {
        HOT
    } else {
        ACCENT
    };
    let sweep = frac.clamp(0.0, 1.0) * TAU;
    if sweep > 0.01 {
        // glow + main stroke
        p.add(Shape::line(arc_points(c, r, -PI / 2.0, sweep), Stroke::new(thick + 8.0, color.gamma_multiply(0.15))));
        p.add(Shape::line(arc_points(c, r, -PI / 2.0, sweep), Stroke::new(thick, color)));
    }
    if frac > 1.0 {
        let extra = ((frac - 1.0).min(1.0)) * TAU;
        p.add(Shape::line(arc_points(c, r - thick, -PI / 2.0, extra), Stroke::new(thick * 0.4, DANGER)));
    }

    let left = target - eaten;
    p.text(c - vec2(0.0, 14.0), Align2::CENTER_CENTER, format!("{:.0}", left.abs()), FontId::proportional(size * 0.15), TEXT);
    p.text(
        c + vec2(0.0, size * 0.09),
        Align2::CENTER_CENTER,
        if left >= 0.0 { "KCAL LEFT" } else { "KCAL OVER" },
        FontId::proportional(12.0),
        if left >= 0.0 { MUTED } else { DANGER },
    );
    p.text(
        c + vec2(0.0, size * 0.17),
        Align2::CENTER_CENTER,
        format!("{:.0}%", frac * 100.0),
        FontId::proportional(13.0),
        color,
    );
}

/// Horizontal macro bar like a loading barbell.
pub fn macro_bar(ui: &mut Ui, label: &str, eaten: f32, target: f32, color: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).strong().color(color));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("{eaten:.0} / {target:.0} g")).color(MUTED));
        });
    });
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 7, CARD_HI);
    let frac = if target > 0.0 { (eaten / target).clamp(0.0, 1.0) } else { 0.0 };
    if frac > 0.0 {
        let fill = Rect::from_min_size(rect.min, vec2(rect.width() * frac, rect.height()));
        p.rect_filled(fill, 7, color);
    }
    // plate markers every 25 %
    for i in 1..4 {
        let x = rect.left() + rect.width() * i as f32 / 4.0;
        p.line_segment([Pos2::new(x, rect.top() + 3.0), Pos2::new(x, rect.bottom() - 3.0)], Stroke::new(1.0, BG));
    }
    ui.add_space(6.0);
}

/// "Training curve" of the genetic algorithm (lower is better).
pub fn sparkline(ui: &mut Ui, values: &[f32], height: f32, color: Color32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 8, Color32::from_rgb(16, 18, 22));
    if values.len() < 2 {
        return;
    }
    let max = values.iter().cloned().fold(f32::MIN, f32::max).max(1e-6);
    let min = values.iter().cloned().fold(f32::MAX, f32::min);
    let span = (max - min).max(1e-6);
    let inner = rect.shrink(8.0);
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = inner.left() + inner.width() * i as f32 / (values.len() - 1) as f32;
            let y = inner.bottom() - inner.height() * ((v - min) / span);
            Pos2::new(x, y)
        })
        .collect();
    p.add(Shape::line(pts.clone(), Stroke::new(5.0, color.gamma_multiply(0.15))));
    p.add(Shape::line(pts, Stroke::new(2.0, color)));
    p.text(inner.left_top(), Align2::LEFT_TOP, "error", FontId::proportional(11.0), MUTED);
    p.text(inner.right_bottom(), Align2::RIGHT_BOTTOM, format!("{} gens", values.len()), FontId::proportional(11.0), MUTED);
}

/// Horizontal bars comparing values (BMR formulas).
pub fn compare_bars(ui: &mut Ui, rows: &[(&str, f32)], highlight: &str) {
    let max = rows.iter().map(|r| r.1).fold(1.0, f32::max);
    for (name, v) in rows {
        let selected = *name == highlight;
        ui.horizontal(|ui| {
            ui.add_sized(
                vec2(130.0, 18.0),
                egui::Label::new(RichText::new(*name).color(if selected { ACCENT } else { MUTED })),
            );
            let w = ui.available_width() - 80.0;
            let (rect, _) = ui.allocate_exact_size(vec2(w.max(40.0), 16.0), Sense::hover());
            ui.painter().rect_filled(rect, 4, CARD_HI);
            let fill = Rect::from_min_size(rect.min, vec2(rect.width() * v / max, rect.height()));
            ui.painter().rect_filled(fill, 4, if selected { ACCENT } else { STEEL });
            ui.label(RichText::new(format!("{v:.0}")).strong());
        });
    }
}

pub fn macro_chip(ui: &mut Ui, text: String, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(color));
        });
}
