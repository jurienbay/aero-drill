use super::Scenario;
use crate::instruments;
use rand::RngExt;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct AirLawBank {
    rules: Vec<AirLawRule>,
}

#[derive(Deserialize)]
struct AirLawRule {
    category: String,
    authority: String,
    clue_1: String,
    clue_2: String,
    tag: String,
    question: String,
    answer: i32,
    explanation: String,
}

static AIR_LAW_RULES: LazyLock<Vec<AirLawRule>> = LazyLock::new(|| {
    let raw = include_str!("../../data/air_law.toml");
    let bank: AirLawBank = toml::from_str(raw)
        .unwrap_or_else(|e| panic!("Invalid data/air_law.toml: {e}"));
    bank.rules
});

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    let idx = rng.random_range(0..AIR_LAW_RULES.len());
    let rule = &AIR_LAW_RULES[idx];

    Scenario {
        prompt_lines: vec![
            format!("Subject     : {}", rule.category),
            format!("Authority   : {}", rule.authority),
            rule.clue_1.clone(),
            rule.clue_2.clone(),
        ],
        instrument_title: " CASA Part 91 / AIP ",
        instrument_art: instruments::render_air_law_card(&rule.authority, &rule.tag),
        question: rule.question.clone(),
        answer: rule.answer,
        tolerance: 0,
        explanation: rule.explanation.clone(),
    }
}
