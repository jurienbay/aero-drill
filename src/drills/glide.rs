use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // Clean cockpit glide ratios: 6:1 (1.0 NM/1000ft), 9:1 (1.5 NM/1000ft), 12:1 (2.0 NM/1000ft)
    let (aircraft, ratio, nm_per_k) = match rng.random_range(0..3) {
        0 => ("PA-28 Warrior (Flaps Up)", 6, 1.0),
        1 => ("C172S Skyhawk (68 kt Vg)", 9, 1.5),
        _ => ("DA40 / Mooney (Clean Vg)", 12, 2.0),
    };

    // Even altitudes in thousands of feet (2,000 to 10,000 ft AGL) so 1.5x gives clean whole NM
    let alt_thousands = rng.random_range(1..=5) * 2;
    let alt_agl = alt_thousands * 1000;
    let glide_nm = ((alt_thousands as f64) * nm_per_k).round() as i32;

    let location = match rng.random_range(0..4) {
        0 => "Rottnest Crossing (YRTI → YPJT)",
        1 => "Two Rocks Coastal Track",
        2 => "Scarborough VFR Lane",
        _ => "Darling Scarp Transit",
    };

    Scenario {
        prompt_lines: vec![
            format!("Route / Area : {}", location),
            format!("Aircraft     : {}", aircraft),
            format!("Height AGL   : {} ft", alt_agl),
            format!("Best Glide   : {}:1 ({:.1} NM / 1000ft)", ratio, nm_per_k),
        ],
        instrument_title: " Engine-Out Glide Cone ",
        instrument_art: instruments::render_glide_cone(alt_agl, ratio),
        question: "Estimate Still-Air Glide Range (NM) [±1 NM]:".into(),
        answer: glide_nm,
        tolerance: 1,
        explanation: format!(
            "1 NM ≈ 6,000 ft → {}:1 = {:.1} NM/1,000ft | {} × {:.1} = {} NM glide range",
            ratio, nm_per_k, alt_thousands, nm_per_k, glide_nm
        ),
    }
}
