pub mod air_law;
pub mod cloud_types;
pub mod cloudbase;
pub mod crosswind;
pub mod density_alt;
pub mod drift;
pub mod fuel;
pub mod glide;
pub mod metar;
pub mod one_in_sixty;
pub mod tas;
pub mod tod;
pub mod tsd;
pub mod holds;
pub mod loading;
pub mod pnr_etp;

use crate::app::Topic;

pub struct Scenario {
    pub prompt_lines: Vec<String>,
    pub instrument_title: &'static str,
    pub instrument_art: Vec<String>,
    pub question: String,
    pub answer: i32,
    pub tolerance: i32,
    pub explanation: String,
}

impl Scenario {
    pub fn generate(topic: Topic) -> Self {
        match topic {
            Topic::OneInSixty => one_in_sixty::generate(),
            Topic::Crosswind => crosswind::generate(),
            Topic::DensityAlt => density_alt::generate(),
            Topic::Tod => tod::generate(),
            Topic::Fuel => fuel::generate(),
            Topic::Tsd => tsd::generate(),
            Topic::Tas => tas::generate(),
            Topic::CloudBase => cloudbase::generate(),
            Topic::Drift => drift::generate(),
            Topic::CloudTypes => cloud_types::generate(),
            Topic::Metar => metar::generate(),
            Topic::Glide => glide::generate(),
            Topic::AirLaw => air_law::generate(),
            Topic::PnrEtp => pnr_etp::generate(),
            Topic::Loading => loading::generate(),
            Topic::Holds => holds::generate(),
        }
    }
}
