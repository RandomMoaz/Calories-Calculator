//! FACADE PATTERN
//!
//! `CalorieCalculator::calculate` hides the Strategy (BMR formula), the
//! activity multiplier and the Factory-made Goal behind one call that returns
//! everything the UI needs.

use super::bmr::BmrFormula;
use super::food::Macros;
use super::goals::{GoalFactory, GoalKind};
use super::profile::UserProfile;

#[derive(Clone, Debug)]
pub struct Targets {
    pub formula_name: &'static str,
    pub goal_label: &'static str,
    pub goal_tagline: &'static str,
    pub bmr: f32,
    pub tdee: f32,
    pub daily: Macros,
}

pub struct CalorieCalculator;

impl CalorieCalculator {
    pub fn calculate(profile: &UserProfile, formula: BmrFormula, goal: GoalKind) -> Targets {
        let strategy = formula.strategy();
        let goal = GoalFactory::create(goal);

        let bmr = strategy.bmr(profile);
        let tdee = bmr * profile.activity.multiplier();
        // Never go below BMR-ish safety floor on a cut.
        let kcal = (tdee * goal.calorie_factor()).max(bmr * 1.05).round();

        let protein = (profile.weight_kg * goal.protein_per_kg()).round();
        let fat = (kcal * goal.fat_share() / 9.0).round();
        let carbs = ((kcal - protein * 4.0 - fat * 9.0) / 4.0).max(0.0).round();

        Targets {
            formula_name: strategy.name(),
            goal_label: goal.label(),
            goal_tagline: goal.tagline(),
            bmr,
            tdee,
            daily: Macros { kcal, protein, carbs, fat },
        }
    }

    /// Run every BMR strategy — used for the comparison chart.
    pub fn compare(profile: &UserProfile) -> Vec<(&'static str, f32)> {
        BmrFormula::ALL
            .iter()
            .map(|f| {
                let s = f.strategy();
                (s.name(), s.bmr(profile))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::profile::{ActivityLevel, Sex};

    #[test]
    fn macros_add_up_to_calories() {
        let p = UserProfile::builder()
            .sex(Sex::Male)
            .age(25)
            .weight_kg(75.0)
            .height_cm(178.0)
            .activity(ActivityLevel::Moderate)
            .build()
            .unwrap();
        let t = CalorieCalculator::calculate(&p, BmrFormula::Mifflin, GoalKind::LeanBulk);
        let from_macros = t.daily.protein * 4.0 + t.daily.carbs * 4.0 + t.daily.fat * 9.0;
        assert!((from_macros - t.daily.kcal).abs() < 15.0);
        assert!(t.daily.kcal > t.tdee);
    }
}
