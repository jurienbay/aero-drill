use super::Scenario;
use rand::RngExt;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct CloudBank {
    clouds: Vec<CloudEntry>,
}

#[derive(Deserialize)]
struct CloudEntry {
    code: i32,
    name: String,
    level: String,
    composition: String,
    clue: String,
    icing: String,
    turbulence: String,
    hazard: String,
    art: Vec<String>,
}

static CLOUD_TYPES: LazyLock<Vec<CloudEntry>> = LazyLock::new(|| {
    let raw = include_str!("../../data/cloud_types.toml");
    let bank: CloudBank = toml::from_str(raw)
        .unwrap_or_else(|e| panic!("Invalid data/cloud_types.toml: {e}"));
    bank.clouds
});

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    let idx = rng.random_range(0..CLOUD_TYPES.len());
    let cloud = &CLOUD_TYPES[idx];

    Scenario {
        prompt_lines: vec![
            format!("Base Level  : {}", cloud.level),
            format!("Composition : {}", cloud.composition),
            format!("Visual Clue : {}", cloud.clue),
            "1:Ci 2:Cs 3:As 4:Ac 5:Cu 6:Sc 7:St 8:Cb".to_string(),
        ],
        instrument_title: " Cloud Identification ",
        instrument_art: cloud.art.clone(),
        question: "Identify Cloud Type [1-8]:".into(),
        answer: cloud.code,
        tolerance: 0,
        explanation: format!(
            "[{}] {} | ICING: {} | TURB: {} | {}",
            cloud.code, cloud.name, cloud.icing, cloud.turbulence, cloud.hazard
        ),
    }
}
