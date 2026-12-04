use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // Cruise altitude in thousands of feet (4,000 ft to 15,000 ft)
    let alt_thousands = rng.random_range(4..=15);
    let cruise_alt = alt_thousands * 1000;

    // Clean Indicated Airspeed in 10 kt steps (100 to 200 kt)
    let ias = rng.random_range(10..=20) * 10;

    // Standard Rule of Thumb: +2% TAS per 1,000 ft
    let pct_increase = alt_thousands * 2;
    let bonus_kts = ((ias as f64) * (pct_increase as f64 / 100.0)).round() as i32;
    let tas = ias + bonus_kts;

    Scenario {
        prompt_lines: vec![
            format!("Indicated (IAS): {} kt", ias),
            format!("Pressure Alt   : {} ft", cruise_alt),
            format!("Outside Temp   : ISA Standard"),
            format!("Aircraft Config: Cruise Clean"),
        ],
        instrument_title: " ASI & Altimeter ",
        instrument_art: instruments::render_asi_alt(ias, cruise_alt),
        question: "Estimate True Airspeed (TAS) in knots [±2 kt]:".into(),
        answer: tas,
        tolerance: 2,
        explanation: format!(
            "+2% per 1,000 ft → {} × 2% = +{}% | {} kt + {}% (+{} kt) = {} kt TAS",
            alt_thousands, pct_increase, ias, pct_increase, bonus_kts, tas
        ),
    }
}
