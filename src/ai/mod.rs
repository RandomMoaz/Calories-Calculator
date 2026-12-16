//! The "small AI" — runs fully offline, no API keys, no ML crates.
//!
//! - `meal_planner`: **Genetic algorithm** that evolves a full-day meal plan
//!   to hit your calorie + macro targets.
//! - `namegen`: **Order-2 Markov chain** trained on gym slang that invents a
//!   codename for each plan.
//! - `coach`: **Rule-based expert system** that reads your profile and log
//!   and gives prioritised tips.
//! - `rng`: tiny xorshift PRNG so there are no extra dependencies.

pub mod coach;
pub mod meal_planner;
pub mod namegen;
pub mod rng;
