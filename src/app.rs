use crate::config::{AppConfig, GameSettings, save_config};
use crate::generate::{ContentMode, generate_text};
use crate::history::{HistoryEntry, now_timestamp, save_history};
use crate::rhythm::{RhythmResult, RhythmSession};
use crate::session::{SessionResult, TypingSession};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Duration,
    Config,
    Typing,
    Rhythm,
    Result,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    PlayMixed,
    PlayWords,
    PlayNumbers,
    PlaySymbols,
    PlayDifficult,
    Rhythm,
    Practice,
    Stats,
    Config,
}

impl MenuItem {
    pub const ALL: [Self; 9] = [
        Self::PlayMixed,
        Self::PlayWords,
        Self::PlayNumbers,
        Self::PlaySymbols,
        Self::PlayDifficult,
        Self::Rhythm,
        Self::Practice,
        Self::Stats,
        Self::Config,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::PlayMixed => "Play Mixed Challenge",
            Self::PlayWords => "Play Words",
            Self::PlayNumbers => "Play Numbers",
            Self::PlaySymbols => "Play Symbols",
            Self::PlayDifficult => "Play Difficult Words",
            Self::Rhythm => "Rhythm Mode",
            Self::Practice => "Practice Mode",
            Self::Stats => "Stats",
            Self::Config => "Config",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurationChoice {
    TwoMinutes,
    ThreeMinutes,
    FiveMinutes,
}

impl DurationChoice {
    pub const ALL: [Self; 3] = [Self::TwoMinutes, Self::ThreeMinutes, Self::FiveMinutes];

    pub fn label(self) -> &'static str {
        match self {
            Self::TwoMinutes => "2 minutes",
            Self::ThreeMinutes => "3 minutes",
            Self::FiveMinutes => "5 minutes",
        }
    }

    pub fn seconds(self) -> u64 {
        match self {
            Self::TwoMinutes => 120,
            Self::ThreeMinutes => 180,
            Self::FiveMinutes => 300,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigField {
    Timeout,
    TextScale,
    RhythmSpeed,
    Freq,
    SoundEnabled,
}

impl ConfigField {
    pub const ALL: [Self; 5] = [
        Self::Timeout,
        Self::TextScale,
        Self::RhythmSpeed,
        Self::Freq,
        Self::SoundEnabled,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Timeout => "Timeout",
            Self::TextScale => "TextScale",
            Self::RhythmSpeed => "RhythmSpeed",
            Self::Freq => "Freq",
            Self::SoundEnabled => "SoundEnabled",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Typing(SessionResult),
    Rhythm(RhythmResult),
}

pub struct App {
    pub screen: Screen,
    pub menu_index: usize,
    pub show_help: bool,
    pub show_stats: bool,
    pub config: AppConfig,
    pub draft: GameSettings,
    pub config_index: usize,
    pub config_cursor: usize,
    pub history: Vec<HistoryEntry>,
    pub pending_mode: ContentMode,
    pub pending_practice: bool,
    pub duration_index: usize,
    pub typing: Option<TypingSession>,
    pub rhythm: Option<RhythmSession>,
    pub outcome: Option<Outcome>,
    pub status: Option<String>,
    pub should_quit: bool,
}

impl App {
    pub fn new(config: AppConfig, history: Vec<HistoryEntry>) -> Self {
        Self {
            screen: Screen::Menu,
            menu_index: 0,
            show_help: false,
            show_stats: false,
            draft: config.game.clone(),
            config,
            config_index: 0,
            config_cursor: 0,
            history,
            pending_mode: ContentMode::Mixed,
            pending_practice: false,
            duration_index: 0,
            typing: None,
            rhythm: None,
            outcome: None,
            status: None,
            should_quit: false,
        }
    }

    pub fn selected_menu(&self) -> MenuItem {
        MenuItem::ALL[self.menu_index.min(MenuItem::ALL.len() - 1)]
    }

    pub fn move_menu(&mut self, delta: isize) {
        let len = MenuItem::ALL.len() as isize;
        let next = (self.menu_index as isize + delta).rem_euclid(len);
        self.menu_index = next as usize;
    }

    pub fn activate_menu(&mut self) {
        match self.selected_menu() {
            MenuItem::PlayMixed => self.open_duration(ContentMode::Mixed, false),
            MenuItem::PlayWords => self.open_duration(ContentMode::Words, false),
            MenuItem::PlayNumbers => self.open_duration(ContentMode::Numbers, false),
            MenuItem::PlaySymbols => self.open_duration(ContentMode::Symbols, false),
            MenuItem::PlayDifficult => self.open_duration(ContentMode::Difficult, false),
            MenuItem::Rhythm => self.start_rhythm(),
            MenuItem::Practice => self.open_duration(ContentMode::Mixed, true),
            MenuItem::Stats => self.show_stats = true,
            MenuItem::Config => self.open_config(),
        }
    }

    pub fn open_duration(&mut self, mode: ContentMode, practice: bool) {
        self.pending_mode = mode;
        self.pending_practice = practice;
        self.duration_index = match self.config.game.timeout_value() {
            0..=150 => 0,
            151..=240 => 1,
            _ => 2,
        };
        self.screen = Screen::Duration;
        self.status = None;
    }

    pub fn selected_duration(&self) -> DurationChoice {
        DurationChoice::ALL[self.duration_index.min(DurationChoice::ALL.len() - 1)]
    }

    pub fn move_duration(&mut self, delta: isize) {
        let len = DurationChoice::ALL.len() as isize;
        let next = (self.duration_index as isize + delta).rem_euclid(len);
        self.duration_index = next as usize;
    }

    pub fn confirm_duration(&mut self) {
        let timeout = self.selected_duration().seconds();
        self.start_typing(self.pending_mode, self.pending_practice, timeout);
    }

    pub fn start_typing(&mut self, mode: ContentMode, practice: bool, timeout_secs: u64) {
        let text = generate_text(mode, self.config.game.chars_for_duration(timeout_secs));
        let minutes = timeout_secs / 60;
        let source = if practice {
            format!("Practice / {} / {minutes} min", mode.label())
        } else {
            format!("{} / {minutes} min", mode.label())
        };
        self.typing = Some(TypingSession::new(text, practice, timeout_secs, source));
        self.rhythm = None;
        self.outcome = None;
        self.screen = Screen::Typing;
        self.status = None;
    }

    pub fn start_rhythm(&mut self) {
        let text = generate_text(ContentMode::Mixed, self.config.game.chars_for_duration(180));
        self.rhythm = Some(RhythmSession::new(
            text,
            self.config.game.rhythm_speed_value(),
        ));
        self.typing = None;
        self.outcome = None;
        self.screen = Screen::Rhythm;
        self.status = None;
    }

    pub fn open_config(&mut self) {
        self.draft = self.config.game.clone();
        self.config_index = 0;
        self.config_cursor = self.current_field_value().chars().count();
        self.screen = Screen::Config;
    }

    pub fn current_field(&self) -> ConfigField {
        ConfigField::ALL[self.config_index.min(ConfigField::ALL.len() - 1)]
    }

    pub fn current_field_value(&self) -> String {
        field_value(&self.draft, self.current_field())
    }

    pub fn move_config(&mut self, delta: isize) {
        let len = ConfigField::ALL.len() as isize;
        let next = (self.config_index as isize + delta).rem_euclid(len);
        self.config_index = next as usize;
        self.config_cursor = self.current_field_value().chars().count();
    }

    pub fn insert_config_char(&mut self, ch: char) {
        if self.current_field() == ConfigField::SoundEnabled {
            return;
        }
        let mut value = self.current_field_value();
        let cursor = self.config_cursor.min(value.chars().count());
        let mut chars: Vec<char> = value.chars().collect();
        chars.insert(cursor, ch);
        value = chars.into_iter().collect();
        let field = self.current_field();
        set_field_value(&mut self.draft, field, value);
        self.config_cursor = cursor + 1;
    }

    pub fn backspace_config(&mut self) {
        if self.current_field() == ConfigField::SoundEnabled {
            return;
        }
        let mut chars: Vec<char> = self.current_field_value().chars().collect();
        if self.config_cursor == 0 || chars.is_empty() {
            return;
        }
        chars.remove(self.config_cursor - 1);
        let field = self.current_field();
        set_field_value(&mut self.draft, field, chars.into_iter().collect());
        self.config_cursor -= 1;
    }

    pub fn move_config_cursor(&mut self, delta: isize) {
        let len = self.current_field_value().chars().count() as isize;
        let next = (self.config_cursor as isize + delta).clamp(0, len);
        self.config_cursor = next as usize;
    }

    pub fn save_draft_config(&mut self) {
        let warnings = self.draft.repair();
        self.config.game = self.draft.clone();
        match save_config(&self.config) {
            Ok(()) => {
                self.status = if warnings.is_empty() {
                    Some("Configuration saved.".into())
                } else {
                    Some(format!("Saved with repairs: {}", warnings.join(" / ")))
                };
            }
            Err(err) => self.status = Some(format!("Failed to save config: {err}")),
        }
        self.screen = Screen::Menu;
    }

    pub fn finish_typing_if_needed(&mut self) {
        let Some(session) = self.typing.as_mut() else {
            return;
        };
        session.tick();
        if !session.finished() {
            return;
        }
        let result = session.result();
        if !result.practice {
            let entry = HistoryEntry {
                timestamp: now_timestamp(),
                wpm: result.wpm,
                accuracy: result.accuracy,
                misses: result.misses,
                typed: result.typed,
                elapsed_secs: result.elapsed_secs,
                source: result.source.clone(),
                missed_chars: result
                    .missed_chars
                    .iter()
                    .map(|(ch, count)| (ch.to_string(), *count))
                    .collect(),
            };
            self.history.push(entry);
            if let Err(err) = save_history(&self.history) {
                self.status = Some(format!("Failed to save history: {err}"));
            }
        }
        self.outcome = Some(Outcome::Typing(result));
        self.typing = None;
        self.screen = Screen::Result;
    }

    pub fn finish_rhythm_if_needed(&mut self) {
        let Some(session) = self.rhythm.as_mut() else {
            return;
        };
        session.tick();
        if !session.finished() {
            return;
        }
        self.outcome = Some(Outcome::Rhythm(session.result()));
        self.rhythm = None;
        self.screen = Screen::Result;
    }

    pub fn return_to_menu(&mut self) {
        self.screen = Screen::Menu;
        self.typing = None;
        self.rhythm = None;
        self.outcome = None;
        self.show_help = false;
        self.show_stats = false;
    }
}

fn field_value(settings: &GameSettings, field: ConfigField) -> String {
    match field {
        ConfigField::Timeout => settings.timeout.clone(),
        ConfigField::TextScale => settings.text_scale.clone(),
        ConfigField::RhythmSpeed => settings.rhythm_speed.clone(),
        ConfigField::Freq => settings.freq.clone(),
        ConfigField::SoundEnabled => settings.sound_enabled.clone(),
    }
}

fn set_field_value(settings: &mut GameSettings, field: ConfigField, value: String) {
    match field {
        ConfigField::Timeout => settings.timeout = value,
        ConfigField::TextScale => settings.text_scale = value,
        ConfigField::RhythmSpeed => settings.rhythm_speed = value,
        ConfigField::Freq => settings.freq = value,
        ConfigField::SoundEnabled => settings.sound_enabled = value,
    }
}
