use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct TypingSession {
    pub target: Vec<char>,
    pub typed: Vec<char>,
    pub misses: usize,
    pub missed_chars: HashMap<char, usize>,
    pub started_at: Option<Instant>,
    pub practice: bool,
    pub timeout_secs: u64,
    pub source: String,
    pub wpm_samples: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct SessionResult {
    pub typed: usize,
    pub misses: usize,
    pub wpm: f64,
    pub accuracy: f64,
    pub elapsed_secs: f64,
    pub source: String,
    pub practice: bool,
    pub wpm_samples: Vec<f64>,
    pub missed_chars: HashMap<char, usize>,
}

impl TypingSession {
    pub fn new(text: String, practice: bool, timeout_secs: u64, source: String) -> Self {
        Self {
            target: text.chars().collect(),
            typed: Vec::new(),
            misses: 0,
            missed_chars: HashMap::new(),
            started_at: None,
            practice,
            timeout_secs,
            source,
            wpm_samples: Vec::new(),
        }
    }

    pub fn finished(&self) -> bool {
        self.typed.len() >= self.target.len() || self.timed_out()
    }

    pub fn timed_out(&self) -> bool {
        if self.timeout_secs == 0 {
            return false;
        }
        self.elapsed_secs() >= self.timeout_secs as f64
    }

    pub fn remaining_secs(&self) -> Option<u64> {
        if self.timeout_secs == 0 {
            return None;
        }
        let elapsed = self.elapsed_secs() as u64;
        Some(self.timeout_secs.saturating_sub(elapsed))
    }

    pub fn elapsed_secs(&self) -> f64 {
        self.started_at
            .map(|start| start.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn type_char(&mut self, ch: char) {
        if self.finished() {
            return;
        }
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }
        let Some(expected) = self.target.get(self.typed.len()).copied() else {
            return;
        };
        if ch == expected {
            self.typed.push(ch);
        } else {
            self.misses += 1;
            *self.missed_chars.entry(expected).or_insert(0) += 1;
            if !self.practice {
                self.typed.push(ch);
            }
        }
        self.record_wpm_sample();
    }

    pub fn backspace(&mut self) {
        if let Some(removed) = self.typed.pop() {
            if let Some(expected) = self.target.get(self.typed.len()).copied() {
                if removed != expected {
                    self.misses = self.misses.saturating_sub(1);
                    if let Some(count) = self.missed_chars.get_mut(&expected) {
                        *count = count.saturating_sub(1);
                        if *count == 0 {
                            self.missed_chars.remove(&expected);
                        }
                    }
                }
            }
        }
    }

    pub fn tick(&mut self) {
        if self.started_at.is_some() {
            self.record_wpm_sample();
        }
    }

    pub fn wpm(&self) -> f64 {
        if self.practice {
            calculate_wpm(self.typed.len(), 0, self.elapsed_secs())
        } else {
            calculate_wpm(self.typed.len(), self.misses, self.elapsed_secs())
        }
    }

    pub fn accuracy(&self) -> f64 {
        if self.practice {
            calculate_accuracy(self.typed.len() + self.misses, self.misses)
        } else {
            calculate_accuracy(self.typed.len(), self.misses)
        }
    }

    pub fn result(&self) -> SessionResult {
        SessionResult {
            typed: self.typed.len(),
            misses: self.misses,
            wpm: self.wpm(),
            accuracy: self.accuracy(),
            elapsed_secs: self.elapsed_secs(),
            source: self.source.clone(),
            practice: self.practice,
            wpm_samples: self.wpm_samples.clone(),
            missed_chars: self.missed_chars.clone(),
        }
    }

    fn record_wpm_sample(&mut self) {
        let wpm = self.wpm();
        if self
            .wpm_samples
            .last()
            .is_none_or(|last| (wpm - last).abs() >= 0.5)
        {
            self.wpm_samples.push(wpm);
        }
        if self.wpm_samples.len() > 300 {
            self.wpm_samples.remove(0);
        }
    }
}

pub fn calculate_wpm(typed: usize, misses: usize, elapsed_secs: f64) -> f64 {
    if elapsed_secs <= 0.0 {
        return 0.0;
    }
    let correct = typed.saturating_sub(misses) as f64;
    (correct / 5.0) / (elapsed_secs / 60.0)
}

pub fn calculate_accuracy(typed: usize, misses: usize) -> f64 {
    if typed == 0 {
        return 100.0;
    }
    let correct = typed.saturating_sub(misses) as f64;
    (correct / typed as f64) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_mode_advances_on_mistake() {
        let mut session = TypingSession::new("ab".into(), false, 0, "Words".into());
        session.type_char('x');
        assert_eq!(session.typed, vec!['x']);
        assert_eq!(session.misses, 1);
    }

    #[test]
    fn practice_mode_waits_for_correct_key() {
        let mut session = TypingSession::new("ab".into(), true, 0, "Practice".into());
        session.type_char('x');
        assert!(session.typed.is_empty());
        assert_eq!(session.misses, 1);
        session.type_char('a');
        assert_eq!(session.typed, vec!['a']);
    }

    #[test]
    fn wpm_uses_correct_chars() {
        let wpm = calculate_wpm(50, 0, 60.0);
        assert!((wpm - 10.0).abs() < f64::EPSILON);
    }
}
