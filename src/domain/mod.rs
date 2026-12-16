//! Business logic. Each file is built around one design pattern:
//!
//! | File            | Pattern                      | Why                                              |
//! |-----------------|------------------------------|--------------------------------------------------|
//! | `profile.rs`    | **Builder**                  | Validated construction of a `UserProfile`        |
//! | `bmr.rs`        | **Strategy**                 | Swap BMR formulas at runtime                     |
//! | `goals.rs`      | **Factory Method**           | Create Cut / Maintain / Bulk goal objects        |
//! | `food.rs`       | **Singleton** + Repository   | One shared, lazily-built food database           |
//! | `log.rs`        | **Command** (undo / redo)    | Every food-log change is a reversible object     |
//! | `events.rs`     | **Observer**                 | Decoupled reactions (toasts, streaks) to events  |
//! | `calculator.rs` | **Facade**                   | One simple entry point over all of the above     |

pub mod bmr;
pub mod calculator;
pub mod events;
pub mod food;
pub mod goals;
pub mod log;
pub mod profile;
