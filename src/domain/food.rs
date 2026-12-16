//! SINGLETON PATTERN (+ Repository)
//!
//! The food database is built once, lazily, and shared everywhere through
//! `FoodDb::get()`. `std::sync::OnceLock` makes it thread-safe with no
//! external crates. Callers only see a read-only repository API.

use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FoodCategory {
    Protein,
    Carb,
    Fat,
    Veggie,
    Fruit,
    Dairy,
}

impl FoodCategory {
    pub fn icon(self) -> &'static str {
        match self {
            FoodCategory::Protein => "🍗",
            FoodCategory::Carb => "🍚",
            FoodCategory::Fat => "🥑",
            FoodCategory::Veggie => "🥦",
            FoodCategory::Fruit => "🍌",
            FoodCategory::Dairy => "🥛",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Food {
    pub id: usize,
    pub name: &'static str,
    pub category: FoodCategory,
    /// Grams in one serving.
    pub serving_g: f32,
    pub kcal: f32,
    pub protein: f32,
    pub carbs: f32,
    pub fat: f32,
    pub vegetarian: bool,
}

/// Macro totals, reused by the log, calculator and AI.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Macros {
    pub kcal: f32,
    pub protein: f32,
    pub carbs: f32,
    pub fat: f32,
}

impl Macros {
    pub fn add_food(&mut self, f: &Food, servings: f32) {
        self.kcal += f.kcal * servings;
        self.protein += f.protein * servings;
        self.carbs += f.carbs * servings;
        self.fat += f.fat * servings;
    }
}

/// name, category, serving g, kcal, protein, carbs, fat, vegetarian
type FoodRow = (&'static str, FoodCategory, f32, f32, f32, f32, f32, bool);

pub struct FoodDb {
    foods: Vec<Food>,
}

static FOOD_DB: OnceLock<FoodDb> = OnceLock::new();

impl FoodDb {
    pub fn get() -> &'static FoodDb {
        FOOD_DB.get_or_init(FoodDb::seed)
    }

    pub fn all(&self) -> &[Food] {
        &self.foods
    }

    pub fn by_id(&self, id: usize) -> &Food {
        &self.foods[id]
    }

    pub fn search(&self, query: &str) -> impl Iterator<Item = &Food> {
        let q = query.trim().to_lowercase();
        self.foods.iter().filter(move |f| q.is_empty() || f.name.to_lowercase().contains(&q))
    }

    fn seed() -> FoodDb {
        use FoodCategory::*;
        // name, category, serving g, kcal, protein, carbs, fat, vegetarian   (values per serving)
        let raw: &[FoodRow] = &[
            ("Chicken breast (grilled)", Protein, 150.0, 248.0, 46.5, 0.0, 5.4, false),
            ("Lean beef 5% (cooked)", Protein, 150.0, 300.0, 39.0, 0.0, 15.0, false),
            ("Salmon fillet", Protein, 150.0, 312.0, 33.0, 0.0, 19.5, false),
            ("Tuna (canned in water)", Protein, 120.0, 139.0, 31.0, 0.0, 1.2, false),
            ("Turkey breast", Protein, 150.0, 203.0, 45.0, 0.0, 2.0, false),
            ("Whole eggs (3)", Protein, 150.0, 215.0, 19.0, 1.1, 14.3, true),
            ("Egg whites", Protein, 200.0, 104.0, 22.0, 1.5, 0.4, true),
            ("Whey protein scoop", Protein, 30.0, 120.0, 24.0, 3.0, 1.5, true),
            ("Tofu (firm)", Protein, 150.0, 216.0, 24.0, 4.5, 13.0, true),
            ("Lentils (cooked)", Protein, 200.0, 232.0, 18.0, 40.0, 0.8, true),
            ("Greek yogurt 0%", Dairy, 200.0, 118.0, 20.4, 7.2, 0.8, true),
            ("Cottage cheese", Dairy, 150.0, 147.0, 16.5, 5.1, 6.5, true),
            ("Milk (semi-skimmed)", Dairy, 250.0, 125.0, 8.5, 12.0, 4.5, true),
            ("White rice (cooked)", Carb, 200.0, 260.0, 5.4, 57.0, 0.6, true),
            ("Brown rice (cooked)", Carb, 200.0, 246.0, 5.4, 51.0, 2.0, true),
            ("Oats", Carb, 60.0, 233.0, 8.0, 40.0, 4.2, true),
            ("Sweet potato (baked)", Carb, 200.0, 180.0, 4.0, 41.0, 0.2, true),
            ("Whole-wheat pasta (cooked)", Carb, 200.0, 296.0, 12.0, 60.0, 1.8, true),
            ("Wholegrain bread (2 slices)", Carb, 80.0, 198.0, 9.6, 34.0, 2.6, true),
            ("Potatoes (boiled)", Carb, 250.0, 218.0, 4.8, 50.0, 0.3, true),
            ("Quinoa (cooked)", Carb, 185.0, 222.0, 8.1, 39.0, 3.6, true),
            ("Broccoli", Veggie, 150.0, 51.0, 4.2, 10.0, 0.6, true),
            ("Spinach", Veggie, 100.0, 23.0, 2.9, 3.6, 0.4, true),
            ("Mixed salad", Veggie, 150.0, 30.0, 2.0, 5.0, 0.3, true),
            ("Green beans", Veggie, 150.0, 47.0, 2.7, 10.5, 0.3, true),
            ("Banana", Fruit, 120.0, 107.0, 1.3, 27.0, 0.4, true),
            ("Apple", Fruit, 180.0, 94.0, 0.5, 25.0, 0.3, true),
            ("Mixed berries", Fruit, 150.0, 75.0, 1.1, 18.0, 0.5, true),
            ("Avocado (half)", Fat, 100.0, 160.0, 2.0, 8.5, 14.7, true),
            ("Peanut butter", Fat, 32.0, 188.0, 8.0, 6.0, 16.0, true),
            ("Almonds", Fat, 30.0, 174.0, 6.4, 6.5, 15.0, true),
            ("Olive oil (1 tbsp)", Fat, 14.0, 124.0, 0.0, 0.0, 14.0, true),
        ];
        let foods = raw
            .iter()
            .enumerate()
            .map(|(id, &(name, category, serving_g, kcal, protein, carbs, fat, vegetarian))| Food {
                id,
                name,
                category,
                serving_g,
                kcal,
                protein,
                carbs,
                fat,
                vegetarian,
            })
            .collect();
        FoodDb { foods }
    }
}
