use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    // Cruise altitude between 6,000 ft and 14,000 ft (in 1,000 ft steps)
    let cruise_alt = rng.random_range(6..=14) * 1000;
    // Target circuit/pattern altitude (1,000 to 3,000 ft)
    let target_alt = rng.random_range(1..=3) * 1000;
    let alt_to_lose = cruise_alt - target_alt;
    let ground_speed = rng.random_range(10..=18) * 10; // 100 to 180 kt

    // 3:1 Rule: (Altitude to lose / 1000) * 3
    let tod_nm = (alt_to_lose / 1000) * 3;
    // Standard 5x GS rule of thumb for 3-degree glidepath ROD
    let req_rod = ground_speed * 5;

    Scenario {
        prompt_lines: vec![
            format!("Cruise Alt     : {} ft", cruise_alt),
            format!("Target Alt     : {} ft", target_alt),
            format!("Ground Speed   : {} kt", ground_speed),
            format!("Descent Profile: 3° Standard"),
        ],
        instrument_title: " VNAV Descent Profile ",
        instrument_art: instruments::render_vnav_profile(cruise_alt, target_alt),
        question: "Calculate Top of Descent (TOD) distance (NM):".into(),
        answer: tod_nm,
        tolerance: 1,
        explanation: format!(
            "Lose {} ft → ({} / 1000) × 3 = {} NM (Target ROD: ~{} fpm)",
            alt_to_lose, alt_to_lose, tod_nm, req_rod
        ),
    }
}
