use crate::drills::Scenario;
use rand::RngExt;

#[cfg(feature = "web")]
use ratatui::layout::Rect;

#[cfg(not(feature = "web"))]
use std::time::{Duration, Instant};

#[cfg(feature = "web")]
use web_time::{Duration, Instant};

#[cfg(feature = "web")]
#[derive(Copy, Clone, PartialEq)]
pub enum KeypadAction {
    Digit(char),
    Minus,
    Backspace,
    Enter,
    PrevTopic,
    NextTopic,
    ToggleMix,
}

#[derive(Copy, Clone, PartialEq)]
pub enum Topic {
    OneInSixty,
    Crosswind,
    DensityAlt,
    Tod,
    Fuel,
    Tsd,
    Tas,
    CloudBase,
    Drift,
    CloudTypes,
    Metar,
    Glide,
}

impl Topic {
    pub fn titles() -> Vec<&'static str> {
        vec![
            " [0] 1-in-60 ",
            " [1] X-Wind ",
            " [2] Density Alt ",
            " [3] 3:1 TOD ",
            " [4] Fuel ",
            " [5] ETA / TSD ",
            " [6] TAS ",
            " [7] Base ",
            " [8] Drift ",
            " [9] Cloud ",
            " [10] METAR ",
            " [11] Glide ",
        ]
    }

    pub fn index(&self) -> usize {
        match self {
            Topic::OneInSixty => 0,
            Topic::Crosswind => 1,
            Topic::DensityAlt => 2,
            Topic::Tod => 3,
            Topic::Fuel => 4,
            Topic::Tsd => 5,
            Topic::Tas => 6,
            Topic::CloudBase => 7,
            Topic::Drift => 8,
            Topic::CloudTypes => 9,
            Topic::Metar => 10,
            Topic::Glide => 11,
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Topic::OneInSixty => Topic::Crosswind,
            Topic::Crosswind => Topic::DensityAlt,
            Topic::DensityAlt => Topic::Tod,
            Topic::Tod => Topic::Fuel,
            Topic::Fuel => Topic::Tsd,
            Topic::Tsd => Topic::Tas,
            Topic::Tas => Topic::CloudBase,
            Topic::CloudBase => Topic::Drift,
            Topic::Drift => Topic::CloudTypes,
            Topic::CloudTypes => Topic::Metar,
            Topic::Metar => Topic::Glide,
            Topic::Glide => Topic::OneInSixty,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            Topic::OneInSixty => Topic::Glide,
            Topic::Crosswind => Topic::OneInSixty,
            Topic::DensityAlt => Topic::Crosswind,
            Topic::Tod => Topic::DensityAlt,
            Topic::Fuel => Topic::Tod,
            Topic::Tsd => Topic::Fuel,
            Topic::Tas => Topic::Tsd,
            Topic::CloudBase => Topic::Tas,
            Topic::Drift => Topic::CloudBase,
            Topic::CloudTypes => Topic::Drift,
            Topic::Metar => Topic::CloudTypes,
            Topic::Glide => Topic::Metar,
        }
    }

    pub fn random() -> Self {
        let mut rng = rand::rng();
        match rng.random_range(0..12) {
            0 => Topic::OneInSixty,
            1 => Topic::Crosswind,
            2 => Topic::DensityAlt,
            3 => Topic::Tod,
            4 => Topic::Fuel,
            5 => Topic::Tsd,
            6 => Topic::Tas,
            7 => Topic::CloudBase,
            8 => Topic::Drift,
            9 => Topic::CloudTypes,
            10 => Topic::Metar,
            _ => Topic::Glide,
        }
    }
}

pub struct App {
    pub topic: Topic,
    pub scenario: Scenario,
    pub input: String,
    pub feedback: Option<(bool, String)>,
    pub streak: u32,
    pub mix_mode: bool,
    pub study_mode: bool,
    pub started: bool,
    pub question_started: Instant,
    pub time_limit: Duration,
    #[cfg(feature = "web")]
    pub keypad_rects: Vec<(Rect, KeypadAction)>,
}

impl App {
    pub fn new() -> Self {
        let topic = Topic::OneInSixty;
        Self {
            topic,
            scenario: Scenario::generate(topic),
            input: String::new(),
            feedback: None,
            streak: 0,
            mix_mode: false,
            study_mode: false,
            started: false,
            question_started: Instant::now(),
            time_limit: Duration::from_secs(18),
            #[cfg(feature = "web")]
            keypad_rects: Vec::new(),
        }
    }

    fn adaptive_time_limit(&self) -> Duration {
        let secs = match self.streak {
            0..=2 => 18,
            3..=5 => 14,
            _ => 10,
        };
        Duration::from_secs(secs)
    }

    pub fn workload_label(&self) -> &'static str {
        match self.streak {
            0..=2 => "CRUISE (18s)",
            3..=5 => "TERMINAL (14s)",
            _ => "HIGH WORKLOAD (10s)",
        }
    }

    pub fn switch_topic(&mut self, topic: Topic) {
        self.mix_mode = false;
        self.topic = topic;
        self.scenario = Scenario::generate(topic);
        self.input.clear();
        self.feedback = None;
        self.time_limit = self.adaptive_time_limit();
        self.question_started = Instant::now();
    }

    pub fn toggle_mix_mode(&mut self) {
        self.mix_mode = !self.mix_mode;
        self.next_question();
    }

    pub fn next_question(&mut self) {
        if self.mix_mode {
            self.topic = Topic::random();
        }
        self.scenario = Scenario::generate(self.topic);
        self.input.clear();
        self.feedback = None;
        self.time_limit = self.adaptive_time_limit();
        self.question_started = Instant::now();
    }

    pub fn remaining_ratio(&self) -> f64 {
        if self.feedback.is_some() {
            return 0.0;
        }
        let elapsed = self.question_started.elapsed().as_secs_f64();
        let total = self.time_limit.as_secs_f64();
        ((total - elapsed) / total).clamp(0.0, 1.0)
    }

    pub fn remaining_secs(&self) -> f64 {
        let elapsed = self.question_started.elapsed().as_secs_f64();
        let total = self.time_limit.as_secs_f64();
        (total - elapsed).max(0.0)
    }

    pub fn toggle_study_mode(&mut self) {
        self.study_mode = !self.study_mode;
        self.question_started = Instant::now();
    }

    pub fn reveal_flashcard(&mut self) {
        if self.feedback.is_none() {
            self.feedback = Some((
                true,
                format!("FLASHCARD: {} | Press [Enter] for next", self.scenario.explanation),
            ));
        }
    }

    pub fn tick(&mut self) {
        if !self.started {
            self.started = true;
            self.question_started = Instant::now();
            return;
        }
        if self.study_mode {
            return;
        }
        if self.feedback.is_none() && self.question_started.elapsed() >= self.time_limit {
            self.streak = 0;
            self.feedback = Some((
                false,
                format!(
                    "TIME EXPIRED! ATC waiting. {} | Press [Enter] for next",
                    self.scenario.explanation
                ),
            ));
        }
    }

    pub fn push_char(&mut self, c: char) {
        if self.feedback.is_some() {
            self.next_question();
        }
        self.input.push(c);
    }

    pub fn pop_char(&mut self) {
        if self.feedback.is_none() {
            self.input.pop();
        }
    }

    pub fn press_enter(&mut self) {
        if self.feedback.is_some() {
            self.next_question();
        } else if !self.input.is_empty() {
            self.submit();
        }
    }

    pub fn submit(&mut self) {
        if let Ok(val) = self.input.trim().parse::<i32>() {
            let diff = (val - self.scenario.answer).abs();
            let took = self.question_started.elapsed().as_secs_f64();
            if diff <= self.scenario.tolerance {
                self.streak += 1;
                self.feedback = Some((
                    true,
                    format!(
                        "CORRECT in {:.1}s! {} | Press [Enter] for next",
                        took, self.scenario.explanation
                    ),
                ));
            } else {
                self.streak = 0;
                self.feedback = Some((
                    false,
                    format!("INCORRECT (You: {}). {}", val, self.scenario.explanation),
                ));
            }
        }
    }
}
