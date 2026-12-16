//! STRATEGY PATTERN
//!
//! Several scientific formulas estimate Basal Metabolic Rate. Each one is a
//! strategy behind the `BmrStrategy` trait, so the calculator can switch
//! formula at runtime without any `if/else` chains.

use super::profile::{Sex, UserProfile};

pub trait BmrStrategy {
    fn name(&self) -> &'static str;
    fn info(&self) -> &'static str;
    fn bmr(&self, p: &UserProfile) -> f32;
}

/// Mifflin–St Jeor (1990) — the modern default.
pub struct MifflinStJeor;

impl BmrStrategy for MifflinStJeor {
    fn name(&self) -> &'static str {
        "Mifflin-St Jeor"
    }
    fn info(&self) -> &'static str {
        "Most accurate for the general population"
    }
    fn bmr(&self, p: &UserProfile) -> f32 {
        let base = 10.0 * p.weight_kg + 6.25 * p.height_cm - 5.0 * p.age as f32;
        match p.sex {
            Sex::Male => base + 5.0,
            Sex::Female => base - 161.0,
        }
    }
}

/// Revised Harris–Benedict (Roza & Shizgal, 1984).
pub struct HarrisBenedict;

impl BmrStrategy for HarrisBenedict {
    fn name(&self) -> &'static str {
        "Harris-Benedict"
    }
    fn info(&self) -> &'static str {
        "Classic formula, slightly higher estimates"
    }
    fn bmr(&self, p: &UserProfile) -> f32 {
        let (w, h, a) = (p.weight_kg, p.height_cm, p.age as f32);
        match p.sex {
            Sex::Male => 88.362 + 13.397 * w + 4.799 * h - 5.677 * a,
            Sex::Female => 447.593 + 9.247 * w + 3.098 * h - 4.330 * a,
        }
    }
}

/// Katch–McArdle — uses lean body mass; best for lifters who know their body-fat %.
/// Falls back to Mifflin–St Jeor when body-fat is unknown.
pub struct KatchMcArdle;

impl BmrStrategy for KatchMcArdle {
    fn name(&self) -> &'static str {
        "Katch-McArdle"
    }
    fn info(&self) -> &'static str {
        "Best for lean lifters (needs body-fat %)"
    }
    fn bmr(&self, p: &UserProfile) -> f32 {
        match p.lean_mass_kg() {
            Some(lbm) => 370.0 + 21.6 * lbm,
            None => MifflinStJeor.bmr(p),
        }
    }
}

/// Selectable id so the UI can store a plain `Copy` value and ask for the strategy object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BmrFormula {
    Mifflin,
    Harris,
    Katch,
}

impl BmrFormula {
    pub const ALL: [BmrFormula; 3] = [BmrFormula::Mifflin, BmrFormula::Harris, BmrFormula::Katch];

    pub fn strategy(self) -> Box<dyn BmrStrategy> {
        match self {
            BmrFormula::Mifflin => Box::new(MifflinStJeor),
            BmrFormula::Harris => Box::new(HarrisBenedict),
            BmrFormula::Katch => Box::new(KatchMcArdle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::profile::UserProfile;

    fn guy() -> UserProfile {
        UserProfile::builder().sex(Sex::Male).age(30).weight_kg(80.0).height_cm(180.0).build().unwrap()
    }

    #[test]
    fn mifflin_matches_reference() {
        // 10*80 + 6.25*180 - 5*30 + 5 = 1780
        assert!((MifflinStJeor.bmr(&guy()) - 1780.0).abs() < 0.5);
    }

    #[test]
    fn katch_falls_back_without_bodyfat() {
        assert_eq!(KatchMcArdle.bmr(&guy()), MifflinStJeor.bmr(&guy()));
    }
}
