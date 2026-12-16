use crate::domain::calculator::Targets;
use crate::domain::food::Macros;
use crate::domain::profile::UserProfile;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Priority {
    High = 0,
    Medium = 1,
    Low = 2,
}

#[derive(Clone, Debug)]
pub struct Tip {
    pub priority: Priority,
    pub title: &'static str,
    pub body: String,
}

pub struct CoachContext<'a> {
    pub profile: &'a UserProfile,
    pub targets: &'a Targets,
    pub eaten: Macros,
}

impl CoachContext<'_> {
    fn remaining(&self) -> Macros {
        let t = self.targets.daily;
        Macros {
            kcal: t.kcal - self.eaten.kcal,
            protein: t.protein - self.eaten.protein,
            carbs: t.carbs - self.eaten.carbs,
            fat: t.fat - self.eaten.fat,
        }
    }
}

struct Rule {
    priority: Priority,
    title: &'static str,
    when: fn(&CoachContext) -> bool,
    say: fn(&CoachContext) -> String,
}

fn rules() -> Vec<Rule> {
    vec![
        Rule {
            priority: Priority::High,
            title: "Over budget",
            when: |c| c.eaten.kcal > c.targets.daily.kcal * 1.05,
            say: |c| {
                format!(
                    "You're {:.0} kcal over. Add a 30-min incline walk or trim carbs at your next meal.",
                    -c.remaining().kcal
                )
            },
        },
        Rule {
            priority: Priority::High,
            title: "Protein gap",
            when: |c| c.eaten.kcal > c.targets.daily.kcal * 0.6 && c.remaining().protein > 40.0,
            say: |c| {
                format!(
                    "{:.0} g protein still missing with most calories used. Go lean: egg whites, tuna, whey or Greek yogurt.",
                    c.remaining().protein
                )
            },
        },
        Rule {
            priority: Priority::Medium,
            title: "Fuel up",
            when: |c| c.eaten.kcal < 1.0,
            say: |c| {
                format!(
                    "Nothing logged yet. Today's mission: {:.0} kcal and {:.0} g protein. Try the AI Meal Gen tab.",
                    c.targets.daily.kcal, c.targets.daily.protein
                )
            },
        },
        Rule {
            priority: Priority::Medium,
            title: "Remaining today",
            when: |c| c.eaten.kcal >= 1.0 && c.remaining().kcal > 150.0,
            say: |c| {
                let r = c.remaining();
                format!(
                    "{:.0} kcal left → about {:.0} g P · {:.0} g C · {:.0} g F.",
                    r.kcal,
                    r.protein.max(0.0),
                    r.carbs.max(0.0),
                    r.fat.max(0.0)
                )
            },
        },
        Rule {
            priority: Priority::Medium,
            title: "Hydration",
            when: |_| true,
            say: |c| {
                let litres = c.profile.weight_kg * 0.035 + 0.5;
                format!("Aim for ~{litres:.1} L of water today (body weight × 35 ml + 0.5 L for training).")
            },
        },
        Rule {
            priority: Priority::Medium,
            title: "Aggressive cut",
            when: |c| c.targets.daily.kcal < c.targets.tdee * 0.78,
            say: |_| "Deficit is steep. Keep lifting heavy and get 7–9 h sleep to protect muscle.".into(),
        },
        Rule {
            priority: Priority::Low,
            title: "Body-fat unknown",
            when: |c| c.profile.body_fat_pct.is_none(),
            say: |_| "Add your body-fat % to unlock the Katch-McArdle formula — more accurate for lifters.".into(),
        },
        Rule {
            priority: Priority::Low,
            title: "Creatine",
            when: |c| c.targets.goal_label.contains("BULK") || c.targets.goal_label.contains("MASS"),
            say: |_| "Building? 3–5 g creatine monohydrate daily is the most researched strength supplement.".into(),
        },
        Rule {
            priority: Priority::Low,
            title: "Protein timing",
            when: |c| c.targets.daily.protein > 120.0,
            say: |c| {
                format!(
                    "Split protein into 4 hits of ~{:.0} g — better muscle protein synthesis than 1–2 big meals.",
                    c.targets.daily.protein / 4.0
                )
            },
        },
        Rule {
            priority: Priority::Low,
            title: "BMI is not body-fat",
            when: |c| c.profile.bmi() > 25.0 && c.profile.activity as u8 >= 3,
            say: |c| {
                format!(
                    "BMI {:.1} flags 'overweight', but muscle weighs a lot. Track waist and strength, not just the scale.",
                    c.profile.bmi()
                )
            },
        },
    ]
}

pub fn advise(ctx: &CoachContext) -> Vec<Tip> {
    let mut tips: Vec<Tip> = rules()
        .into_iter()
        .filter(|r| (r.when)(ctx))
        .map(|r| Tip { priority: r.priority, title: r.title, body: (r.say)(ctx) })
        .collect();
    tips.sort_by_key(|t| t.priority);
    tips
}
