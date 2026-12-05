use aero_drill::app::{App, KeypadAction, Topic, NUM_OF_TOPICS};
use aero_drill::drills::Scenario;
use aero_drill::instruments;
use std::time::Duration;

fn all_topics() -> [Topic; NUM_OF_TOPICS] {
    Topic::ALL
}

#[test]
fn all_drills_generate_valid_scenarios() {
    for topic in all_topics() {
        for _ in 0..50 {
            let s = Scenario::generate(topic);
            assert!(!s.prompt_lines.is_empty(), "Prompt lines empty");
            assert!(!s.instrument_art.is_empty(), "Instrument art empty");
            assert!(!s.question.is_empty(), "Question empty");
            assert!(!s.explanation.is_empty(), "Explanation empty");
            assert!(s.tolerance >= 0, "Tolerance must be non-negative");
        }
    }
}

#[test]
fn one_in_sixty_bounds_are_realistic() {
    for _ in 0..100 {
        let s = Scenario::generate(Topic::OneInSixty);
        // Max dist_off = 5 NM, min dist_flown = 10 NM -> max TE = 30 deg
        assert!(s.answer >= 1 && s.answer <= 30, "Unexpected TE: {}", s.answer);
        assert_eq!(s.tolerance, 0);
    }
}

#[test]
fn crosswind_and_drift_bounds_are_valid() {
    for _ in 0..100 {
        let xw = Scenario::generate(Topic::Crosswind);
        assert!(xw.answer >= 0 && xw.answer <= 30, "Unexpected xwind: {}", xw.answer);

        let drift = Scenario::generate(Topic::Drift);
        assert!(drift.answer >= 0 && drift.answer <= 30, "Unexpected drift: {}", drift.answer);
    }
}

#[test]
fn tod_fuel_tsd_tas_cloudbase_bounds_are_positive() {
    for _ in 0..100 {
        let tod = Scenario::generate(Topic::Tod);
        assert!(tod.answer >= 9 && tod.answer <= 39, "Unexpected TOD: {}", tod.answer);

        let fuel = Scenario::generate(Topic::Fuel);
        assert!(fuel.answer >= 60 && fuel.answer <= 180, "Unexpected endurance: {}", fuel.answer);

        let tsd = Scenario::generate(Topic::Tsd);
        assert!(tsd.answer >= 8 && tsd.answer <= 50, "Unexpected ETE: {}", tsd.answer);

        let tas = Scenario::generate(Topic::Tas);
        assert!(tas.answer >= 108 && tas.answer <= 260, "Unexpected TAS: {}", tas.answer);

        let cloud = Scenario::generate(Topic::CloudBase);
        assert!(cloud.answer >= 800 && cloud.answer <= 5600, "Unexpected cloud base: {}", cloud.answer);
    }
}

#[test]
fn topic_navigation_cycles_cleanly_forward_and_backward() {
    let mut current = Topic::OneInSixty;
    for expected_idx in 0..NUM_OF_TOPICS {
        assert_eq!(current.index(), expected_idx);
        current = current.next();
    }
    assert_eq!(current.index(), 0, "Should wrap back to OneInSixty");

    // Step backward from 0 -> `NUM_OF_TOPICS - 1`.
    let prev = current.prev();
    assert_eq!(prev.index(), NUM_OF_TOPICS - 1);
}

#[test]
fn app_grading_streak_and_adaptive_timer() {
    let mut app = App::new();
    assert_eq!(app.streak, 0);
    assert_eq!(app.time_limit, Duration::from_secs(18));

    // Submit 3 correct answers -> streak 3 -> timer tightens to 14s
    for expected_streak in 1..=3 {
        app.input = app.scenario.answer.to_string();
        app.submit();
        assert_eq!(app.streak, expected_streak);
        assert!(matches!(app.feedback, Some((true, _))));
        app.next_question();
    }
    assert_eq!(app.time_limit, Duration::from_secs(14));

    // Submit 3 more correct answers -> streak 6 -> timer tightens to 10s
    for _ in 0..3 {
        app.input = app.scenario.answer.to_string();
        app.submit();
        app.next_question();
    }
    assert_eq!(app.streak, 6);
    assert_eq!(app.time_limit, Duration::from_secs(10));

    // Submit wrong answer -> resets streak to 0
    app.input = (app.scenario.answer + 9999).to_string();
    app.submit();
    assert_eq!(app.streak, 0);
    assert!(matches!(app.feedback, Some((false, _))));
}

#[test]
fn app_accepts_answers_within_tolerance() {
    let mut app = App::new();
    app.switch_topic(Topic::DensityAlt); // Tolerance is 150 ft

    let within_tol = app.scenario.answer + 100;
    app.input = within_tol.to_string();
    app.submit();

    assert_eq!(app.streak, 1);
    assert!(matches!(app.feedback, Some((true, _))));
}

#[test]
fn ascii_instruments_render_expected_lines() {
    let cdi_left = instruments::render_cdi(3, true);
    assert_eq!(cdi_left.len(), 4);
    assert!(cdi_left[3].contains("3 NM LEFT OF TRK"));

    let rwy = instruments::render_runway_wind(27, 45, 20, true);
    assert_eq!(rwy.len(), 4);
    assert!(rwy[2].contains("27"));

    let vnav = instruments::render_vnav_profile(10000, 2000);
    assert_eq!(vnav.len(), 4);
    assert!(vnav[0].contains("10000"));
    assert!(vnav[3].contains("2000"));
}

#[test]
fn cloud_types_and_metar_bounds_are_valid() {
    for _ in 0..100 {
        let ct = Scenario::generate(Topic::CloudTypes);
        assert!(ct.answer >= 1 && ct.answer <= 8, "Unexpected cloud code: {}", ct.answer);
        assert_eq!(ct.tolerance, 0);

        let metar = Scenario::generate(Topic::Metar);
        assert!(metar.answer >= 2 && metar.answer <= 6000, "Unexpected METAR value: {}", metar.answer);
        assert_eq!(metar.tolerance, 0);
    }
}

#[test]
fn study_mode_prevents_timer_expiration() {
    let mut app = App::new();
    app.streak = 4;

    // First tick initializes `started = true`
    app.tick();
    assert!(app.started);
    assert!(app.feedback.is_none());

    // Enable Study Mode and force `question_started` past the time limit
    app.toggle_study_mode();
    assert!(app.study_mode);
    app.question_started -= Duration::from_secs(60);

    app.tick();
    assert!(app.feedback.is_none(), "Study mode should not expire");
    assert_eq!(app.streak, 4, "Streak should remain intact in study mode");

    // Disable Study Mode -> next tick should expire the overdue clock
    app.toggle_study_mode();
    assert!(!app.study_mode);
    app.question_started -= Duration::from_secs(60);

    app.tick();
    assert!(matches!(app.feedback, Some((false, _))));
    assert_eq!(app.streak, 0);
}

#[test]
fn reveal_flashcard_shows_explanation_without_penalizing_streak() {
    let mut app = App::new();
    app.switch_topic(Topic::CloudTypes);
    app.streak = 3;

    app.reveal_flashcard();
    assert_eq!(app.streak, 3, "Revealing flashcard should not reset streak");

    match &app.feedback {
        Some((true, msg)) => {
            assert!(msg.starts_with("FLASHCARD:"));
            assert!(msg.contains(&app.scenario.explanation));
        }
        other => panic!("Expected positive flashcard feedback, got {:?}", other),
    }

    // Calling reveal_flashcard again while feedback is already shown should be a no-op
    let first_msg = app.feedback.clone();
    app.reveal_flashcard();
    assert_eq!(app.feedback, first_msg);
}

#[test]
fn glide_bounds_and_instrument_are_valid() {
    for _ in 0..100 {
        let g = Scenario::generate(Topic::Glide);
        // Altitudes 2,000..=10,000 ft AGL, glide ratios 6:1 (1.0x), 9:1 (1.5x), 12:1 (2.0x)
        // Min = 2 * 1.0 = 2 NM; Max = 10 * 2.0 = 20 NM
        assert!(g.answer >= 2 && g.answer <= 20, "Unexpected glide NM: {}", g.answer);
        assert_eq!(g.tolerance, 1);
    }

    let cone = instruments::render_glide_cone(6000, 9);
    assert_eq!(cone.len(), 4);
    assert!(cone[0].contains("6000") && cone[0].contains("9:1"));
}

#[test]
fn handle_action_dispatches_navigation_modes_and_input() {
    let mut app = App::new();
    assert_eq!(app.topic, Topic::OneInSixty);

    // Topic navigation actions
    app.handle_action(KeypadAction::NextTopic);
    assert_eq!(app.topic, Topic::Crosswind);
    app.handle_action(KeypadAction::PrevTopic);
    assert_eq!(app.topic, Topic::OneInSixty);

    // Toggle Study & Mix modes
    app.handle_action(KeypadAction::ToggleStudy);
    assert!(app.study_mode);
    app.handle_action(KeypadAction::ToggleStudy);
    assert!(!app.study_mode);

    app.handle_action(KeypadAction::ToggleMix);
    assert!(app.mix_mode);
    app.switch_topic(Topic::Glide);
    assert!(!app.mix_mode);

    // Digit entry, backspace, invalid character filtering, and Enter submission
    app.handle_action(KeypadAction::Char('9'));
    app.handle_action(KeypadAction::Char('x')); // Ignored
    assert_eq!(app.input, "9");

    app.handle_action(KeypadAction::Backspace);
    assert!(app.input.is_empty());

    for ch in app.scenario.answer.to_string().chars() {
        app.handle_action(KeypadAction::Char(ch));
    }
    app.handle_action(KeypadAction::Enter);
    assert_eq!(app.streak, 1);
    assert!(matches!(app.feedback, Some((true, _))));

    // Pressing Enter again advances to the next question
    app.handle_action(KeypadAction::Enter);
    assert!(app.feedback.is_none());
    assert!(app.input.is_empty());

    // RevealHint shows explanation without resetting streak
    app.handle_action(KeypadAction::RevealHint);
    assert_eq!(app.streak, 1);
    assert!(matches!(app.feedback, Some((true, _))));
}

#[test]
fn embedded_toml_banks_parse_and_cover_all_entries() {
    use std::collections::HashSet;

    // 1. Verify all 8 cloud types (codes 1..=8) load from data/cloud_types.toml
    let mut seen_clouds = HashSet::new();
    for _ in 0..200 {
        let s = Scenario::generate(Topic::CloudTypes);
        assert!(s.answer >= 1 && s.answer <= 8);
        assert_eq!(s.instrument_art.len(), 4);
        assert!(s.explanation.contains("ICING:") && s.explanation.contains("TURB:"));
        seen_clouds.insert(s.answer);
    }
    assert_eq!(seen_clouds.len(), 8, "All 8 cloud types should be reachable");

    // 2. Verify data/air_law.toml parses cleanly and includes Perth / Two Rocks rules
    let mut seen_questions = HashSet::new();
    let mut saw_two_rocks = false;
    for _ in 0..500 {
        let s = Scenario::generate(Topic::AirLaw);
        assert!(s.answer > 0);
        assert_eq!(s.tolerance, 0);
        assert_eq!(s.instrument_art.len(), 4);
        if s.explanation.contains("Two Rocks") {
            saw_two_rocks = true;
            assert_eq!(s.answer, 2000);
        }
        seen_questions.insert(s.question);
    }
    assert!(
        seen_questions.len() >= 25,
        "Expected all 31 Air Law + CPL rules to load, only saw {}",
        seen_questions.len()
    );
    assert!(saw_two_rocks, "Expected Two Rocks coastal step rule in air_law.toml");
}

#[test]
fn pnr_etp_bounds_and_instrument_are_valid() {
    for _ in 0..100 {
        let p = Scenario::generate(Topic::PnrEtp);
        assert!(p.answer >= 20 && p.answer <= 300, "Unexpected PNR/ETP NM: {}", p.answer);
        assert_eq!(p.tolerance, 1);
    }

    let plot = instruments::render_pnr_etp(120, 180, true);
    assert_eq!(plot.len(), 4);
    assert!(plot[0].contains("[ETP]") && plot[0].contains("120kt") && plot[0].contains("180kt"));
}

#[test]
fn loading_bounds_and_instrument_are_valid() {
    for _ in 0..100 {
        let l = Scenario::generate(Topic::Loading);
        assert!(l.answer >= 20 && l.answer <= 120, "Unexpected W&B value: {}", l.answer);
        assert_eq!(l.tolerance, 1);
    }

    let beam = instruments::render_cg_beam(1000, 2600, 80, true);
    assert_eq!(beam.len(), 4);
    assert!(beam[0].contains("1000") && beam[0].contains("2600"));
    assert!(beam[2].contains("80 kg") && beam[2].contains("AFT"));
}

#[test]
fn holds_bounds_and_instruments_are_valid() {
    let mut saw_entry = false;
    let mut saw_bank = false;

    for _ in 0..150 {
        let h = Scenario::generate(Topic::Holds);
        if h.tolerance == 0 {
            // Holding entry code: 1 = Direct, 2 = Teardrop, 3 = Parallel
            assert!(h.answer >= 1 && h.answer <= 3, "Unexpected hold entry code: {}", h.answer);
            saw_entry = true;
        } else {
            // Rate-1 bank angle: TAS 90..=220 kt -> (TAS / 10) + 7 = 16..=29 deg
            assert_eq!(h.tolerance, 1);
            assert!(h.answer >= 16 && h.answer <= 29, "Unexpected Rate-1 bank angle: {}", h.answer);
            saw_bank = true;
        }
    }

    assert!(saw_entry && saw_bank, "Expected both hold entry and Rate-1 bank scenarios");

    let right_hold = instruments::render_hold_racetrack(180, 270, true);
    assert_eq!(right_hold.len(), 4);
    assert!(right_hold[0].contains("R-Turn") && right_hold[2].contains("180°"));

    let left_hold = instruments::render_hold_racetrack(90, 45, false);
    assert_eq!(left_hold.len(), 4);
    assert!(left_hold[2].contains("L-Turn") && left_hold[0].contains("090°"));

    let bank_gauge = instruments::render_rate1_bank(130, 20);
    assert_eq!(bank_gauge.len(), 4);
    assert!(bank_gauge[1].contains("20°") && bank_gauge[2].contains("130 kt"));
}

#[test]
fn page_navigation_flips_between_tab_pages() {
    let mut app = App::new();
    assert_eq!(app.topic, Topic::OneInSixty); // Page 1 (index 0)

    app.handle_action(KeypadAction::NextPage);
    assert_eq!(app.topic, Topic::Drift); // Page 2 (index 8)

    app.handle_action(KeypadAction::PrevPage);
    assert_eq!(app.topic, Topic::OneInSixty); // Back to Page 1 (index 0)
}
