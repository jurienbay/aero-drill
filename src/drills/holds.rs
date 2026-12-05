use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    let fix = match rng.random_range(0..4) {
        0 => "RIVET (Perth Arrival)",
        1 => "JULIM (North Sector)",
        2 => "MANDU (South Sector)",
        _ => "PH VOR (113.7 MHz)",
    };

    if rng.random_bool(0.55) {
        // 1. Holding Pattern Entry Sector (1 = Direct, 2 = Teardrop, 3 = Parallel)
        let inbound_trk = rng.random_range(1..=36) * 10; // 010° .. 360°
        let outbound_trk = ((inbound_trk + 179) % 360) + 1;
        let right_turns = rng.random_bool(0.65); // Standard right-hand or non-standard left-hand
        let turn_dir = if right_turns { "RIGHT" } else { "LEFT" };

        // Generate an aircraft heading to the fix (010° .. 360°)
        let hdg = rng.random_range(1..=36) * 10;

        // Calculate relative angle from outbound track:
        // For RIGHT turns:
        //   Teardrop (Sector 2): 0° to 70° LEFT of outbound track
        //   Parallel (Sector 3): 0° to 110° RIGHT of outbound track
        //   Direct   (Sector 1): remaining 180° arc
        // Diff = (hdg - outbound_trk) wrapped to -179..=180 (positive = right of outbound, negative = left of outbound)
        let mut diff = (hdg - outbound_trk + 540) % 360 - 180;
        if diff == -180 {
            diff = 180;
        }

        let (entry_code, entry_name) = if right_turns {
            if diff >= -70 && diff < 0 {
                (2, "Teardrop (Offset)")
            } else if diff > 0 && diff <= 110 {
                (3, "Parallel")
            } else {
                (1, "Direct")
            }
        } else {
            // Mirrored for LEFT turns:
            //   Teardrop (Sector 2): 0° to 70° RIGHT of outbound track
            //   Parallel (Sector 3): 0° to 110° LEFT of outbound track
            if diff > 0 && diff <= 70 {
                (2, "Teardrop (Offset)")
            } else if diff >= -110 && diff < 0 {
                (3, "Parallel")
            } else {
                (1, "Direct")
            }
        };

        Scenario {
            prompt_lines: vec![
                format!("Hold Fix    : {} ({} Turns)", fix, turn_dir),
                format!(
                    "Inbound Trk : {:03}° M (Out {:03}° M)",
                    inbound_trk, outbound_trk
                ),
                format!("Aircraft Hdg: {:03}° M (Tracking to Fix)", hdg),
                "Code        : 1=Direct  2=Teardrop  3=Parallel".into(),
            ],
            instrument_title: " ICAO Hold Sector ",
            instrument_art: instruments::render_hold_racetrack(inbound_trk, hdg, right_turns),
            question: "Select Holding Entry [1=Direct, 2=Teardrop, 3=Parallel]:".into(),
            answer: entry_code,
            tolerance: 0,
            explanation: format!(
                "[{}] {} Entry — Inbd {:03}° (Out {:03}°), {} turns, Hdg {:03}° (70°/110° DG rule)",
                entry_code, entry_name, inbound_trk, outbound_trk, turn_dir, hdg
            ),
        }
    } else {
        // 2. Standard Rate-1 Turn (3°/sec) Bank Angle: (TAS / 10) + 7
        let tas = rng.random_range(9..=22) * 10; // 90 .. 220 kt TAS
        let bank_deg = (tas / 10) + 7;

        Scenario {
            prompt_lines: vec![
                format!("Hold Fix    : {}", fix),
                format!("True Airspd : {} kt TAS", tas),
                "Turn Rate   : Standard Rate 1 (3°/sec)".into(),
                "Formula     : Bank Angle = (TAS ÷ 10) + 7".into(),
            ],
            instrument_title: " Rate-1 Turn Bank ",
            instrument_art: instruments::render_rate1_bank(tas, bank_deg),
            question: "Calculate Rate-1 Bank Angle (degrees):".into(),
            answer: bank_deg,
            tolerance: 1,
            explanation: format!(
                "Rate-1 Bank = ({} kt ÷ 10) + 7 = {}° bank (2 min for 360° orbit)",
                tas, bank_deg
            ),
        }
    }
}
