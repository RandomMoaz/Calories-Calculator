use std::time::Instant;

use eframe::egui::{self, RichText, Stroke};

use crate::ai::meal_planner::{self, Diet, PlannerConfig};
use crate::ai::rng::Rng;
use crate::domain::events::AppEvent;
use crate::domain::food::FoodDb;
use crate::domain::log::{AddEntry, Command, LogEntry, MacroCommand};
use crate::ui::app::{IronFuelApp, Screen};
use crate::ui::theme::*;
use crate::ui::widgets;

impl IronFuelApp {
    pub(crate) fn ai_meal_gen(&mut self, ui: &mut egui::Ui) {
        widgets::heading(
            ui,
            "AI Meal Generator",
            "A genetic algorithm evolves hundreds of meal plans and keeps the one closest to your macros.",
        );

        let t = self.targets.daily;
        widgets::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                widgets::section_title(ui, "Target");
                widgets::macro_chip(ui, format!("{:.0} kcal", t.kcal), ACCENT);
                widgets::macro_chip(ui, format!("P {:.0} g", t.protein), PROTEIN);
                widgets::macro_chip(ui, format!("C {:.0} g", t.carbs), CARBS);
                widgets::macro_chip(ui, format!("F {:.0} g", t.fat), FAT);
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Meals / day");
                ui.add(egui::Slider::new(&mut self.planner.meals_per_day, 3..=6));
                ui.add_space(16.0);
                ui.label("Diet");
                ui.selectable_value(&mut self.planner.diet, Diet::Any, "🍗 Anything");
                ui.selectable_value(&mut self.planner.diet, Diet::Vegetarian, "🥦 Vegetarian");
                ui.add_space(16.0);
                ui.label("Generations");
                ui.add(egui::Slider::new(&mut self.planner.generations, 50..=1500).logarithmic(true));
            });
            ui.add_space(10.0);
            if widgets::power_button(ui, "🧬 GENERATE PLAN").clicked() {
                let mut cfg = PlannerConfig::new(t);
                cfg.meals_per_day = self.planner.meals_per_day;
                cfg.diet = self.planner.diet;
                cfg.generations = self.planner.generations;
                let seed = Rng::from_time().next_u64();
                let start = Instant::now();
                let plan = meal_planner::generate(&cfg, seed);
                self.planner.runtime_ms = start.elapsed().as_secs_f32() * 1000.0;
                self.emit(AppEvent::PlanGenerated { accuracy: plan.accuracy });
                self.planner.plan = Some(plan);
            }
        });

        let Some(plan) = self.planner.plan.clone() else {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("🧬").size(48.0));
                ui.label(RichText::new("Hit GENERATE to evolve your first plan.").color(MUTED));
            });
            return;
        };

        ui.add_space(10.0);
        widgets::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("PLAN “{}”", plan.codename.to_uppercase())).size(24.0).strong().color(ACCENT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let acc_color = if plan.accuracy > 92.0 { ACCENT } else if plan.accuracy > 85.0 { CARBS } else { HOT };
                    ui.label(RichText::new(format!("{:.1}% on target", plan.accuracy)).size(18.0).strong().color(acc_color));
                });
            });
            ui.label(
                RichText::new(format!(
                    "{} generations in {:.0} ms · codename invented by a Markov chain",
                    plan.history.len(),
                    self.planner.runtime_ms
                ))
                .color(MUTED),
            );
            ui.add_space(6.0);
            widgets::sparkline(ui, &plan.history, 80.0, ACCENT);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let x = plan.totals;
                widgets::macro_chip(ui, format!("{:.0} / {:.0} kcal", x.kcal, t.kcal), ACCENT);
                widgets::macro_chip(ui, format!("P {:.0} / {:.0}", x.protein, t.protein), PROTEIN);
                widgets::macro_chip(ui, format!("C {:.0} / {:.0}", x.carbs, t.carbs), CARBS);
                widgets::macro_chip(ui, format!("F {:.0} / {:.0}", x.fat, t.fat), FAT);
            });
        });

        ui.add_space(10.0);
        let db = FoodDb::get();
        let cols = 2;
        for row in plan.meals.chunks(cols) {
            ui.columns(cols, |c| {
                for (i, meal) in row.iter().enumerate() {
                    let ui = &mut c[i];
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, STEEL))
                        .corner_radius(14)
                        .inner_margin(14)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(meal.name.to_uppercase()).strong().color(ACCENT));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(RichText::new(format!("{:.0} kcal", meal.macros.kcal)).strong());
                                });
                            });
                            for item in &meal.items {
                                let f = db.by_id(item.food_id);
                                ui.label(format!(
                                    "{} {} — {:.0} g",
                                    f.category.icon(),
                                    f.name,
                                    f.serving_g * item.servings
                                ));
                            }
                            ui.label(
                                RichText::new(format!(
                                    "P {:.0} · C {:.0} · F {:.0}",
                                    meal.macros.protein, meal.macros.carbs, meal.macros.fat
                                ))
                                .size(12.0)
                                .color(MUTED),
                            );
                        });
                }
            });
            ui.add_space(6.0);
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if widgets::power_button(ui, "✅ LOG ENTIRE PLAN").clicked() {
                let cmds: Vec<Box<dyn Command>> = plan
                    .meals
                    .iter()
                    .flat_map(|m| {
                        m.items.iter().map(move |it| {
                            Box::new(AddEntry::new(LogEntry {
                                food_id: it.food_id,
                                servings: it.servings,
                                meal: m.name.to_string(),
                            })) as Box<dyn Command>
                        })
                    })
                    .collect();
                self.run_command(Box::new(MacroCommand::new(format!("Logged plan {}", plan.codename), cmds)));
                self.emit(AppEvent::Info(format!("Plan {} added to today — Ctrl+Z to undo", plan.codename)));
                self.screen = Screen::Dashboard;
            }
            ui.label(RichText::new("Adds every item as one undoable step (Composite Command).").color(MUTED));
        });

        ui.add_space(12.0);
        egui::CollapsingHeader::new(RichText::new("How the AI works").color(ACCENT)).show(ui, |ui| {
            ui.label("1. Chromosome = a full day; each meal has slots (protein · carb · veg…) and each gene picks a food + portion.");
            ui.label("2. Fitness = weighted % error on calories (×3), protein (×2), carbs and fat, plus a variety penalty.");
            ui.label("3. Each generation: tournament selection → uniform crossover → mutation (swap food or ±¼ serving).");
            ui.label("4. The best 4 plans survive untouched (elitism), so the curve above can only go down.");
        });
    }
}
