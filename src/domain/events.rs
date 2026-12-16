//! OBSERVER PATTERN
//!
//! The app publishes `AppEvent`s to an `EventBus`. Observers subscribe and
//! react independently — the code that logs food does not know that a toast
//! pops up or that the "PR" tracker updates. New reactions = new observer.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum AppEvent {
    TargetsCalculated { kcal: f32 },
    FoodLogged { name: String, kcal: f32 },
    LogChanged { total_kcal: f32, target_kcal: f32, total_protein: f32, target_protein: f32 },
    PlanGenerated { accuracy: f32 },
    Info(String),
}

pub trait Observer {
    fn on_event(&mut self, event: &AppEvent);
}

#[derive(Default)]
pub struct EventBus {
    observers: Vec<Box<dyn Observer>>,
}

impl EventBus {
    pub fn subscribe(&mut self, o: Box<dyn Observer>) {
        self.observers.push(o);
    }

    pub fn publish(&mut self, event: AppEvent) {
        for o in &mut self.observers {
            o.on_event(&event);
        }
    }
}

// ---------------------------------------------------------------- observers

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
}

#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    pub born: f64,
}

/// Shared queue the UI reads to draw toasts.
pub type ToastQueue = Rc<RefCell<VecDeque<Toast>>>;

/// Turns events into on-screen notifications.
pub struct ToastObserver {
    queue: ToastQueue,
    clock: Rc<RefCell<f64>>,
}

impl ToastObserver {
    pub fn new(queue: ToastQueue, clock: Rc<RefCell<f64>>) -> Self {
        Self { queue, clock }
    }

    fn push(&self, text: String, kind: ToastKind) {
        let mut q = self.queue.borrow_mut();
        q.push_back(Toast { text, kind, born: *self.clock.borrow() });
        while q.len() > 4 {
            q.pop_front();
        }
    }
}

impl Observer for ToastObserver {
    fn on_event(&mut self, event: &AppEvent) {
        match event {
            AppEvent::TargetsCalculated { kcal } => {
                self.push(format!("Targets locked in: {kcal:.0} kcal/day"), ToastKind::Success)
            }
            AppEvent::FoodLogged { name, kcal } => self.push(format!("+{kcal:.0} kcal · {name}"), ToastKind::Info),
            AppEvent::PlanGenerated { accuracy } => {
                self.push(format!("AI plan ready — {accuracy:.1}% on target"), ToastKind::Success)
            }
            AppEvent::Info(s) => self.push(s.clone(), ToastKind::Info),
            AppEvent::LogChanged { .. } => {}
        }
    }
}

/// Watches the log and fires one-shot "milestone" toasts (protein hit, over budget).
pub struct MilestoneObserver {
    queue: ToastQueue,
    clock: Rc<RefCell<f64>>,
    protein_hit: bool,
    over_budget: bool,
}

impl MilestoneObserver {
    pub fn new(queue: ToastQueue, clock: Rc<RefCell<f64>>) -> Self {
        Self { queue, clock, protein_hit: false, over_budget: false }
    }
}

impl Observer for MilestoneObserver {
    fn on_event(&mut self, event: &AppEvent) {
        let AppEvent::LogChanged { total_kcal, target_kcal, total_protein, target_protein } = *event else {
            return;
        };
        let now = *self.clock.borrow();
        let mut q = self.queue.borrow_mut();

        let hit = target_protein > 0.0 && total_protein >= target_protein;
        if hit && !self.protein_hit {
            q.push_back(Toast { text: "💪 PROTEIN GOAL SMASHED!".into(), kind: ToastKind::Success, born: now });
        }
        self.protein_hit = hit;

        let over = target_kcal > 0.0 && total_kcal > target_kcal * 1.05;
        if over && !self.over_budget {
            q.push_back(Toast { text: "⚠ Over today's calorie budget".into(), kind: ToastKind::Warning, born: now });
        }
        self.over_budget = over;
    }
}
