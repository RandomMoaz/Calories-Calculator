//! COMMAND PATTERN
//!
//! Every change to the daily food log is an object implementing `Command`
//! with `execute` and `undo`. `CommandHistory` keeps undo / redo stacks, so
//! Ctrl+Z / Ctrl+Y work for free, and batches (an entire AI meal plan) can be
//! undone in one step with `MacroCommand` (the Composite variant of Command).

use super::food::{FoodDb, Macros};

#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    pub food_id: usize,
    pub servings: f32,
    pub meal: String,
}

impl LogEntry {
    pub fn macros(&self) -> Macros {
        let mut m = Macros::default();
        m.add_food(FoodDb::get().by_id(self.food_id), self.servings);
        m
    }
}

#[derive(Default, Clone, Debug)]
pub struct FoodLog {
    entries: Vec<LogEntry>,
}

impl FoodLog {
    pub fn entries(&self) -> &[LogEntry] {
        &self.entries
    }

    pub fn totals(&self) -> Macros {
        let db = FoodDb::get();
        let mut m = Macros::default();
        for e in &self.entries {
            m.add_food(db.by_id(e.food_id), e.servings);
        }
        m
    }
}

pub trait Command {
    fn execute(&mut self, log: &mut FoodLog);
    fn undo(&mut self, log: &mut FoodLog);
    fn describe(&self) -> String;
}

pub struct AddEntry {
    entry: LogEntry,
}

impl AddEntry {
    pub fn new(entry: LogEntry) -> Self {
        Self { entry }
    }
}

impl Command for AddEntry {
    fn execute(&mut self, log: &mut FoodLog) {
        log.entries.push(self.entry.clone());
    }
    fn undo(&mut self, log: &mut FoodLog) {
        if let Some(pos) = log.entries.iter().rposition(|e| e == &self.entry) {
            log.entries.remove(pos);
        }
    }
    fn describe(&self) -> String {
        format!("Added {}", FoodDb::get().by_id(self.entry.food_id).name)
    }
}

pub struct RemoveEntry {
    index: usize,
    removed: Option<LogEntry>,
}

impl RemoveEntry {
    pub fn new(index: usize) -> Self {
        Self { index, removed: None }
    }
}

impl Command for RemoveEntry {
    fn execute(&mut self, log: &mut FoodLog) {
        if self.index < log.entries.len() {
            self.removed = Some(log.entries.remove(self.index));
        }
    }
    fn undo(&mut self, log: &mut FoodLog) {
        if let Some(e) = self.removed.take() {
            log.entries.insert(self.index.min(log.entries.len()), e);
        }
    }
    fn describe(&self) -> String {
        "Removed entry".into()
    }
}

pub struct ClearLog {
    backup: Vec<LogEntry>,
}

impl ClearLog {
    pub fn new() -> Self {
        Self { backup: Vec::new() }
    }
}

impl Command for ClearLog {
    fn execute(&mut self, log: &mut FoodLog) {
        self.backup = std::mem::take(&mut log.entries);
    }
    fn undo(&mut self, log: &mut FoodLog) {
        log.entries = std::mem::take(&mut self.backup);
    }
    fn describe(&self) -> String {
        "Cleared log".into()
    }
}

/// Composite command: runs many commands as one undoable step.
pub struct MacroCommand {
    label: String,
    children: Vec<Box<dyn Command>>,
}

impl MacroCommand {
    pub fn new(label: impl Into<String>, children: Vec<Box<dyn Command>>) -> Self {
        Self { label: label.into(), children }
    }
}

impl Command for MacroCommand {
    fn execute(&mut self, log: &mut FoodLog) {
        for c in &mut self.children {
            c.execute(log);
        }
    }
    fn undo(&mut self, log: &mut FoodLog) {
        for c in self.children.iter_mut().rev() {
            c.undo(log);
        }
    }
    fn describe(&self) -> String {
        self.label.clone()
    }
}

#[derive(Default)]
pub struct CommandHistory {
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}

impl CommandHistory {
    pub fn run(&mut self, mut cmd: Box<dyn Command>, log: &mut FoodLog) -> String {
        cmd.execute(log);
        let d = cmd.describe();
        self.undo_stack.push(cmd);
        self.redo_stack.clear();
        d
    }

    pub fn undo(&mut self, log: &mut FoodLog) -> Option<String> {
        let mut cmd = self.undo_stack.pop()?;
        cmd.undo(log);
        let d = cmd.describe();
        self.redo_stack.push(cmd);
        Some(d)
    }

    pub fn redo(&mut self, log: &mut FoodLog) -> Option<String> {
        let mut cmd = self.redo_stack.pop()?;
        cmd.execute(log);
        let d = cmd.describe();
        self.undo_stack.push(cmd);
        Some(d)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: usize) -> LogEntry {
        LogEntry { food_id: id, servings: 1.0, meal: "Lunch".into() }
    }

    #[test]
    fn undo_redo_roundtrip() {
        let mut log = FoodLog::default();
        let mut h = CommandHistory::default();
        h.run(Box::new(AddEntry::new(entry(0))), &mut log);
        h.run(Box::new(AddEntry::new(entry(1))), &mut log);
        h.run(Box::new(RemoveEntry::new(0)), &mut log);
        assert_eq!(log.entries().len(), 1);
        h.undo(&mut log);
        assert_eq!(log.entries()[0].food_id, 0);
        h.undo(&mut log);
        h.undo(&mut log);
        assert!(log.entries().is_empty());
        h.redo(&mut log);
        assert_eq!(log.entries().len(), 1);
    }

    #[test]
    fn macro_command_is_one_step() {
        let mut log = FoodLog::default();
        let mut h = CommandHistory::default();
        let kids: Vec<Box<dyn Command>> = (0..4).map(|i| Box::new(AddEntry::new(entry(i))) as Box<dyn Command>).collect();
        h.run(Box::new(MacroCommand::new("Plan", kids)), &mut log);
        assert_eq!(log.entries().len(), 4);
        h.undo(&mut log);
        assert!(log.entries().is_empty());
    }
}
