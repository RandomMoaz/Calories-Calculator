use crate::domain::food::{Food, FoodCategory, FoodDb, Macros};

use super::namegen::NameGenerator;
use super::rng::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diet {
    Any,
    Vegetarian,
}

#[derive(Clone, Debug)]
pub struct PlannerConfig {
    pub targets: Macros,
    pub meals_per_day: usize,
    pub diet: Diet,
    pub population: usize,
    pub generations: usize,
    pub mutation_rate: f32,
}

impl PlannerConfig {
    pub fn new(targets: Macros) -> Self {
        Self { targets, meals_per_day: 4, diet: Diet::Any, population: 160, generations: 300, mutation_rate: 0.12 }
    }
}

#[derive(Clone, Debug)]
pub struct PlannedItem {
    pub food_id: usize,
    pub servings: f32,
}

#[derive(Clone, Debug)]
pub struct PlannedMeal {
    pub name: &'static str,
    pub items: Vec<PlannedItem>,
    pub macros: Macros,
}

#[derive(Clone, Debug)]
pub struct MealPlan {
    pub codename: String,
    pub meals: Vec<PlannedMeal>,
    pub totals: Macros,
    /// 0–100: how close the totals are to the targets.
    pub accuracy: f32,
    /// Best error per generation — drawn as the "training curve".
    pub history: Vec<f32>,
}

// ------------------------------------------------------------------ templates

type Slot = &'static [FoodCategory];

use FoodCategory::*;
const P: Slot = &[Protein];
const C: Slot = &[Carb];
const V: Slot = &[Veggie];
const F: Slot = &[Fruit];
const FAT: Slot = &[Fat];
const PD: Slot = &[Protein, Dairy];
const SNACK: Slot = &[Fruit, Fat];

fn templates(meals: usize) -> Vec<(&'static str, Vec<Slot>)> {
    let breakfast = ("Breakfast", vec![PD, C, F]);
    let lunch = ("Lunch", vec![P, C, V]);
    let dinner = ("Dinner", vec![P, C, V, FAT]);
    let snack = ("Snack", vec![PD, SNACK]);
    let pre = ("Pre-Workout", vec![C, F]);
    let post = ("Post-Workout", vec![P, C]);
    match meals {
        0..=3 => vec![breakfast, lunch, dinner],
        4 => vec![breakfast, lunch, post, dinner],
        5 => vec![breakfast, snack, lunch, post, dinner],
        _ => vec![breakfast, snack, lunch, pre, post, dinner],
    }
}

fn serving_range(cat: FoodCategory) -> (f32, f32) {
    match cat {
        Protein => (0.5, 2.5),
        Carb => (0.5, 2.5),
        Veggie => (0.5, 2.0),
        Fruit => (0.5, 1.5),
        Fat => (0.25, 1.5),
        Dairy => (0.5, 2.0),
    }
}

// ------------------------------------------------------------------ genome

#[derive(Clone, Copy)]
struct Gene {
    food_id: usize,
    servings: f32,
}

#[derive(Clone)]
struct Genome {
    genes: Vec<Gene>,
    error: f32,
}

struct Problem<'a> {
    cfg: &'a PlannerConfig,
    db: &'static FoodDb,
    /// Pool of food ids allowed for each gene position.
    pools: Vec<Vec<usize>>,
    /// (meal name, gene range) for decoding.
    layout: Vec<(&'static str, std::ops::Range<usize>)>,
}

impl<'a> Problem<'a> {
    fn new(cfg: &'a PlannerConfig) -> Self {
        let db = FoodDb::get();
        let allowed = |f: &Food| cfg.diet == Diet::Any || f.vegetarian;
        let mut pools = Vec::new();
        let mut layout = Vec::new();
        for (name, slots) in templates(cfg.meals_per_day) {
            let start = pools.len();
            for slot in slots {
                let pool: Vec<usize> =
                    db.all().iter().filter(|f| slot.contains(&f.category) && allowed(f)).map(|f| f.id).collect();
                pools.push(pool);
            }
            layout.push((name, start..pools.len()));
        }
        Problem { cfg, db, pools, layout }
    }

    fn random_servings(&self, food_id: usize, rng: &mut Rng) -> f32 {
        let (lo, hi) = serving_range(self.db.by_id(food_id).category);
        let steps = ((hi - lo) / 0.25) as usize + 1;
        lo + rng.below(steps) as f32 * 0.25
    }

    fn random_gene(&self, pos: usize, rng: &mut Rng) -> Gene {
        let food_id = *rng.pick(&self.pools[pos]);
        Gene { food_id, servings: self.random_servings(food_id, rng) }
    }

    fn random_genome(&self, rng: &mut Rng) -> Genome {
        let genes = (0..self.pools.len()).map(|i| self.random_gene(i, rng)).collect();
        self.evaluate(Genome { genes, error: 0.0 })
    }

    fn totals(&self, genes: &[Gene]) -> Macros {
        let mut m = Macros::default();
        for g in genes {
            m.add_food(self.db.by_id(g.food_id), g.servings);
        }
        m
    }

    /// Weighted relative error. Calories and protein matter most for a lifter.
    fn evaluate(&self, mut g: Genome) -> Genome {
        let t = &self.cfg.targets;
        let m = self.totals(&g.genes);
        let rel = |v: f32, target: f32| if target > 0.0 { (v - target).abs() / target } else { 0.0 };
        let mut err = 3.0 * rel(m.kcal, t.kcal) + 2.0 * rel(m.protein, t.protein) + rel(m.carbs, t.carbs) + rel(m.fat, t.fat);

        // Variety: penalise the same food appearing 3+ times in a day.
        let mut counts = std::collections::HashMap::new();
        for gene in &g.genes {
            *counts.entry(gene.food_id).or_insert(0u32) += 1;
        }
        err += counts.values().filter(|&&c| c > 2).map(|&c| (c - 2) as f32 * 0.08).sum::<f32>();

        g.error = err;
        g
    }

    fn tournament<'p>(&self, pop: &'p [Genome], rng: &mut Rng) -> &'p Genome {
        let mut best = &pop[rng.below(pop.len())];
        for _ in 0..2 {
            let c = &pop[rng.below(pop.len())];
            if c.error < best.error {
                best = c;
            }
        }
        best
    }

    fn crossover(&self, a: &Genome, b: &Genome, rng: &mut Rng) -> Genome {
        let genes = a.genes.iter().zip(&b.genes).map(|(x, y)| if rng.chance(0.5) { *x } else { *y }).collect();
        Genome { genes, error: 0.0 }
    }

    fn mutate(&self, g: &mut Genome, rng: &mut Rng) {
        for (i, gene) in g.genes.iter_mut().enumerate() {
            if !rng.chance(self.cfg.mutation_rate) {
                continue;
            }
            if rng.chance(0.35) {
                *gene = self.random_gene(i, rng); // swap the food
            } else {
                let (lo, hi) = serving_range(self.db.by_id(gene.food_id).category);
                let delta = if rng.chance(0.5) { 0.25 } else { -0.25 };
                gene.servings = (gene.servings + delta).clamp(lo, hi); // nudge portion
            }
        }
    }

    fn decode(&self, g: &Genome) -> Vec<PlannedMeal> {
        self.layout
            .iter()
            .map(|(name, range)| {
                let genes = &g.genes[range.clone()];
                PlannedMeal {
                    name,
                    items: genes.iter().map(|x| PlannedItem { food_id: x.food_id, servings: x.servings }).collect(),
                    macros: self.totals(genes),
                }
            })
            .collect()
    }
}

pub fn accuracy(totals: &Macros, targets: &Macros) -> f32 {
    let pct = |v: f32, t: f32| if t > 0.0 { ((v - t).abs() / t).min(1.0) } else { 0.0 };
    let mean = (pct(totals.kcal, targets.kcal)
        + pct(totals.protein, targets.protein)
        + pct(totals.carbs, targets.carbs)
        + pct(totals.fat, targets.fat))
        / 4.0;
    (100.0 * (1.0 - mean)).clamp(0.0, 100.0)
}

/// Evolve a meal plan. Deterministic for a given `seed`.
pub fn generate(cfg: &PlannerConfig, seed: u64) -> MealPlan {
    let mut rng = Rng::new(seed);
    let problem = Problem::new(cfg);
    let elite = 4.min(cfg.population);

    let mut pop: Vec<Genome> = (0..cfg.population).map(|_| problem.random_genome(&mut rng)).collect();
    let mut history = Vec::with_capacity(cfg.generations);

    for _ in 0..cfg.generations {
        pop.sort_by(|a, b| a.error.total_cmp(&b.error));
        history.push(pop[0].error);

        let mut next: Vec<Genome> = pop[..elite].to_vec();
        while next.len() < cfg.population {
            let a = problem.tournament(&pop, &mut rng);
            let b = problem.tournament(&pop, &mut rng);
            let mut child = problem.crossover(a, b, &mut rng);
            problem.mutate(&mut child, &mut rng);
            next.push(problem.evaluate(child));
        }
        pop = next;
    }
    pop.sort_by(|a, b| a.error.total_cmp(&b.error));
    let best = &pop[0];

    let meals = problem.decode(best);
    let totals = problem.totals(&best.genes);
    MealPlan {
        codename: NameGenerator::train().generate(&mut rng),
        accuracy: accuracy(&totals, &cfg.targets),
        meals,
        totals,
        history,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evolves_close_to_target() {
        let targets = Macros { kcal: 2600.0, protein: 170.0, carbs: 300.0, fat: 75.0 };
        let plan = generate(&PlannerConfig::new(targets), 1234);
        assert!(plan.accuracy > 85.0, "accuracy was {}", plan.accuracy);
        assert!((plan.totals.kcal - 2600.0).abs() < 260.0);
        // the training curve must never get worse (elitism)
        assert!(plan.history.windows(2).all(|w| w[1] <= w[0] + 1e-6));
    }

    #[test]
    fn vegetarian_plan_has_no_meat() {
        let targets = Macros { kcal: 2200.0, protein: 140.0, carbs: 250.0, fat: 65.0 };
        let mut cfg = PlannerConfig::new(targets);
        cfg.diet = Diet::Vegetarian;
        let plan = generate(&cfg, 99);
        let db = FoodDb::get();
        assert!(plan.meals.iter().flat_map(|m| &m.items).all(|i| db.by_id(i.food_id).vegetarian));
    }
}
