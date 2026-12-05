use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    let route = match rng.random_range(0..4) {
        0 => "YGEL → YABO (Abrolhos Overwater)",
        1 => "YCAR → YSHK (Shark Bay Transit)",
        2 => "YPKG → YLEO (Goldfields Remote)",
        _ => "YPJT → YBUN (Coastal Diversion)",
    };

    // Choose GS_out and GS_home whose sum divides cleanly into 240 or 300 (e.g., 120 + 180 = 300, or 100 + 140 = 240)
    let (gs_out, gs_home) = match rng.random_range(0..4) {
        0 => (120, 180), // Sum = 300 kt (tailwind outbound / headwind home, or vice versa)
        1 => (180, 120), // Sum = 300 kt
        2 => (100, 140), // Sum = 240 kt
        _ => (150, 90),  // Sum = 240 kt
    };
    let gs_sum = gs_out + gs_home;

    if rng.random_bool(0.5) {
        // 1. Equi-Time Point (ETP) Distance from Departure (NM)
        // Pick total distance D as a multiple of (gs_sum / 60) so ETP is an exact integer NM
        let step = gs_sum / 60; // 4 or 5 NM
        let dist_nm = step * rng.random_range(15..=40); // 60..=200 NM
        let etp_nm = (dist_nm * gs_home) / gs_sum;

        Scenario {
            prompt_lines: vec![
                format!("Leg         : {}", route),
                format!("Total Dist  : {} NM", dist_nm),
                format!("GS Outbound : {} kt | GS Home: {} kt", gs_out, gs_home),
                "Formula     : ETP = (D × GS_home) ÷ (GS_out + GS_home)".into(),
            ],
            instrument_title: " CNAV ETP / PNR Plot ",
            instrument_art: instruments::render_pnr_etp(gs_out, gs_home, true),
            question: "Calculate Equi-Time Point (ETP) Dist from Dep (NM):".into(),
            answer: etp_nm,
            tolerance: 1,
            explanation: format!(
                "ETP = ({} × {}) ÷ ({} + {}) = {} NM from departure",
                dist_nm, gs_home, gs_out, gs_home, etp_nm
            ),
        }
    } else {
        // 2. Point of No Return (PNR) Distance from Departure (NM)
        // Safe endurance E_safe in hours (2, 3, or 4 hrs after deducting fixed + variable reserves)
        let safe_hrs = rng.random_range(2..=4);
        // PNR_nm = (safe_hrs * gs_out * gs_home) / (gs_out + gs_home)
        let pnr_nm = (safe_hrs * gs_out * gs_home) / gs_sum;

        Scenario {
            prompt_lines: vec![
                format!("Leg         : {}", route),
                format!("Safe Endur  : {} hrs (Reserves already deducted)", safe_hrs),
                format!("GS Outbound : {} kt | GS Home: {} kt", gs_out, gs_home),
                "Formula     : PNR = (E × GS_out × GS_home) ÷ (GS_out + GS_home)".into(),
            ],
            instrument_title: " CNAV ETP / PNR Plot ",
            instrument_art: instruments::render_pnr_etp(gs_out, gs_home, false),
            question: "Calculate Point of No Return (PNR) Dist (NM):".into(),
            answer: pnr_nm,
            tolerance: 1,
            explanation: format!(
                "PNR = ({} hr × {} × {}) ÷ ({} + {}) = {} NM",
                safe_hrs, gs_out, gs_home, gs_out, gs_home, pnr_nm
            ),
        }
    }
}
