use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // Clean NM/min ground speeds used in mental dead reckoning:
    // 90 kt = 1.5 NM/m, 120 kt = 2.0 NM/m, 150 kt = 2.5 NM/m, 180 kt = 3.0 NM/m, 240 kt = 4.0 NM/m
    let (gs, nm_per_min_label) = match rng.random_range(0..5) {
        0 => (90, "1.5 NM/min"),
        1 => (120, "2.0 NM/min"),
        2 => (150, "2.5 NM/min"),
        3 => (180, "3.0 NM/min"),
        _ => (240, "4.0 NM/min"),
    };

    // Pick a clean time in minutes (multiples of 2 so 1.5 NM/min always gives whole NM)
    let ete_mins = rng.random_range(4..=25) * 2;
    let dist_nm = (gs * ete_mins) / 60;

    let waypoint = match rng.random_range(0..5) {
        0 => "YPER (Perth)",
        1 => "YBLN (Busselton)",
        2 => "YGEL (Geraldton)",
        3 => "YPKG (Kalgoorlie)",
        _ => "YABA (Albany)",
    };

    Scenario {
        prompt_lines: vec![
            format!("Next Waypoint  : {}", waypoint),
            format!("DME Distance   : {} NM", dist_nm),
            format!("Ground Speed   : {} kt", gs),
            format!("NAV Mode       : GPS / RNAV"),
        ],
        instrument_title: " DME / GPS Progress ",
        instrument_art: instruments::render_dme_tape(dist_nm, gs, waypoint),
        question: "Calculate Estimated Time Enroute (minutes):".into(),
        answer: ete_mins,
        tolerance: 1,
        explanation: format!(
            "{} kt = {} → {} NM ÷ {} = {} mins",
            gs,
            nm_per_min_label,
            dist_nm,
            gs as f64 / 60.0,
            ete_mins
        ),
    }
}
