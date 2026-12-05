use super::Scenario;
use crate::instruments;
use rand::RngExt;

pub fn generate() -> Scenario {
    let mut rng = rand::rng();

    // (Code 1..=8, Name, Altitude Band, Composition, Clue, Icing, Turbulence, Operational Hazard)
    let clouds = [
        (
            1,
            "Cirrus (Ci)",
            "High (>20,000 ft)",
            "Ice crystals",
            "Wispy mares' tails; hooks indicate strong upper winds",
            "Nil (pure ice crystals)",
            "Nil to Light CAT near jetstream",
            "Signals approaching warm front / upper jetstream within 12–24 hrs",
        ),
        (
            2,
            "Cirrostratus (Cs)",
            "High (>20,000 ft)",
            "Ice crystals",
            "Thin sheet producing a distinct solar or lunar halo",
            "Nil (pure ice crystals)",
            "Nil",
            "Warm front approaching; ceilings will progressively lower",
        ),
        (
            3,
            "Altostratus (As)",
            "Middle (6,500–20,000 ft)",
            "Supercooled water & ice",
            "Uniform grey veil; sun looks dim like 'ground glass'",
            "Light to Moderate Rime Icing",
            "Light",
            "Continuous rain/snow ahead of warm front; IFR conditions",
        ),
        (
            4,
            "Altocumulus (Ac)",
            "Middle (6,500–20,000 ft)",
            "Supercooled water droplets",
            "Mid-level puffy rolls; turrets (Castellanus) show instability",
            "Light to Moderate Rime/Mixed Icing",
            "Light to Moderate",
            "Ac Castellanus warns of afternoon thunderstorms / CB development",
        ),
        (
            5,
            "Cumulus (Cu)",
            "Low (<6,500 ft)",
            "Water droplets",
            "Flat dark bases with cauliflower tops; daytime thermals",
            "Light to Moderate Clear/Mixed (above freezing level)",
            "Moderate thermal turbulence in/below base",
            "Smooth air above cloud tops; towering Cu (TCu) precedes Cb",
        ),
        (
            6,
            "Stratocumulus (Sc)",
            "Low (<6,500 ft)",
            "Water droplets",
            "Lumpy grey/white layer with blue sky breaks between rolls",
            "Light to Moderate Rime Icing (severe near tops if sub-zero)",
            "Light to Moderate",
            "Common coastal/winter layer; traps smoke/haze beneath inversion",
        ),
        (
            7,
            "Stratus (St)",
            "Low (Surface–2,000 ft)",
            "Small water droplets",
            "Uniform grey fog-like sheet; drizzle or mist",
            "Light Rime Icing (if freezing)",
            "Nil to Very Light",
            "Very low IFR ceilings, hill obscuration, and poor runway visibility",
        ),
        (
            8,
            "Cumulonimbus (Cb)",
            "Vertical (Surface–45,000+ ft)",
            "Water, supercooled water, hail & ice",
            "Towering cloud with fibrous anvil top (incus)",
            "SEVERE Clear/Mixed Icing",
            "SEVERE to EXTREME Turbulence",
            "Microbursts, windshear, hail, lightning & tornado risk — AVOID by 20 NM",
        ),
    ];

    let idx = rng.random_range(0..clouds.len());
    let (code, name, level, comp, clue, icing, turb, hazard) = clouds[idx];

    Scenario {
        prompt_lines: vec![
            format!("Base Level  : {}", level),
            format!("Composition : {}", comp),
            format!("Visual Clue : {}", clue),
            "1:Ci 2:Cs 3:As 4:Ac 5:Cu 6:Sc 7:St 8:Cb".to_string(),
        ],
        instrument_title: " Cloud Identification ",
        instrument_art: instruments::render_cloud_type(code),
        question: "Identify Cloud Type [1-8]:".into(),
        answer: code,
        tolerance: 0,
        explanation: format!(
            "[{}] {} | ICING: {} | TURB: {} | {}",
            code, name, icing, turb, hazard
        ),
    }
}
