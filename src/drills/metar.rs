use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    let station = match rng.random_range(0..5) {
        0 => "YPPH", // Perth
        1 => "YPJT", // Jandakot
        2 => "YPKG", // Kalgoorlie
        3 => "YBRM", // Broome
        _ => "YABA", // Albany
    };

    match rng.random_range(0..5) {
        // 1. Official Ceiling Height (Lowest BKN or OVC layer in ft AGL)
        0 => {
            let few_hundreds = rng.random_range(12..=22);
            let bkn_hundreds = rng.random_range(25..=55);
            let ceiling_ft = bkn_hundreds * 100;
            let metar = format!(
                "METAR {} 050400Z 24015KT 9999 FEW{:03} BKN{:03} 24/12 Q1015",
                station, few_hundreds, bkn_hundreds
            );
            Scenario {
                prompt_lines: vec![
                    metar,
                    format!("Station     : {}", station),
                    "Rule        : Lowest BKN or OVC = Ceiling".into(),
                    "Note        : FEW/SCT are not a ceiling".into(),
                ],
                instrument_title: " AWIS / METAR Decoder ",
                instrument_art: instruments::render_metar_tape(
                    station,
                    "240/15KT",
                    "10+ km",
                    &format!("BKN{:03}", bkn_hundreds),
                ),
                question: "Decode Official Cloud Ceiling (ft AGL):".into(),
                answer: ceiling_ft,
                tolerance: 0,
                explanation: format!(
                    "BKN{:03} = {:03} × 100 = {} ft AGL (FEW{:03} is ignored for ceiling)",
                    bkn_hundreds, bkn_hundreds, ceiling_ft, few_hundreds
                ),
            }
        }

        // 2. Convective / CB Cloud Base Height (ft AGL)
        1 => {
            let cb_hundreds = rng.random_range(20..=50);
            let cb_ft = cb_hundreds * 100;
            let metar = format!(
                "SPECI {} 050630Z 31020G32KT 4000 TSRA FEW{:03}CB OVC060 22/19 Q1006",
                station, cb_hundreds
            );
            Scenario {
                prompt_lines: vec![
                    metar,
                    format!("Station     : {}", station),
                    "Weather     : TSRA (Thunderstorm + Rain)".into(),
                    "Group       : Cloud height in 100s of ft".into(),
                ],
                instrument_title: " AWIS / METAR Decoder ",
                instrument_art: instruments::render_metar_tape(
                    station,
                    "310/20G32",
                    "4000m",
                    &format!("FEW{:03}CB", cb_hundreds),
                ),
                question: "Decode Cumulonimbus (CB) Base (ft AGL):".into(),
                answer: cb_ft,
                tolerance: 0,
                explanation: format!(
                    "FEW{:03}CB = Cumulonimbus base at {:03} × 100 = {} ft AGL",
                    cb_hundreds, cb_hundreds, cb_ft
                ),
            }
        }

        // 3. Prevailing Visibility in Metres (or km for 9999 / CAVOK)
        2 => {
            let (vis_code, vis_metres, desc) = match rng.random_range(0..4) {
                0 => ("0800", 800, "0800 = 800 m (IFR / Fog)"),
                1 => ("2500", 2500, "2500 = 2,500 m (Below VMC)"),
                2 => ("4500", 4500, "4500 = 4,500 m (Marginal VFR)"),
                _ => ("6000", 6000, "6000 = 6,000 m prevailing vis"),
            };
            let metar = format!(
                "METAR {} 052200Z 09006KT {} BR SCT015 OVC030 14/13 Q1021",
                station, vis_code
            );
            Scenario {
                prompt_lines: vec![
                    metar,
                    format!("Station     : {}", station),
                    "Phenomena   : BR (Mist, vis 1000–5000m)".into(),
                    "Note        : 9999 / CAVOK = ≥ 10 km".into(),
                ],
                instrument_title: " AWIS / METAR Decoder ",
                instrument_art: instruments::render_metar_tape(
                    station, "090/06KT", vis_code, "OVC030",
                ),
                question: "Decode Prevailing Visibility (metres):".into(),
                answer: vis_metres,
                tolerance: 0,
                explanation: format!("Visibility group {} → {}", vis_code, desc),
            }
        }

        // 4. Maximum Wind Gust Speed (kt)
        3 => {
            let dir = rng.random_range(1..=36) * 10;
            let steady = rng.random_range(14..=24);
            let gust = steady + rng.random_range(10..=16);
            let metar = format!(
                "TAF {} 050500Z 0506/0518 {:03}{:02}G{:02}KT CAVOK",
                station, dir, steady, gust
            );
            Scenario {
                prompt_lines: vec![
                    metar,
                    format!("Station     : {}", station),
                    "CAVOK       : Vis ≥10km, No cloud <5000ft".into(),
                    "Wind Group  : DDDSSgGGKT".into(),
                ],
                instrument_title: " AWIS / METAR Decoder ",
                instrument_art: instruments::render_metar_tape(
                    station,
                    &format!("{:03}/{}G{}", dir, steady, gust),
                    "CAVOK",
                    "NSC",
                ),
                question: "Decode Maximum Forecast Gust Speed (kt):".into(),
                answer: gust,
                tolerance: 0,
                explanation: format!(
                    "{:03}{:02}G{:02}KT = Wind {:03}° at {} kt, gusting to {} kt",
                    dir, steady, gust, dir, steady, gust
                ),
            }
        }

        // 5. Sub-Zero ('M') Temperature / Dewpoint Spread (°C)
        _ => {
            let temp_neg = rng.random_range(1..=6);
            let spread = rng.random_range(2..=7);
            let dp_neg = temp_neg + spread;
            let metar = format!(
                "METAR {} 051800Z 18008KT 9999 SCT045 M{:02}/M{:02} Q1024",
                station, temp_neg, dp_neg
            );
            Scenario {
                prompt_lines: vec![
                    metar,
                    format!("Station     : {}", station),
                    "Temp Group  : 'M' prefix = Minus (Sub-zero)".into(),
                    "Hazard      : Carburettor / Airframe Icing".into(),
                ],
                instrument_title: " AWIS / METAR Decoder ",
                instrument_art: instruments::render_metar_tape(
                    station,
                    "180/08KT",
                    "10+ km",
                    &format!("-{}°/-{}°C", temp_neg, dp_neg),
                ),
                question: "Calculate Temp / Dewpoint Spread (°C):".into(),
                answer: spread,
                tolerance: 0,
                explanation: format!(
                    "M{:02}/M{:02} = -{}°C temp, -{}°C dewpoint → Spread = {}°C",
                    temp_neg, dp_neg, temp_neg, dp_neg, spread
                ),
            }
        }
    }
}
