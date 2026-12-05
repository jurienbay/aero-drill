use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // (Aircraft, Gross Weight kg, Forward Station mm, Aft Station mm)
    let (aircraft, gross_kg, fwd_arm, aft_arm) = match rng.random_range(0..4) {
        0 => ("Cessna U206G Stationair", 1600, 1000, 2600), // Arm diff = 1600 mm
        1 => ("PA-32-300 Cherokee Six", 1500, 1800, 3300),  // Arm diff = 1500 mm
        2 => ("Cessna 210N Centurion", 1800, 1200, 3000),   // Arm diff = 1800 mm
        _ => ("Beech A36 Bonanza", 1650, 2000, 3650),       // Arm diff = 1650 mm
    };

    let arm_diff = aft_arm - fwd_arm; // Notice arm_diff == gross_kg! (1:1 ratio for clean mental math)
    let move_aft = rng.random_bool(0.5);
    let (from_sta, to_sta, dir_label) = if move_aft {
        (fwd_arm, aft_arm, "AFT")
    } else {
        (aft_arm, fwd_arm, "FWD")
    };

    if rng.random_bool(0.5) {
        // 1. Calculate CG Shift (mm) when moving cargo/passenger weight
        let cargo_kg = rng.random_range(2..=12) * 10; // 20..=120 kg
                                                      // ΔCG = (cargo_kg * arm_diff) / gross_kg
        let delta_cg = (cargo_kg * arm_diff) / gross_kg;

        Scenario {
            prompt_lines: vec![
                format!("Aircraft     : {} (AUW {} kg)", aircraft, gross_kg),
                format!(
                    "Shift Action : Move {} kg {} (STA {} → {})",
                    cargo_kg, dir_label, from_sta, to_sta
                ),
                format!("Arm Change   : {} mm", arm_diff),
                "Formula      : ΔCG = (Weight × ΔArm) ÷ Gross Wt".into(),
            ],
            instrument_title: " CFPA Weight & Balance ",
            instrument_art: instruments::render_cg_beam(fwd_arm, aft_arm, cargo_kg, move_aft),
            question: format!("Calculate CG Shift {} (mm):", dir_label),
            answer: delta_cg,
            tolerance: 1,
            explanation: format!(
                "ΔCG = ({} kg × {} mm) ÷ {} kg = {} mm {}",
                cargo_kg, arm_diff, gross_kg, delta_cg, dir_label
            ),
        }
    } else {
        // 2. Calculate Max Weight (kg) to shift to achieve a target ΔCG (mm)
        let target_cg = rng.random_range(3..=10) * 10; // 30..=100 mm
        let req_weight = (gross_kg * target_cg) / arm_diff;

        Scenario {
            prompt_lines: vec![
                format!("Aircraft     : {} (AUW {} kg)", aircraft, gross_kg),
                format!("Target Shift : Move CG {} mm {}", target_cg, dir_label),
                format!(
                    "Stations     : STA {} → STA {} (ΔArm {} mm)",
                    from_sta, to_sta, arm_diff
                ),
                "Formula      : Weight = (Gross Wt × ΔCG) ÷ ΔArm".into(),
            ],
            instrument_title: " CFPA Weight & Balance ",
            instrument_art: instruments::render_cg_beam(fwd_arm, aft_arm, req_weight, move_aft),
            question: "Calculate Cargo Weight to Shift (kg):".into(),
            answer: req_weight,
            tolerance: 1,
            explanation: format!(
                "Weight = ({} kg × {} mm) ÷ {} mm = {} kg shifted {}",
                gross_kg, target_cg, arm_diff, req_weight, dir_label
            ),
        }
    }
}
