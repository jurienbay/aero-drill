use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    let rwy = rng.random_range(1..=36);
    let rwy_hdg = rwy * 10;
    let angle: i32 = match rng.random_range(0..5) {
        0 => 15,
        1 => 30,
        2 => 45,
        3 => 60,
        _ => 90,
    };
    let from_right = rng.random_bool(0.5);
    let wind_dir = if from_right {
        (rwy_hdg + angle) % 360
    } else {
        (rwy_hdg + 360 - angle) % 360
    };
    let wind_spd = rng.random_range(2..=6) * 5;

    let rad = (angle as f64).to_radians();
    let xwind = (wind_spd as f64 * rad.sin()).round() as i32;

    Scenario {
        prompt_lines: vec![
            format!("Active Runway  : RWY {:02} ({:03}°)", rwy, rwy_hdg),
            format!("ATIS Wind      : {:03}° at {} kt", wind_dir, wind_spd),
            format!(
                "Relative Angle : {}° {}",
                angle,
                if from_right { "Right" } else { "Left" }
            ),
            format!("Surface        : Dry Asphalt"),
        ],
        instrument_title: " Runway & Wind Vector ",
        instrument_art: instruments::render_runway_wind(rwy, angle, wind_spd, from_right),
        question: "Calculate the Crosswind Component (kt):".into(),
        answer: xwind,
        tolerance: 2,
        explanation: format!(
            "Clock Code: 15°=¼, 30°=½, 45°=¾, 60°=all. Exact: {} × sin({}°) ≈ {} kt",
            wind_spd, angle, xwind
        ),
    }
}
