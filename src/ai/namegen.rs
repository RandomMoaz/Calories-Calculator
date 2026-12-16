//! Order-2 character Markov chain.
//!
//! "Trained" at start-up on a list of gym / nutrition words. Each plan gets a
//! freshly invented codename such as "Proteinator" or "Anabeast".

use std::collections::HashMap;

use super::rng::Rng;

const CORPUS: &[&str] = &[
    "protein", "anabolic", "hypertrophy", "beast", "titan", "iron", "shred", "gains", "creatine",
    "deadlift", "squat", "bench", "pump", "spartan", "gladiator", "thunder", "power", "muscle",
    "carbon", "stamina", "warrior", "atlas", "hercules", "vigor", "barbell", "kettlebell",
    "phantom", "monster", "machine", "dynamo", "colossus", "juggernaut", "olympia", "macro",
    "fuel", "torque", "magnum", "brutal", "savage", "legend",
];

const START: char = '^';
const END: char = '$';

pub struct NameGenerator {
    table: HashMap<(char, char), Vec<char>>,
}

impl NameGenerator {
    pub fn train() -> Self {
        let mut table: HashMap<(char, char), Vec<char>> = HashMap::new();
        for word in CORPUS {
            let chars: Vec<char> = [START, START].into_iter().chain(word.chars()).chain([END]).collect();
            for w in chars.windows(3) {
                table.entry((w[0], w[1])).or_default().push(w[2]);
            }
        }
        NameGenerator { table }
    }

    pub fn generate(&self, rng: &mut Rng) -> String {
        for _ in 0..40 {
            let mut out = String::new();
            let (mut a, mut b) = (START, START);
            let mut finished = false;
            while out.len() < 12 {
                let Some(next) = self.table.get(&(a, b)) else { break };
                let c = *rng.pick(next);
                if c == END {
                    finished = true;
                    break;
                }
                out.push(c);
                a = b;
                b = c;
            }
            // Reject words that are too short, too long or just copied from the corpus.
            if finished && (5..=11).contains(&out.len()) && !CORPUS.contains(&out.as_str()) {
                let mut cs = out.chars();
                return cs.next().map(|f| f.to_uppercase().collect::<String>() + cs.as_str()).unwrap_or(out);
            }
        }
        "Ironclad".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_reasonable_names() {
        let g = NameGenerator::train();
        let mut rng = Rng::new(7);
        for _ in 0..20 {
            let n = g.generate(&mut rng);
            assert!(n.len() >= 5 && n.len() <= 12, "{n}");
        }
    }
}
