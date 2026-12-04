use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // Surface OAT between 14°C and 34°C
    let oat = rng.random_range(14..=34);
    // Temperature-Dewpoint spread between 2°C and 14°C
    let spread = rng.random_range(2..=14);
    let dewpoint = oat - spread;

    // Standard Rule of Thumb: 400 ft AGL per 1°C of Temp/Dewpoint spread
    let cloud_base_agl = spread * 400;

    let aerodrome = match rng.random_range(0..4) {
        0 => "YPJT (Jandakot)",
        1 => "YPKG (Kalgoorlie)",
        2 => "YMML (Melbourne)",
        _ => "YBAF (Archerfield)",
    };

    Scenario {
        prompt_lines: vec![
            format!("Aerodrome ATIS : {}", aerodrome),
            format!("Surface Temp   : {}°C", oat),
            format!("Dewpoint       : {}°C", dewpoint),
            format!("Weather Type   : Convective Cu"),
        ],
        instrument_title: " Surface-to-Cloud Profile ",
        instrument_art: instruments::render_cloud_profile(oat, dewpoint),
        question: "Estimate Convective Cloud Base (ft AGL) [±100 ft]:".into(),
        answer: cloud_base_agl,
        tolerance: 100,
        explanation: format!(
            "Spread = {}°C - {}°C = {}°C | {}°C × 400 ft/°C = {} ft AGL",
            oat, dewpoint, spread, spread, cloud_base_agl
        ),
    }
}
