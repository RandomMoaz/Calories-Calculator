use eframe::egui::{self, RichText, Stroke, vec2};

use crate::ai::coach::{self, CoachContext, Priority};
use crate::ui::app::{IronFuelApp, Screen};
use crate::ui::theme::*;
use crate::ui::widgets;

impl IronFuelApp {
    pub(crate) fn dashboard(&mut self, ui: &mut egui::Ui) {
        let t = self.targets.clone();
        let eaten = self.log.totals();

        widgets::heading(ui, &format!("Let's go, {} 🔥", self.profile.name), &format!("{} — {}", t.goal_label, t.goal_tagline));

        // ---- stat cards
        let gap = ui.spacing().item_spacing.x;
        let w = (ui.available_width() - gap * 3.0) / 4.0;
        ui.horizontal(|ui| {
            widgets::stat_card(ui, w, "Daily target", format!("{:.0}", t.daily.kcal), "kcal", ACCENT);
            widgets::stat_card(ui, w, "Eaten", format!("{:.0}", eaten.kcal), "kcal", TEXT);
            widgets::stat_card(ui, w, "Protein", format!("{:.0}", eaten.protein), &format!("/ {:.0} g", t.daily.protein), PROTEIN);
            widgets::stat_card(ui, w, "TDEE", format!("{:.0}", t.tdee), "kcal", MUTED);
        });
        ui.add_space(10.0);

        // ---- ring + macros
        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(300.0, 320.0), |ui| {
                widgets::card(ui, |ui| {
                    ui.set_width(268.0);
                    widgets::section_title(ui, "Calorie budget");
                    ui.vertical_centered(|ui| widgets::calorie_ring(ui, 240.0, eaten.kcal, t.daily.kcal));
                });
            });
            widgets::card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(264.0);
                widgets::section_title(ui, "Macros loaded");
                ui.add_space(6.0);
                widgets::macro_bar(ui, "PROTEIN", eaten.protein, t.daily.protein, PROTEIN);
                widgets::macro_bar(ui, "CARBS", eaten.carbs, t.daily.carbs, CARBS);
                widgets::macro_bar(ui, "FAT", eaten.fat, t.daily.fat, FAT);
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("🍽  Log food").clicked() {
                        self.screen = Screen::FoodLog;
                    }
                    if ui.button("🤖  Generate a plan").clicked() {
                        self.screen = Screen::AiMealGen;
                    }
                    if ui.button("🧮  Edit profile").clicked() {
                        self.screen = Screen::Calculator;
                    }
                });
            });
        });
        ui.add_space(10.0);

        // ---- AI coach
        widgets::card(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "🤖 AI Coach");
            ui.add_space(4.0);
            let ctx = CoachContext { profile: &self.profile, targets: &t, eaten };
            for tip in coach::advise(&ctx).into_iter().take(6) {
                let color = match tip.priority {
                    Priority::High => HOT,
                    Priority::Medium => ACCENT,
                    Priority::Low => MUTED,
                };
                egui::Frame::new()
                    .fill(CARD_HI)
                    .stroke(Stroke::new(1.0, color.gamma_multiply(0.5)))
                    .corner_radius(8)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(tip.title).strong().color(color));
                        ui.label(tip.body);
                    });
                ui.add_space(2.0);
            }
        });
    }
}
