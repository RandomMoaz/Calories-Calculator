//! FACTORY METHOD PATTERN
//!
//! The UI only knows a `GoalKind` value. `GoalFactory::create` turns it into a
//! concrete `Goal` object that owns its own rules: calorie adjustment and
//! protein / fat targets. Adding a new goal (e.g. "Recomp") means adding one
//! struct and one factory arm — nothing else changes.

pub trait Goal {
    fn label(&self) -> &'static str;
    fn tagline(&self) -> &'static str;
    /// Multiplier applied to TDEE (e.g. 0.80 = 20 % deficit).
    fn calorie_factor(&self) -> f32;
    /// Grams of protein per kg of body weight.
    fn protein_per_kg(&self) -> f32;
    /// Share of total calories that come from fat.
    fn fat_share(&self) -> f32;
}

pub struct Cut;
pub struct Maintain;
pub struct LeanBulk;
pub struct DirtyBulk;

impl Goal for Cut {
    fn label(&self) -> &'static str {
        "CUT"
    }
    fn tagline(&self) -> &'static str {
        "Shred fat, keep the muscle"
    }
    fn calorie_factor(&self) -> f32 {
        0.80
    }
    fn protein_per_kg(&self) -> f32 {
        2.2
    }
    fn fat_share(&self) -> f32 {
        0.25
    }
}

impl Goal for Maintain {
    fn label(&self) -> &'static str {
        "MAINTAIN"
    }
    fn tagline(&self) -> &'static str {
        "Hold the line, perform"
    }
    fn calorie_factor(&self) -> f32 {
        1.0
    }
    fn protein_per_kg(&self) -> f32 {
        1.8
    }
    fn fat_share(&self) -> f32 {
        0.28
    }
}

impl Goal for LeanBulk {
    fn label(&self) -> &'static str {
        "LEAN BULK"
    }
    fn tagline(&self) -> &'static str {
        "Slow, clean gains"
    }
    fn calorie_factor(&self) -> f32 {
        1.10
    }
    fn protein_per_kg(&self) -> f32 {
        2.0
    }
    fn fat_share(&self) -> f32 {
        0.25
    }
}

impl Goal for DirtyBulk {
    fn label(&self) -> &'static str {
        "MASS GAIN"
    }
    fn tagline(&self) -> &'static str {
        "Eat big, lift big"
    }
    fn calorie_factor(&self) -> f32 {
        1.20
    }
    fn protein_per_kg(&self) -> f32 {
        1.8
    }
    fn fat_share(&self) -> f32 {
        0.30
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalKind {
    Cut,
    Maintain,
    LeanBulk,
    DirtyBulk,
}

impl GoalKind {
    pub const ALL: [GoalKind; 4] = [GoalKind::Cut, GoalKind::Maintain, GoalKind::LeanBulk, GoalKind::DirtyBulk];
}

pub struct GoalFactory;

impl GoalFactory {
    pub fn create(kind: GoalKind) -> Box<dyn Goal> {
        match kind {
            GoalKind::Cut => Box::new(Cut),
            GoalKind::Maintain => Box::new(Maintain),
            GoalKind::LeanBulk => Box::new(LeanBulk),
            GoalKind::DirtyBulk => Box::new(DirtyBulk),
        }
    }
}
