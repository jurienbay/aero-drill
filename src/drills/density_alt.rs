use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();
    let field_elev = rng.random_range(0..=5) * 1000;
    let qnh = rng.random_range(998..=1028);
    let oat = rng.random_range(12..=38);

    let press_alt = field_elev + (1013 - qnh) * 30;
    let isa_temp = 15 - (press_alt / 1000) * 2;
    let isa_dev = oat - isa_temp;
    let density_alt = press_alt + (120 * isa_dev);

    Scenario {
        prompt_lines: vec![
            format!("Field Elevation: {} ft", field_elev),
            format!("Area QNH       : {} hPa", qnh),
            format!("Surface OAT    : {}°C", oat),
            format!("ISA Datum      : 1013 hPa / 15°C"),
        ],
        instrument_title: " OAT & QNH Gauges ",
        instrument_art: instruments::render_env_gauges(qnh, oat),
        question: "Estimate Density Altitude (ft) [±150 ft]:".into(),
        answer: density_alt,
        tolerance: 150,
        explanation: format!(
            "PA = {} + (1013-{})×30 = {} ft | ISA = {}°C (Dev {:+}°C) | DA = {} + (120×{}) = {} ft",
            field_elev, qnh, press_alt, isa_temp, isa_dev, press_alt, isa_dev, density_alt
        ),
    }
}
