use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::history_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: u64,
    pub wpm: f64,
    pub accuracy: f64,
    pub misses: usize,
    pub typed: usize,
    pub elapsed_secs: f64,
    pub source: String,
    pub missed_chars: HashMap<String, usize>,
}

#[derive(Debug, Clone, Default)]
pub struct HistoryStats {
    pub runs: usize,
    pub best_wpm: f64,
    pub avg_wpm: f64,
    pub avg_accuracy: f64,
    pub recent_wpm: Vec<f64>,
    pub frequent_misses: Vec<(char, usize)>,
}

pub fn load_history() -> io::Result<Vec<HistoryEntry>> {
    let path = history_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let entries = serde_json::from_str(&raw).unwrap_or_default();
    Ok(entries)
}

pub fn save_history(entries: &[HistoryEntry]) -> io::Result<()> {
    let path = history_path()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let raw = serde_json::to_string_pretty(entries)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(path, raw)
}

pub fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub fn summarize(entries: &[HistoryEntry]) -> HistoryStats {
    if entries.is_empty() {
        return HistoryStats::default();
    }
    let runs = entries.len();
    let best_wpm = entries
        .iter()
        .map(|entry| entry.wpm)
        .fold(0.0_f64, f64::max);
    let avg_wpm = entries.iter().map(|entry| entry.wpm).sum::<f64>() / runs as f64;
    let avg_accuracy = entries.iter().map(|entry| entry.accuracy).sum::<f64>() / runs as f64;
    let recent_wpm = entries
        .iter()
        .rev()
        .take(10)
        .map(|entry| entry.wpm)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let mut miss_counts: HashMap<char, usize> = HashMap::new();
    for entry in entries {
        for (key, count) in &entry.missed_chars {
            if let Some(ch) = key.chars().next() {
                *miss_counts.entry(ch).or_insert(0) += count;
            }
        }
    }
    let mut frequent_misses: Vec<(char, usize)> = miss_counts.into_iter().collect();
    frequent_misses.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    frequent_misses.truncate(8);

    HistoryStats {
        runs,
        best_wpm,
        avg_wpm,
        avg_accuracy,
        recent_wpm,
        frequent_misses,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_computes_best_and_average() {
        let entries = vec![
            HistoryEntry {
                timestamp: 1,
                wpm: 40.0,
                accuracy: 90.0,
                misses: 2,
                typed: 20,
                elapsed_secs: 10.0,
                source: "Mixed".into(),
                missed_chars: HashMap::from([("#".into(), 2)]),
            },
            HistoryEntry {
                timestamp: 2,
                wpm: 60.0,
                accuracy: 100.0,
                misses: 0,
                typed: 30,
                elapsed_secs: 12.0,
                source: "Words".into(),
                missed_chars: HashMap::new(),
            },
        ];
        let stats = summarize(&entries);
        assert_eq!(stats.runs, 2);
        assert_eq!(stats.best_wpm, 60.0);
        assert_eq!(stats.avg_wpm, 50.0);
        assert_eq!(stats.frequent_misses, vec![('#', 2)]);
    }
}
