use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    let dist_flown = match rng.random_range(0..6) {
        0 => 10,
        1 => 12,
        2 => 15,
        3 => 20,
        4 => 30,
        _ => 60,
    };
    let dist_off = rng.random_range(1..=5);
    let is_left = rng.random_bool(0.5);
    let side = if is_left { "LEFT" } else { "RIGHT" };
    let te = (dist_off * 60) / dist_flown;

    Scenario {
        prompt_lines: vec![
            format!("Distance Flown : {} NM", dist_flown),
            format!("Track Deviation: {} NM {}", dist_off, side),
            format!("Desired Track  : 360° M"),
            format!("NAV Source     : VOR / GPS"),
        ],
        instrument_title: " CDI / Track Deviation ",
        instrument_art: instruments::render_cdi(dist_off, is_left),
        question: "What is your Track Error (TE) in degrees?".into(),
        answer: te,
        tolerance: 0,
        explanation: format!(
            "TE = (Dist Off × 60) / Dist Flown → ({} × 60) / {} = {}°",
            dist_off, dist_flown, te
        ),
    }
}
