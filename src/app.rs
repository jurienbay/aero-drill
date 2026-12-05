use crate::drills::Scenario;
use rand::RngExt;

#[cfg(feature = "web")]
use ratatui::layout::Rect;

#[cfg(not(feature = "web"))]
use std::time::{Duration, Instant};

#[cfg(feature = "web")]
use web_time::{Duration, Instant};

#[derive(Copy, Clone, PartialEq)]
pub enum KeypadAction {
    Char(char),
    Backspace,
    Enter,
    PrevTopic,
    NextTopic,
    PrevPage,
    NextPage,
    ToggleMix,
    ToggleStudy,
    RevealHint,
}

pub const NUM_OF_TOPICS: usize = 16;
pub const PAGE_SIZE: usize = 8;

#[derive(Debug, Copy, Clone, PartialEq)]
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
    AirLaw,
    PnrEtp,
    Loading,
    Holds,
}

impl std::fmt::Display for Topic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, " [{}] {} ", self.index(), self.label())
    }
}

impl Topic {
    pub const ALL: [Topic; NUM_OF_TOPICS] = [
        Topic::OneInSixty,
        Topic::Crosswind,
        Topic::DensityAlt,
        Topic::Tod,
        Topic::Fuel,
        Topic::Tsd,
        Topic::Tas,
        Topic::CloudBase,
        Topic::Drift,
        Topic::CloudTypes,
        Topic::Metar,
        Topic::Glide,
        Topic::AirLaw,
        Topic::PnrEtp,
        Topic::Loading,
        Topic::Holds,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Topic::OneInSixty => "1-in-60",
            Topic::Crosswind => "X-Wind",
            Topic::DensityAlt => "Density Alt",
            Topic::Tod => "3:1 TOD",
            Topic::Fuel => "Fuel",
            Topic::Tsd => "ETA / TSD",
            Topic::Tas => "TAS",
            Topic::CloudBase => "Base",
            Topic::Drift => "Drift",
            Topic::CloudTypes => "Cloud",
            Topic::Metar => "METAR",
            Topic::Glide => "Glide",
            Topic::AirLaw => "Air Law",
            Topic::PnrEtp => "PNR/ETP",
            Topic::Loading => "W & B",
            Topic::Holds => "Holds",
        }
    }

    pub fn titles() -> Vec<String> {
        Self::ALL.iter().map(|t| t.to_string()).collect()
    }

    pub fn from_index(idx: usize) -> Option<Self> {
        Self::ALL.get(idx).copied()
    }

    pub fn index(&self) -> usize {
        Self::ALL.iter().position(|t| t == self).unwrap_or(0)
    }

    pub fn next(&self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(&self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn random() -> Self {
        let mut rng = rand::rng();
        Self::ALL[rng.random_range(0..Self::ALL.len())]
    }

    pub fn next_page(&self) -> Self {
        let total_pages = Self::ALL.len().div_ceil(PAGE_SIZE);
        let next_p = ((self.index() / PAGE_SIZE) + 1) % total_pages;
        Self::ALL[next_p * PAGE_SIZE]
    }

    pub fn prev_page(&self) -> Self {
        let total_pages = Self::ALL.len().div_ceil(PAGE_SIZE);
        let prev_p = ((self.index() / PAGE_SIZE) + total_pages - 1) % total_pages;
        Self::ALL[prev_p * PAGE_SIZE]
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
        self.next_question();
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
                format!(
                    "FLASHCARD: {} | Press [Enter] for next",
                    self.scenario.explanation
                ),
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

    pub fn handle_action(&mut self, action: KeypadAction) {
        match action {
            KeypadAction::Char(c) if c.is_ascii_digit() || c == '-' => self.push_char(c),
            KeypadAction::Backspace => self.pop_char(),
            KeypadAction::Enter => self.press_enter(),
            KeypadAction::PrevTopic => {
                let prev = self.topic.prev();
                self.switch_topic(prev);
            }
            KeypadAction::NextTopic => {
                let next = self.topic.next();
                self.switch_topic(next);
            }
            KeypadAction::ToggleMix => self.toggle_mix_mode(),
            KeypadAction::ToggleStudy => self.toggle_study_mode(),
            KeypadAction::RevealHint => self.reveal_flashcard(),
            KeypadAction::PrevPage => {
                let prev = self.topic.prev_page();
                self.switch_topic(prev);
            }
            KeypadAction::NextPage => {
                let next = self.topic.next_page();
                self.switch_topic(next);
            }
            _ => {}
        }
    }
}
