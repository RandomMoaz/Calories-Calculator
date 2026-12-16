//! Application shell: state, navigation (State pattern via `Screen`),
//! event wiring and toast rendering.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use eframe::egui::{self, Align2, Color32, RichText, Stroke, vec2};

use crate::ai::meal_planner::{Diet, MealPlan};
use crate::domain::bmr::BmrFormula;
use crate::domain::calculator::{CalorieCalculator, Targets};
use crate::domain::events::{AppEvent, EventBus, MilestoneObserver, ToastKind, ToastObserver, ToastQueue};
use crate::domain::goals::GoalKind;
use crate::domain::log::{Command, CommandHistory, FoodLog};
use crate::domain::profile::{ActivityLevel, Sex, UserProfile};

use super::theme::{self, *};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Screen {
    Dashboard,
    Calculator,
    FoodLog,
    AiMealGen,
}

impl Screen {
    const ALL: [(Screen, &'static str, &'static str); 4] = [
        (Screen::Dashboard, "🏠", "Dashboard"),
        (Screen::Calculator, "🧮", "Calculator"),
        (Screen::FoodLog, "🍽", "Food Log"),
        (Screen::AiMealGen, "🤖", "AI Meal Gen"),
    ];
}

/// Raw form values — turned into a `UserProfile` by the Builder.
pub struct ProfileForm {
    pub name: String,
    pub sex: Sex,
    pub age: u32,
    pub weight_kg: f32,
    pub height_cm: f32,
    pub know_bf: bool,
    pub body_fat: f32,
    pub activity: ActivityLevel,
    pub formula: BmrFormula,
    pub goal: GoalKind,
}

impl Default for ProfileForm {
    fn default() -> Self {
        Self {
            name: "Athlete".into(),
            sex: Sex::Male,
            age: 25,
            weight_kg: 78.0,
            height_cm: 178.0,
            know_bf: false,
            body_fat: 16.0,
            activity: ActivityLevel::Moderate,
            formula: BmrFormula::Mifflin,
            goal: GoalKind::LeanBulk,
        }
    }
}

pub struct PlannerUi {
    pub meals_per_day: usize,
    pub diet: Diet,
    pub generations: usize,
    pub plan: Option<MealPlan>,
    pub runtime_ms: f32,
}

pub struct IronFuelApp {
    pub screen: Screen,
    pub form: ProfileForm,
    pub form_error: Option<String>,
    pub profile: UserProfile,
    pub targets: Targets,

    pub log: FoodLog,
    pub history: CommandHistory,
    pub search: String,
    pub add_servings: f32,
    pub add_meal: &'static str,

    pub planner: PlannerUi,

    bus: EventBus,
    toasts: ToastQueue,
    clock: Rc<RefCell<f64>>,
}

impl IronFuelApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);

        let toasts: ToastQueue = Rc::new(RefCell::new(VecDeque::new()));
        let clock = Rc::new(RefCell::new(0.0));
        let mut bus = EventBus::default();
        bus.subscribe(Box::new(ToastObserver::new(toasts.clone(), clock.clone())));
        bus.subscribe(Box::new(MilestoneObserver::new(toasts.clone(), clock.clone())));

        let form = ProfileForm::default();
        let profile = UserProfile::builder()
            .name(form.name.clone())
            .sex(form.sex)
            .age(form.age)
            .weight_kg(form.weight_kg)
            .height_cm(form.height_cm)
            .activity(form.activity)
            .build()
            .expect("default profile is valid");
        let targets = CalorieCalculator::calculate(&profile, form.formula, form.goal);

        let mut app = Self {
            screen: Screen::Dashboard,
            form,
            form_error: None,
            profile,
            targets,
            log: FoodLog::default(),
            history: CommandHistory::default(),
            search: String::new(),
            add_servings: 1.0,
            add_meal: "Breakfast",
            planner: PlannerUi { meals_per_day: 4, diet: Diet::Any, generations: 300, plan: None, runtime_ms: 0.0 },
            bus,
            toasts,
            clock,
        };
        app.emit(AppEvent::Info("Welcome to IRON FUEL — let's eat for gains 💪".into()));
        app
    }

    pub fn emit(&mut self, e: AppEvent) {
        self.bus.publish(e);
    }

    /// Build a profile from the form (Builder) and recalc targets (Facade).
    pub fn recalculate(&mut self) {
        let f = &self.form;
        let built = UserProfile::builder()
            .name(f.name.clone())
            .sex(f.sex)
            .age(f.age)
            .weight_kg(f.weight_kg)
            .height_cm(f.height_cm)
            .body_fat_pct(f.know_bf.then_some(f.body_fat))
            .activity(f.activity)
            .build();
        match built {
            Ok(p) => {
                self.targets = CalorieCalculator::calculate(&p, f.formula, f.goal);
                self.profile = p;
                self.form_error = None;
                self.emit(AppEvent::TargetsCalculated { kcal: self.targets.daily.kcal });
                self.notify_log_changed();
            }
            Err(e) => self.form_error = Some(e.to_string()),
        }
    }

    pub fn run_command(&mut self, cmd: Box<dyn Command>) {
        self.history.run(cmd, &mut self.log);
        self.notify_log_changed();
    }

    pub fn undo(&mut self) {
        if let Some(d) = self.history.undo(&mut self.log) {
            self.emit(AppEvent::Info(format!("↶ Undo: {d}")));
            self.notify_log_changed();
        }
    }

    pub fn redo(&mut self) {
        if let Some(d) = self.history.redo(&mut self.log) {
            self.emit(AppEvent::Info(format!("↷ Redo: {d}")));
            self.notify_log_changed();
        }
    }

    fn notify_log_changed(&mut self) {
        let t = self.log.totals();
        self.emit(AppEvent::LogChanged {
            total_kcal: t.kcal,
            target_kcal: self.targets.daily.kcal,
            total_protein: t.protein,
            target_protein: self.targets.daily.protein,
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("🏋").size(40.0));
            ui.label(RichText::new("IRON FUEL").size(26.0).strong().color(ACCENT));
            ui.label(RichText::new("EAT · LIFT · REPEAT").size(11.0).color(MUTED));
        });
        ui.add_space(24.0);

        for (screen, icon, label) in Screen::ALL {
            let selected = self.screen == screen;
            let text = RichText::new(format!("{icon}   {label}"))
                .size(16.0)
                .color(if selected { Color32::BLACK } else { TEXT })
                .strong();
            let btn = egui::Button::new(text)
                .fill(if selected { ACCENT } else { Color32::TRANSPARENT })
                .stroke(Stroke::NONE)
                .corner_radius(10)
                .min_size(vec2(ui.available_width(), 42.0));
            if ui.add(btn).clicked() {
                self.screen = screen;
            }
        }

        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(14.0);
            let eaten = self.log.totals();
            let t = &self.targets;
            ui.label(RichText::new(format!("{} · {}", t.goal_label, t.formula_name)).size(11.0).color(MUTED));
            ui.label(
                RichText::new(format!("{:.0} / {:.0} kcal", eaten.kcal, t.daily.kcal)).size(15.0).strong().color(ACCENT),
            );
            ui.label(RichText::new(format!("👤 {}", self.profile.name)).color(TEXT));
            ui.separator();
        });
    }

    fn draw_toasts(&self, ctx: &egui::Context, now: f64) {
        const LIFE: f64 = 3.5;
        self.toasts.borrow_mut().retain(|t| now - t.born < LIFE);
        let toasts: Vec<_> = self.toasts.borrow().iter().cloned().collect();
        if toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::unique("iron_fuel_toasts")).anchor(Align2::RIGHT_BOTTOM, vec2(-18.0, -18.0)).show(ctx, |ui| {
            for t in toasts {
                let age = now - t.born;
                let alpha = (((LIFE - age) / 0.4).min(age / 0.15).clamp(0.0, 1.0)) as f32;
                let color = match t.kind {
                    ToastKind::Info => TEXT,
                    ToastKind::Success => ACCENT,
                    ToastKind::Warning => HOT,
                };
                egui::Frame::new()
                    .fill(PANEL.gamma_multiply(alpha))
                    .stroke(Stroke::new(1.5, color.gamma_multiply(alpha)))
                    .corner_radius(10)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_min_width(260.0);
                        ui.label(RichText::new(&t.text).strong().color(color.gamma_multiply(alpha)));
                    });
                ui.add_space(6.0);
            }
        });
        ctx.request_repaint();
    }
}

impl eframe::App for IronFuelApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        *self.clock.borrow_mut() = now;

        // Keyboard shortcuts for the Command history.
        let (undo, redo) = ctx.input(|i| {
            let cmd = i.modifiers.command;
            (
                cmd && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                cmd && (i.key_pressed(egui::Key::Y) || (i.modifiers.shift && i.key_pressed(egui::Key::Z))),
            )
        });
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }

        egui::Panel::left("nav")
            .exact_size(220.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(PANEL).inner_margin(14).stroke(Stroke::new(1.0, STEEL)))
            .show(ui, |ui| self.sidebar(ui));

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(24)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(self.screen).auto_shrink(false).show(ui, |ui| match self.screen {
                Screen::Dashboard => self.dashboard(ui),
                Screen::Calculator => self.calculator(ui),
                Screen::FoodLog => self.food_log(ui),
                Screen::AiMealGen => self.ai_meal_gen(ui),
            });
        });

        self.draw_toasts(&ctx, now);
    }
}
