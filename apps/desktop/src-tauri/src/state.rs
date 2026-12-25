use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LumenSettings {
    pub enabled: bool,
    pub paused_until: Option<u64>,
    pub theme: String,
    pub mode: String,
    pub intensity: f64,
    pub glow: f64,
    pub thickness: f64,
    pub animation_speed: f64,
    pub sensitivity: f64,
    pub performance: String,
    pub run_in_background: bool,
    pub start_with_system: bool,
    pub auto_enable_on_audio: bool,
    pub pause_when_fullscreen: bool,
    pub pause_when_battery_low: bool,
}

impl Default for LumenSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            paused_until: None,
            theme: "cyberpunk".to_string(),
            mode: "reactive".to_string(),
            intensity: 0.78,
            glow: 0.72,
            thickness: 0.44,
            animation_speed: 0.64,
            sensitivity: 0.78,
            performance: "balanced".to_string(),
            run_in_background: true,
            start_with_system: false,
            auto_enable_on_audio: true,
            pause_when_fullscreen: false,
            pause_when_battery_low: false,
        }
    }
}

#[derive(Default)]
pub struct AppState {
    settings: Mutex<LumenSettings>,
}

impl AppState {
    pub fn settings(&self) -> LumenSettings {
        self.settings.lock().clone()
    }

    pub fn set_settings(&self, settings: LumenSettings) {
        *self.settings.lock() = settings;
    }
}
