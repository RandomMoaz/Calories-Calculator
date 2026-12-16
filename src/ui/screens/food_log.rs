use eframe::egui::{self, RichText};

use crate::domain::events::AppEvent;
use crate::domain::food::FoodDb;
use crate::domain::log::{AddEntry, ClearLog, LogEntry, RemoveEntry};
use crate::ui::app::IronFuelApp;
use crate::ui::theme::*;
use crate::ui::widgets;

use super::MEALS;

impl IronFuelApp {
    pub(crate) fn food_log(&mut self, ui: &mut egui::Ui) {
        widgets::heading(ui, "Food Log", "Every add / remove is a Command — Ctrl+Z to undo, Ctrl+Y to redo.");

        ui.columns(2, |cols| {
            self.food_picker(&mut cols[0]);
            self.todays_log(&mut cols[1]);
        });
    }

    fn food_picker(&mut self, ui: &mut egui::Ui) {
        widgets::card(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::section_title(ui, "Food database");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍 Search food…").desired_width(180.0));
                ui.add(egui::DragValue::new(&mut self.add_servings).range(0.25..=6.0).speed(0.05).suffix(" srv"));
                egui::ComboBox::from_id_salt("meal").selected_text(self.add_meal).show_ui(ui, |ui| {
                    for m in MEALS {
                        ui.selectable_value(&mut self.add_meal, m, m);
                    }
                });
            });
            ui.add_space(6.0);

            let mut to_add = None;
            egui::ScrollArea::vertical().id_salt("foods").max_height(460.0).show(ui, |ui| {
                egui::Grid::new("foods_grid").num_columns(4).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                    for food in FoodDb::get().search(&self.search) {
                        ui.label(format!("{} {}", food.category.icon(), food.name));
                        ui.label(RichText::new(format!("{:.0} g", food.serving_g)).color(MUTED));
                        ui.label(
                            RichText::new(format!("{:.0} kcal · P{:.0}", food.kcal * self.add_servings, food.protein * self.add_servings))
                                .color(MUTED),
                        );
                        if ui.button(RichText::new(" + ").strong().color(ACCENT)).clicked() {
                            to_add = Some(food.id);
                        }
                        ui.end_row();
                    }
                });
            });

            if let Some(id) = to_add {
                let entry = LogEntry { food_id: id, servings: self.add_servings, meal: self.add_meal.to_string() };
                let kcal = entry.macros().kcal;
                self.run_command(Box::new(AddEntry::new(entry)));
                self.emit(AppEvent::FoodLogged { name: FoodDb::get().by_id(id).name.to_string(), kcal });
            }
        });
    }

    fn todays_log(&mut self, ui: &mut egui::Ui) {
        widgets::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                widgets::section_title(ui, "Today");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!self.log.entries().is_empty(), egui::Button::new("🗑 Clear")).clicked() {
                        self.run_command(Box::new(ClearLog::new()));
                    }
                    if ui.add_enabled(self.history.can_redo(), egui::Button::new("↷ Redo")).clicked() {
                        self.redo();
                    }
                    if ui.add_enabled(self.history.can_undo(), egui::Button::new("↶ Undo")).clicked() {
                        self.undo();
                    }
                });
            });

            let totals = self.log.totals();
            let t = self.targets.daily;
            ui.horizontal_wrapped(|ui| {
                widgets::macro_chip(ui, format!("{:.0} / {:.0} kcal", totals.kcal, t.kcal), ACCENT);
                widgets::macro_chip(ui, format!("P {:.0}", totals.protein), PROTEIN);
                widgets::macro_chip(ui, format!("C {:.0}", totals.carbs), CARBS);
                widgets::macro_chip(ui, format!("F {:.0}", totals.fat), FAT);
            });
            ui.add_space(6.0);

            if self.log.entries().is_empty() {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🍽").size(40.0));
                    ui.label(RichText::new("Nothing logged yet. Add food or let the AI build a plan.").color(MUTED));
                });
                return;
            }

            let db = FoodDb::get();
            let mut remove = None;
            egui::ScrollArea::vertical().id_salt("log").max_height(440.0).show(ui, |ui| {
                for meal in MEALS {
                    let items: Vec<(usize, &LogEntry)> =
                        self.log.entries().iter().enumerate().filter(|(_, e)| e.meal == meal).collect();
                    if items.is_empty() {
                        continue;
                    }
                    let kcal: f32 = items.iter().map(|(_, e)| e.macros().kcal).sum();
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("{meal}  ·  {kcal:.0} kcal")).strong().color(ACCENT));
                    for (idx, e) in items {
                        let f = db.by_id(e.food_id);
                        let m = e.macros();
                        ui.horizontal(|ui| {
                            ui.label(format!("{} {} × {:.2}", f.category.icon(), f.name, e.servings));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("✖").on_hover_text("Remove").clicked() {
                                    remove = Some(idx);
                                }
                                ui.label(RichText::new(format!("{:.0} kcal · P{:.0} C{:.0} F{:.0}", m.kcal, m.protein, m.carbs, m.fat)).color(MUTED));
                            });
                        });
                    }
                }
            });
            if let Some(i) = remove {
                self.run_command(Box::new(RemoveEntry::new(i)));
            }
        });
    }
}
