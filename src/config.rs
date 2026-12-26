use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameSettings {
    pub timeout: String,
    pub text_scale: String,
    pub rhythm_speed: String,
    pub freq: String,
    pub sound_enabled: String,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            timeout: "60".into(),
            text_scale: "60".into(),
            rhythm_speed: "2".into(),
            freq: "80.0".into(),
            sound_enabled: "false".into(),
        }
    }
}

impl GameSettings {
    pub const MAX_TEXT_SCALE: usize = 1000;

    pub fn timeout_value(&self) -> u64 {
        self.timeout.trim().parse().unwrap_or(60)
    }

    pub fn text_scale_value(&self) -> usize {
        self.text_scale
            .trim()
            .parse()
            .ok()
            .filter(|value| *value <= Self::MAX_TEXT_SCALE)
            .unwrap_or(60)
    }

    pub fn target_chars(&self) -> usize {
        self.text_scale_value().saturating_mul(5).max(40)
    }

    pub fn chars_for_duration(&self, timeout_secs: u64) -> usize {
        chars_for_duration(timeout_secs).max(self.target_chars())
    }

    pub fn rhythm_speed_value(&self) -> u8 {
        self.rhythm_speed.trim().parse().unwrap_or(2).clamp(1, 5)
    }

    pub fn freq_value(&self) -> f32 {
        self.freq
            .trim()
            .parse()
            .ok()
            .filter(|value: &f32| value.is_finite() && *value > 0.0)
            .unwrap_or(80.0)
    }

    pub fn sound_enabled_value(&self) -> bool {
        self.sound_enabled.trim().eq_ignore_ascii_case("true")
    }

    pub fn toggle_sound(&mut self) {
        self.sound_enabled = if self.sound_enabled_value() {
            "false".into()
        } else {
            "true".into()
        };
    }

    pub fn repair(&mut self) -> Vec<String> {
        let mut warnings = Vec::new();
        if self.timeout.trim().parse::<u64>().is_err() {
            warnings.push("Timeout must be an integer >= 0".into());
            self.timeout = "60".into();
        }
        if self
            .text_scale
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|value| *value <= Self::MAX_TEXT_SCALE)
            .is_none()
        {
            warnings.push(format!(
                "TextScale must be an integer from 0 to {}",
                Self::MAX_TEXT_SCALE
            ));
            self.text_scale = "60".into();
        }
        if !matches!(self.rhythm_speed.trim().parse::<u8>(), Ok(1..=5)) {
            warnings.push("RhythmSpeed must be an integer from 1 to 5".into());
            self.rhythm_speed = self.rhythm_speed_value().to_string();
        }
        if self
            .freq
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite() && *value > 0.0)
            .is_none()
        {
            warnings.push("Freq must be a positive finite number".into());
            self.freq = "80.0".into();
        }
        if !self.sound_enabled_value() && !self.sound_enabled.trim().eq_ignore_ascii_case("false") {
            warnings.push("SoundEnabled must be true or false".into());
            self.sound_enabled = "false".into();
        }
        warnings
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub game: GameSettings,
}

pub fn chars_for_duration(timeout_secs: u64) -> usize {
    if timeout_secs == 0 {
        return 300;
    }
    let minutes = timeout_secs as f64 / 60.0;
    // Allocate enough text for about 140 WPM plus a 25% buffer.
    ((minutes * 140.0 * 5.0 * 1.25).ceil() as usize).max(300)
}

pub fn config_dir() -> io::Result<PathBuf> {
    let base = dirs::config_dir().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "Could not find a config directory for this user",
        )
    })?;
    Ok(base.join("typing-master-pro"))
}

pub fn config_path() -> io::Result<PathBuf> {
    Ok(config_dir()?.join("config.json"))
}

pub fn history_path() -> io::Result<PathBuf> {
    Ok(config_dir()?.join("history.json"))
}

pub fn load_config() -> io::Result<(AppConfig, Vec<String>)> {
    let path = config_path()?;
    if !path.exists() {
        return Ok((AppConfig::default(), Vec::new()));
    }
    let raw = fs::read_to_string(&path)?;
    let mut config: AppConfig = serde_json::from_str(&raw).unwrap_or_default();
    let warnings = config.game.repair();
    Ok((config, warnings))
}

pub fn save_config(config: &AppConfig) -> io::Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir)?;
    let raw = serde_json::to_string_pretty(config)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(config_path()?, raw)
}

#[cfg(test)]
mod tests {
    use super::GameSettings;

    #[test]
    fn rhythm_speed_defaults_and_clamps() {
        let invalid = GameSettings {
            rhythm_speed: "nope".into(),
            ..GameSettings::default()
        };
        let high = GameSettings {
            rhythm_speed: "9".into(),
            ..GameSettings::default()
        };
        assert_eq!(invalid.rhythm_speed_value(), 2);
        assert_eq!(high.rhythm_speed_value(), 5);
    }

    #[test]
    fn target_chars_follow_text_scale() {
        let settings = GameSettings {
            text_scale: "20".into(),
            ..GameSettings::default()
        };
        assert_eq!(settings.target_chars(), 100);
    }

    #[test]
    fn duration_allocates_more_text_for_longer_sessions() {
        let two = super::chars_for_duration(120);
        let three = super::chars_for_duration(180);
        let five = super::chars_for_duration(300);
        assert!(two >= 1500);
        assert!(three > two);
        assert!(five > three);
        assert!(five >= 4000);
    }
}
