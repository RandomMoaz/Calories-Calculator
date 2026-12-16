use eframe::egui::{self, RichText};

use crate::domain::bmr::BmrFormula;
use crate::domain::calculator::CalorieCalculator;
use crate::domain::goals::{GoalFactory, GoalKind};
use crate::domain::profile::{ActivityLevel, Sex};
use crate::ui::app::IronFuelApp;
use crate::ui::theme::*;
use crate::ui::widgets;

impl IronFuelApp {
    pub(crate) fn calculator(&mut self, ui: &mut egui::Ui) {
        widgets::heading(ui, "Calorie Calculator", "Dial in your numbers — pick a formula, pick a goal.");

        ui.columns(2, |cols| {
            // ------------------------------------------------ form
            let ui = &mut cols[0];
            widgets::card(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::section_title(ui, "Your stats");
                ui.add_space(4.0);
                let f = &mut self.form;
                egui::Grid::new("form").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
                    ui.label("Name");
                    ui.text_edit_singleline(&mut f.name);
                    ui.end_row();

                    ui.label("Sex");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut f.sex, Sex::Male, "♂ Male");
                        ui.selectable_value(&mut f.sex, Sex::Female, "♀ Female");
                    });
                    ui.end_row();

                    ui.label("Age");
                    ui.add(egui::DragValue::new(&mut f.age).range(15..=90).suffix(" yrs"));
                    ui.end_row();

                    ui.label("Weight");
                    ui.add(egui::DragValue::new(&mut f.weight_kg).range(35.0..=250.0).speed(0.2).suffix(" kg"));
                    ui.end_row();

                    ui.label("Height");
                    ui.add(egui::DragValue::new(&mut f.height_cm).range(130.0..=230.0).speed(0.5).suffix(" cm"));
                    ui.end_row();

                    ui.label("Body fat");
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut f.know_bf, "I know it");
                        ui.add_enabled(
                            f.know_bf,
                            egui::DragValue::new(&mut f.body_fat).range(3.0..=60.0).speed(0.1).suffix(" %"),
                        );
                    });
                    ui.end_row();

                    ui.label("Activity");
                    egui::ComboBox::from_id_salt("activity")
                        .width(220.0)
                        .selected_text(format!("{} — {}", f.activity, f.activity.description()))
                        .show_ui(ui, |ui| {
                            for a in ActivityLevel::ALL {
                                ui.selectable_value(&mut f.activity, a, format!("{a} — {}", a.description()));
                            }
                        });
                    ui.end_row();
                });

                ui.add_space(10.0);
                widgets::section_title(ui, "Formula  (Strategy pattern)");
                for formula in BmrFormula::ALL {
                    let s = formula.strategy();
                    ui.radio_value(&mut f.formula, formula, format!("{} — {}", s.name(), s.info()));
                }

                ui.add_space(10.0);
                widgets::section_title(ui, "Goal  (Factory pattern)");
                ui.horizontal_wrapped(|ui| {
                    for g in GoalKind::ALL {
                        let goal = GoalFactory::create(g);
                        ui.selectable_value(&mut f.goal, g, RichText::new(goal.label()).strong())
                            .on_hover_text(goal.tagline());
                    }
                });

                ui.add_space(14.0);
                if widgets::power_button(ui, "⚡ CALCULATE").clicked() {
                    self.recalculate();
                }
                if let Some(err) = &self.form_error {
                    ui.colored_label(DANGER, format!("⚠ {err}"));
                }
            });

            // ------------------------------------------------ results
            let ui = &mut cols[1];
            let t = &self.targets;
            let p = &self.profile;
            widgets::card(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::section_title(ui, "Your daily target");
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{:.0}", t.daily.kcal)).size(52.0).strong().color(ACCENT));
                    ui.label(RichText::new("kcal / day").color(MUTED));
                });
                ui.label(RichText::new(format!("{} · {}", t.goal_label, t.goal_tagline)).color(TEXT));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    widgets::macro_chip(ui, format!("P {:.0} g", t.daily.protein), PROTEIN);
                    widgets::macro_chip(ui, format!("C {:.0} g", t.daily.carbs), CARBS);
                    widgets::macro_chip(ui, format!("F {:.0} g", t.daily.fat), FAT);
                });
                ui.add_space(10.0);
                egui::Grid::new("results").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                    ui.label(RichText::new("BMR").color(MUTED));
                    ui.label(format!("{:.0} kcal  ({})", t.bmr, t.formula_name));
                    ui.end_row();
                    ui.label(RichText::new("TDEE").color(MUTED));
                    ui.label(format!("{:.0} kcal  (× {})", t.tdee, p.activity.multiplier()));
                    ui.end_row();
                    ui.label(RichText::new("BMI").color(MUTED));
                    ui.label(format!("{:.1}", p.bmi()));
                    ui.end_row();
                    if let Some(lbm) = p.lean_mass_kg() {
                        ui.label(RichText::new("Lean mass").color(MUTED));
                        ui.label(format!("{lbm:.1} kg"));
                        ui.end_row();
                    }
                });
            });
            ui.add_space(8.0);
            widgets::card(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::section_title(ui, "BMR by formula");
                ui.add_space(4.0);
                let rows = CalorieCalculator::compare(p);
                widgets::compare_bars(ui, &rows, t.formula_name);
            });
        });
    }
}
