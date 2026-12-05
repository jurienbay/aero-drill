pub fn render_cdi(dist_off: i32, is_left: bool) -> Vec<String> {
    let offset = dist_off.clamp(1, 5) as usize;
    let center = 5;
    let ac_pos = if is_left {
        center - offset
    } else {
        center + offset
    };

    let mut scale_line = String::new();
    let mut plane_line = String::new();

    for i in 0..11 {
        scale_line.push(if i == center { '|' } else { '·' });
        if i == ac_pos {
            plane_line.push('▲');
        } else if i == center {
            plane_line.push('│');
        } else {
            plane_line.push(' ');
        }
    }

    vec![
        "       CRS 360°       ".to_string(),
        format!("     {}     ", scale_line),
        format!("     {}     ", plane_line),
        format!(
            "   {} NM {} OF TRK   ",
            dist_off,
            if is_left { "LEFT" } else { "RIGHT" }
        ),
    ]
}

pub fn render_runway_wind(rwy: i32, angle: i32, spd: i32, from_right: bool) -> Vec<String> {
    let wind_tag = format!("{}kt", spd);
    if from_right {
        match angle {
            15 | 30 => vec![
                format!("       ║  │  ║   ↙ {}", wind_tag),
                "       ║  │  ║  ↙".to_string(),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
            45 | 60 => vec![
                "       ║  │  ║".to_string(),
                format!("       ║  │  ║ ↙← {}", wind_tag),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
            _ => vec![
                "       ║  │  ║".to_string(),
                format!("       ║  │  ║ ←←← {}", wind_tag),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
        }
    } else {
        match angle {
            15 | 30 => vec![
                format!(" {} ↘  ║  │  ║", wind_tag),
                "     ↘ ║  │  ║".to_string(),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
            45 | 60 => vec![
                "       ║  │  ║".to_string(),
                format!("{} →↘ ║  │  ║", wind_tag),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
            _ => vec![
                "       ║  │  ║".to_string(),
                format!("{} →→→ ║  │  ║", wind_tag),
                format!("       ║ {:02}  ║", rwy),
                "       ╚═════╝".to_string(),
            ],
        }
    }
}

pub fn render_env_gauges(qnh: i32, oat: i32) -> Vec<String> {
    let qnh_diff = qnh - 1013;
    let qnh_trend = if qnh_diff < 0 {
        "LOW (Higher PA)"
    } else {
        "HIGH (Lower PA)"
    };
    let bars = ((oat.clamp(0, 40) / 4) as usize).max(1);
    let temp_bar = format!("{}{}", "█".repeat(bars), "░".repeat(10 - bars));

    vec![
        format!("  OAT: {:>2}°C  [{}]", oat, temp_bar),
        format!("  QNH: {} hPa ({:+})", qnh, qnh_diff),
        format!("  BARO: {}", qnh_trend),
        "  RULE: 30ft/hPa | 120ft/°C".to_string(),
    ]
}

pub fn render_vnav_profile(cruise_alt: i32, target_alt: i32) -> Vec<String> {
    vec![
        format!("  CRZ {:>5} ft ──┐ (TOD)", cruise_alt),
        "                  ╲  3° Path".to_string(),
        "                   ╲".to_string(),
        format!("                    ↘ TGT {:>4} ft", target_alt),
    ]
}

pub fn render_fuel_gauge(total_l: i32, reserve_l: i32, flow: i32) -> Vec<String> {
    let res_blocks = ((reserve_l * 12) / total_l.max(1)).clamp(1, 6) as usize;
    let trip_blocks = 12usize.saturating_sub(res_blocks);
    let gauge = format!("[{}{}]", "!".repeat(res_blocks), "█".repeat(trip_blocks));

    vec![
        format!("  TANK : {} {} L", gauge, total_l),
        format!("  RESV : [!] = {} L Fixed", reserve_l),
        format!("  FLOW : {} L/hr", flow),
        "  WARN : Do not burn reserve".to_string(),
    ]
}

pub fn render_dme_tape(dist_nm: i32, gs: i32, waypoint: &str) -> Vec<String> {
    let short_wpt = waypoint.split_whitespace().next().unwrap_or("WPT");
    vec![
        format!("  TO: {:<6}  DME: {:>3} NM", short_wpt, dist_nm),
        "  [✈]─────────────▶(◎)".to_string(),
        format!("  GS : {:>3} kt   TRK: 185°", gs),
        "  TIP: 120kt=2NM/m | 180kt=3NM/m".to_string(),
    ]
}

pub fn render_asi_alt(ias: i32, alt_ft: i32) -> Vec<String> {
    vec![
        "   ┌── ASI ──┐   ┌── ALT ──┐".to_string(),
        format!("   │ {:>3} kt  │   │ {:>5}ft │", ias, alt_ft),
        "   └─────────┘   └─────────┘".to_string(),
        "   RULE: IAS + (2% × Alt/1000)".to_string(),
    ]
}

pub fn render_cloud_profile(oat: i32, dewpoint: i32) -> Vec<String> {
    vec![
        "    ☁☁☁  SCT / BKN BASE  ☁☁☁".to_string(),
        "            ▲  (? ft AGL)".to_string(),
        format!("    OAT {:>2}°C │ DP {:>2}°C", oat, dewpoint),
        "  ══════════╧═══════════════".to_string(),
    ]
}

pub fn render_wind_triangle(trk: i32, wind_spd: i32, angle: i32, from_right: bool) -> Vec<String> {
    let arrow = if from_right {
        format!("  │  ▲   ↙ {}kt ({}°)", wind_spd, angle)
    } else {
        format!("  │  ▲   ↘ {}kt ({}°)", wind_spd, angle)
    };
    vec![
        format!("  TRK {:03}° M", trk),
        arrow,
        "  │ /  (Crab into wind)".to_string(),
        "  │/   RULE: WCA = MaxDrift × Clock".to_string(),
    ]
}

pub fn render_metar_tape(station: &str, wind: &str, vis: &str, wx: &str) -> Vec<String> {
    vec![
        format!("  [ATIS / AWIS : {}]", station),
        format!("  WIND : {:<10} VIS: {}", wind, vis),
        format!("  SKY  : {}", wx),
        "  RULE : 100ft/unit | CAVOK=10km+".to_string(),
    ]
}

pub fn render_glide_cone(alt_ft: i32, ratio: i32) -> Vec<String> {
    vec![
        format!("  [✈] {:>5} ft AGL ({}:1)", alt_ft, ratio),
        "    ╲".to_string(),
        "     ╲  Best Glide Vg".to_string(),
        "  ~~~~╲______[RWY] (? NM)".to_string(),
    ]
}

pub fn render_air_law_card(reg: &str, tag: &str) -> Vec<String> {
    vec![
        format!("  ┌── {} ──┐", reg),
        format!("  │  REF : {:<13} │", tag),
        "  │  JUR : CASA / AIP AUS │".to_string(),
        "  └───────────────────────┘".to_string(),
    ]
}

pub fn render_pnr_etp(gs_out: i32, gs_home: i32, is_etp: bool) -> Vec<String> {
    let marker = if is_etp { "[ETP]" } else { "[PNR]" };
    vec![
        format!(
            "  [DEP] ◀── {}kt ── {} ── {}kt ──▶ [DEST]",
            gs_home, marker, gs_out
        ),
        "    │                 ▲                 │".to_string(),
        format!("    └─── Turn Back ───┴─── Continue ────┘"),
        if is_etp {
            "  RULE: Equal TIME to Dep or Dest".to_string()
        } else {
            "  RULE: Max fuel-safe point of return".to_string()
        },
    ]
}

pub fn render_cg_beam(fwd_arm: i32, aft_arm: i32, weight_kg: i32, move_aft: bool) -> Vec<String> {
    let arrow = if move_aft {
        "───▶"
    } else {
        "◀───"
    };
    vec![
        format!("  DATUM ── [STA {}] {} [STA {}]", fwd_arm, arrow, aft_arm),
        "               ▲  CG Envelope".to_string(),
        format!(
            "  SHIFT : {:>3} kg ({})",
            weight_kg,
            if move_aft { "AFT" } else { "FWD" }
        ),
        "  RULE  : ΔCG / ΔArm = Wt / Gross Wt".to_string(),
    ]
}

pub fn render_hold_racetrack(inbound_trk: i32, hdg: i32, right_turns: bool) -> Vec<String> {
    if right_turns {
        vec![
            format!("     ╭── OUTBOUND ──╮  (R-Turn)"),
            format!("     │              ▼"),
            format!("  (◎)◀── INB {:03}° ──╯  HDG {:03}°", inbound_trk, hdg),
            "  RULE: 70° Teardrop | 110° Parallel".to_string(),
        ]
    } else {
        vec![
            format!("  (◎)◀── INB {:03}° ──╮  HDG {:03}°", inbound_trk, hdg),
            format!("     │              ▲"),
            format!("     ╰── OUTBOUND ──╯  (L-Turn)"),
            "  RULE: 70° Teardrop | 110° Parallel".to_string(),
        ]
    }
}

pub fn render_rate1_bank(tas: i32, bank_deg: i32) -> Vec<String> {
    vec![
        "       _.-'''''-._  (3°/sec)".to_string(),
        format!("     .'  \\  {:>2}°  /  `.", bank_deg),
        format!("    │   TAS {:>3} kt    │", tas),
        "    RULE: (TAS ÷ 10) + 7".to_string(),
    ]
}
