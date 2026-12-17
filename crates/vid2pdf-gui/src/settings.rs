use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Storage key the settings are saved under.
const KEY: &str = "settings";

/// User settings persisted between launches.
///
/// Missing fields load as their defaults, so settings saved by an older version still load.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// ffmpeg location chosen by the user; `None` uses automatic detection.
    pub ffmpeg_location: Option<PathBuf>,
}

impl Settings {
    /// Load saved settings, or the defaults if there are none.
    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|s| eframe::get_value(s, KEY))
            .unwrap_or_default()
    }

    /// Save settings for the next launch.
    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, KEY, self);
    }
}
