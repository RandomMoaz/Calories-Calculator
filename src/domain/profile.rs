//! BUILDER PATTERN
//!
//! `UserProfile` has many fields, some optional (body-fat %), and all need
//! validation. The builder gives a fluent API and a single `build()` that
//! returns `Result`, so an invalid profile can never exist.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sex {
    Male,
    Female,
}

impl fmt::Display for Sex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Sex::Male => "Male",
            Sex::Female => "Female",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityLevel {
    Sedentary,
    Light,
    Moderate,
    Active,
    Athlete,
}

impl ActivityLevel {
    pub const ALL: [ActivityLevel; 5] = [
        ActivityLevel::Sedentary,
        ActivityLevel::Light,
        ActivityLevel::Moderate,
        ActivityLevel::Active,
        ActivityLevel::Athlete,
    ];

    /// TDEE multiplier applied on top of BMR.
    pub fn multiplier(self) -> f32 {
        match self {
            ActivityLevel::Sedentary => 1.2,
            ActivityLevel::Light => 1.375,
            ActivityLevel::Moderate => 1.55,
            ActivityLevel::Active => 1.725,
            ActivityLevel::Athlete => 1.9,
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ActivityLevel::Sedentary => "Desk job, little training",
            ActivityLevel::Light => "Train 1–3 days / week",
            ActivityLevel::Moderate => "Train 3–5 days / week",
            ActivityLevel::Active => "Hard training 6–7 days / week",
            ActivityLevel::Athlete => "2x a day / physical job",
        }
    }
}

impl fmt::Display for ActivityLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ActivityLevel::Sedentary => "Sedentary",
            ActivityLevel::Light => "Light",
            ActivityLevel::Moderate => "Moderate",
            ActivityLevel::Active => "Active",
            ActivityLevel::Athlete => "Athlete",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserProfile {
    pub name: String,
    pub sex: Sex,
    pub age: u32,
    pub weight_kg: f32,
    pub height_cm: f32,
    pub body_fat_pct: Option<f32>,
    pub activity: ActivityLevel,
}

impl UserProfile {
    pub fn builder() -> UserProfileBuilder {
        UserProfileBuilder::default()
    }

    pub fn bmi(&self) -> f32 {
        let m = self.height_cm / 100.0;
        self.weight_kg / (m * m)
    }

    pub fn lean_mass_kg(&self) -> Option<f32> {
        self.body_fat_pct.map(|bf| self.weight_kg * (1.0 - bf / 100.0))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProfileError {
    Missing(&'static str),
    OutOfRange { field: &'static str, min: f32, max: f32 },
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::Missing(field) => write!(f, "{field} is required"),
            ProfileError::OutOfRange { field, min, max } => {
                write!(f, "{field} must be between {min} and {max}")
            }
        }
    }
}

#[derive(Default, Clone)]
pub struct UserProfileBuilder {
    name: Option<String>,
    sex: Option<Sex>,
    age: Option<u32>,
    weight_kg: Option<f32>,
    height_cm: Option<f32>,
    body_fat_pct: Option<f32>,
    activity: Option<ActivityLevel>,
}

impl UserProfileBuilder {
    pub fn name(mut self, v: impl Into<String>) -> Self {
        self.name = Some(v.into());
        self
    }
    pub fn sex(mut self, v: Sex) -> Self {
        self.sex = Some(v);
        self
    }
    pub fn age(mut self, v: u32) -> Self {
        self.age = Some(v);
        self
    }
    pub fn weight_kg(mut self, v: f32) -> Self {
        self.weight_kg = Some(v);
        self
    }
    pub fn height_cm(mut self, v: f32) -> Self {
        self.height_cm = Some(v);
        self
    }
    pub fn body_fat_pct(mut self, v: Option<f32>) -> Self {
        self.body_fat_pct = v;
        self
    }
    pub fn activity(mut self, v: ActivityLevel) -> Self {
        self.activity = Some(v);
        self
    }

    pub fn build(self) -> Result<UserProfile, ProfileError> {
        fn range(field: &'static str, v: f32, min: f32, max: f32) -> Result<f32, ProfileError> {
            if (min..=max).contains(&v) {
                Ok(v)
            } else {
                Err(ProfileError::OutOfRange { field, min, max })
            }
        }

        let age = self.age.ok_or(ProfileError::Missing("Age"))?;
        range("Age", age as f32, 15.0, 90.0)?;
        let weight_kg = range("Weight", self.weight_kg.ok_or(ProfileError::Missing("Weight"))?, 35.0, 250.0)?;
        let height_cm = range("Height", self.height_cm.ok_or(ProfileError::Missing("Height"))?, 130.0, 230.0)?;
        let body_fat_pct = match self.body_fat_pct {
            Some(bf) => Some(range("Body fat", bf, 3.0, 60.0)?),
            None => None,
        };

        Ok(UserProfile {
            name: self.name.filter(|n| !n.trim().is_empty()).unwrap_or_else(|| "Athlete".into()),
            sex: self.sex.ok_or(ProfileError::Missing("Sex"))?,
            age,
            weight_kg,
            height_cm,
            body_fat_pct,
            activity: self.activity.unwrap_or(ActivityLevel::Moderate),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_profile() {
        let p = UserProfile::builder()
            .sex(Sex::Male)
            .age(28)
            .weight_kg(80.0)
            .height_cm(180.0)
            .build()
            .unwrap();
        assert_eq!(p.name, "Athlete");
        assert!((p.bmi() - 24.69).abs() < 0.01);
    }

    #[test]
    fn rejects_out_of_range() {
        let err = UserProfile::builder().sex(Sex::Female).age(28).weight_kg(10.0).height_cm(165.0).build();
        assert!(matches!(err, Err(ProfileError::OutOfRange { field: "Weight", .. })));
    }
}
