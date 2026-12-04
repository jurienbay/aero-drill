use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // Clean NM/min TAS values: 90 (1.5), 120 (2.0), 150 (2.5), 180 (3.0)
    let (tas, nm_per_min) = match rng.random_range(0..4) {
        0 => (90, 1.5),
        1 => (120, 2.0),
        2 => (150, 2.5),
        _ => (180, 3.0),
    };

    // Wind speeds that divide cleanly by NM/min (15, 20, 24, 30, 36 kt)
    let wind_spd = match rng.random_range(0..4) {
        0 => 15,
        1 => 24,
        2 => 30,
        _ => 36,
    };

    let desired_trk = rng.random_range(1..=36) * 10;
    let rel_angle: i32 = match rng.random_range(0..5) {
        0 => 15,
        1 => 30,
        2 => 45,
        3 => 60,
        _ => 90,
    };
    let from_right = rng.random_bool(0.5);
    let wind_dir = if from_right {
        (desired_trk + rel_angle) % 360
    } else {
        (desired_trk + 360 - rel_angle) % 360
    };

    let max_drift = (wind_spd as f64) / nm_per_min;
    let rad = (rel_angle as f64).to_radians();
    let wca = (max_drift * rad.sin()).round() as i32;

    Scenario {
        prompt_lines: vec![
            format!("Desired Track  : {:03}° M", desired_trk),
            format!("True Airspeed  : {} kt ({:.1} NM/m)", tas, nm_per_min),
            format!("Upper Wind     : {:03}° at {} kt", wind_dir, wind_spd),
            format!(
                "Wind Angle     : {}° {}",
                rel_angle,
                if from_right { "Right" } else { "Left" }
            ),
        ],
        instrument_title: " Drift & Crab Vector ",
        instrument_art: instruments::render_wind_triangle(
            desired_trk,
            wind_spd,
            rel_angle,
            from_right,
        ),
        question: "Calculate Wind Correction Angle / Drift (degrees) [±1°]:".into(),
        answer: wca,
        tolerance: 1,
        explanation: format!(
            "Max Drift = {} ÷ {:.1} = {:.0}° | Clock Code ({}°): {:.0}° × sin({}°) ≈ {}° {}",
            wind_spd,
            nm_per_min,
            max_drift,
            rel_angle,
            max_drift,
            rel_angle,
            wca,
            if from_right { "Right" } else { "Left" }
        ),
    }
}
