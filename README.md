# 🏋 IRON FUEL — Gym Calorie Calculator (Rust)

A desktop calorie and macro calculator with a dark gym look, built in **Rust + egui**.
It is organised around classic **design patterns** and includes a **small offline AI**
that generates full-day meal plans.


![Dashboard](screenshots/dashboard.png)

## Features

- **Calculator**: BMR with 3 formulas, TDEE from activity level, and goal-based calories and macros (Cut / Maintain / Lean Bulk / Mass Gain)
- **Dashboard**: neon calorie ring, macro "barbell" bars, live AI-coach tips
- **Food log**: 32 gym foods, search, servings, meals, **undo / redo** (Ctrl+Z / Ctrl+Y)
- **AI Meal Generator**: a genetic algorithm evolves a meal plan to hit your macros (usually 97–100 % accurate in about 40 ms), shows its training curve, and logs the plan in one click
- **Toasts** for milestones ("PROTEIN GOAL SMASHED!", over budget)

![AI Meal Generator](screenshots/ai_meal_gen.png)

## Design patterns

| Pattern | File | What it does here |
|---|---|---|
| **Builder** | `src/domain/profile.rs` | `UserProfile::builder()...build()` validates every field, so a bad profile can't exist |
| **Strategy** | `src/domain/bmr.rs` | `BmrStrategy` trait: Mifflin-St Jeor, Harris-Benedict, Katch-McArdle, swapped at runtime |
| **Factory Method** | `src/domain/goals.rs` | `GoalFactory::create(GoalKind)` returns a `Box<dyn Goal>` with its own calorie and macro rules |
| **Singleton** (+ Repository) | `src/domain/food.rs` | `FoodDb::get()`, built lazily once with `OnceLock` |
| **Command** (+ Composite) | `src/domain/log.rs` | `AddEntry`, `RemoveEntry`, `ClearLog`, `MacroCommand`, plus `CommandHistory` for undo/redo |
| **Observer** | `src/domain/events.rs` | `EventBus` publishes `AppEvent`s; `ToastObserver` and `MilestoneObserver` react |
| **Facade** | `src/domain/calculator.rs` | `CalorieCalculator::calculate()` hides Strategy + Factory behind one call |
| **State** | `src/ui/app.rs` | the `Screen` enum drives which screen renders |

## The small AI (`src/ai/`)

No API keys, no ML crates, everything runs locally:

- **`meal_planner.rs`: genetic algorithm.** A chromosome is one full day. Each meal has slots (protein · carb · veg …), and each gene is a food plus a portion. Selection is tournament-based, crossover is uniform, mutation swaps a food or changes a portion by ¼ serving, and the 4 best plans always survive (elitism). Fitness is the weighted % error on calories ×3, protein ×2, carbs, fat, plus a variety penalty.
- **`namegen.rs`: order-2 Markov chain** trained on gym slang. It invents a codename for each plan ("Titanamonst", "Macroteine" …).
- **`coach.rs`: rule-based expert system.** It fires rules over your profile and log and returns tips sorted by priority.

## Run it

Install Rust from <https://rustup.rs>, then:

```bash
cd iron_fuel
cargo run --release      # first build takes a few minutes
cargo test               # 10 unit tests (patterns + AI)
```

Windows and macOS need nothing extra. On Linux you may need the usual GUI libs
(`libxkbcommon`, `libGL`, and X11 or Wayland), which most desktops already have.

## Project layout

```
src/
├── main.rs              window setup
├── domain/              business logic (one pattern per file)
├── ai/                  genetic algorithm, Markov names, expert-system coach, PRNG
└── ui/
    ├── app.rs           app state, navigation, event wiring, toasts
    ├── theme.rs         gym palette: black steel + neon lime
    ├── widgets.rs       custom-painted ring, bars, sparkline, cards
    └── screens/         dashboard, calculator, food_log, ai_gen
```

## Ideas to extend

- Save the profile and log between sessions (`serde` + eframe's `persistence` feature)
- Add a `Recomp` goal (one struct plus one factory arm)
- A weekly planner: run the GA 7 times and penalise repeats across days
- Workout calorie burn using MET values as another Strategy
