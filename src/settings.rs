use crate::coordinates::Coordinate;
use serde::Deserialize;
use std::{fs, path::Path};
use toml;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameSettings {
    pub bounds: Coordinate,
    pub natter_init_length: usize,
    pub grid_size: u8,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub screen_offset: (u32, u32),
    pub refresh_rate: u8,
    pub game_settings: GameSettings,
}

impl Settings {
    pub fn load(path: impl AsRef<Path>) -> Self {
        let input = fs::read_to_string(path).expect("Reading settings file failed.");
        toml::from_str(&input).expect("Parsing settings file failed.")
    }
}
