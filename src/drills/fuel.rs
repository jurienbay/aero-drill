use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    // Burn rate in Litres/hour (clean mental math multiples: 30, 40, 45, 60 L/hr)
    let burn_rate = match rng.random_range(0..4) {
        0 => 30,
        1 => 40,
        2 => 45,
        _ => 60,
    };
    let reserve_mins = if rng.random_bool(0.5) { 30 } else { 45 };
    let reserve_litres = (burn_rate * reserve_mins) / 60;

    // Generate total usable fuel between 1.5 and 4.0 hours worth
    let extra_hours_quarters = rng.random_range(4..=12); // 1.0 to 3.0 hrs above reserve
    let trip_fuel = (burn_rate * extra_hours_quarters) / 4;
    let total_usable = reserve_litres + trip_fuel;

    let safe_endurance_mins = (trip_fuel * 60) / burn_rate;

    Scenario {
        prompt_lines: vec![
            format!("Usable Fuel    : {} L", total_usable),
            format!("Fuel Flow      : {} L/hr", burn_rate),
            format!(
                "Fixed Reserve  : {} mins ({} L)",
                reserve_mins, reserve_litres
            ),
            format!(
                "Flight Rules   : {}",
                if reserve_mins == 30 {
                    "Day VFR"
                } else {
                    "Night / IFR"
                }
            ),
        ],
        instrument_title: " Fuel Quantity & Flow ",
        instrument_art: instruments::render_fuel_gauge(total_usable, reserve_litres, burn_rate),
        question: "Safe endurance BEFORE touching reserve (minutes):".into(),
        answer: safe_endurance_mins,
        tolerance: 2,
        explanation: format!(
            "Trip Fuel = {} - {} = {} L | At {} L/hr ({:.2} L/min) → {} mins",
            total_usable,
            reserve_litres,
            trip_fuel,
            burn_rate,
            burn_rate as f64 / 60.0,
            safe_endurance_mins
        ),
    }
}
