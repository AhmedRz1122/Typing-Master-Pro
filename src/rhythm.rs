use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Judgement {
    Hit,
    Ok,
    Miss,
}

impl Judgement {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hit => "Hit",
            Self::Ok => "OK",
            Self::Miss => "Miss",
        }
    }
}

#[derive(Debug, Clone)]
struct Note {
    ch: char,
    judged: bool,
}

#[derive(Debug, Clone)]
pub struct RhythmSession {
    notes: Vec<Note>,
    started_at: Instant,
    speed: f64,
    pub hit: usize,
    pub ok: usize,
    pub miss: usize,
    pub combo: usize,
    pub max_combo: usize,
    pub last: Option<Judgement>,
    pub typed: usize,
    pub correct: usize,
}

#[derive(Debug, Clone)]
pub struct RhythmResult {
    pub typed: usize,
    pub correct: usize,
    pub hit: usize,
    pub ok: usize,
    pub miss: usize,
    pub accuracy: f64,
    pub max_combo: usize,
}

impl RhythmSession {
    pub fn new(text: String, speed: u8) -> Self {
        let notes = text
            .chars()
            .map(|ch| Note {
                ch,
                judged: ch == ' ',
            })
            .collect();
        Self {
            notes,
            started_at: Instant::now(),
            speed: f64::from(speed.max(1)),
            hit: 0,
            ok: 0,
            miss: 0,
            combo: 0,
            max_combo: 0,
            last: None,
            typed: 0,
            correct: 0,
        }
    }

    pub fn finished(&self) -> bool {
        self.notes.iter().all(|note| note.judged)
    }

    pub fn tick(&mut self) {
        let offset = self.offset();
        for (index, note) in self.notes.iter_mut().enumerate() {
            if note.judged || note.ch == ' ' {
                continue;
            }
            let column = index as f64 - offset;
            if column < -1.6 {
                note.judged = true;
                self.miss += 1;
                self.combo = 0;
                self.last = Some(Judgement::Miss);
            }
        }
    }

    pub fn type_char(&mut self, ch: char) {
        if ch == ' ' || self.finished() {
            return;
        }
        self.typed += 1;
        let offset = self.offset();
        let mut best: Option<(usize, f64)> = None;
        for (index, note) in self.notes.iter().enumerate() {
            if note.judged || note.ch == ' ' {
                continue;
            }
            let distance = (index as f64 - offset).abs();
            if distance <= 2.2 && best.is_none_or(|(_, best_distance)| distance < best_distance) {
                best = Some((index, distance));
            }
        }

        let Some((index, distance)) = best else {
            self.miss += 1;
            self.combo = 0;
            self.last = Some(Judgement::Miss);
            return;
        };

        let expected = self.notes[index].ch;
        self.notes[index].judged = true;
        if ch == expected && distance <= 0.55 {
            self.hit += 1;
            self.correct += 1;
            self.bump_combo();
            self.last = Some(Judgement::Hit);
        } else if ch == expected && distance <= 1.5 {
            self.ok += 1;
            self.correct += 1;
            self.bump_combo();
            self.last = Some(Judgement::Ok);
        } else {
            self.miss += 1;
            self.combo = 0;
            self.last = Some(Judgement::Miss);
        }
    }

    pub fn visible_chars(&self, width: usize, hit_col: usize) -> Vec<(i32, char, bool)> {
        let offset = self.offset();
        let mut visible = Vec::new();
        for (index, note) in self.notes.iter().enumerate() {
            let column = hit_col as f64 + (index as f64 - offset);
            if column >= -1.0 && column < width as f64 {
                visible.push((column.round() as i32, note.ch, note.judged));
            }
        }
        visible
    }

    pub fn result(&self) -> RhythmResult {
        let judged = self.hit + self.ok + self.miss;
        let accuracy = if judged == 0 {
            100.0
        } else {
            ((self.hit + self.ok) as f64 / judged as f64) * 100.0
        };
        RhythmResult {
            typed: self.typed,
            correct: self.correct,
            hit: self.hit,
            ok: self.ok,
            miss: self.miss,
            accuracy,
            max_combo: self.max_combo,
        }
    }

    fn offset(&self) -> f64 {
        self.started_at.elapsed().as_secs_f64() * self.speed
    }

    fn bump_combo(&mut self) {
        self.combo += 1;
        self.max_combo = self.max_combo.max(self.combo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_are_prejudged_gaps() {
        let session = RhythmSession::new("a b".into(), 2);
        assert!(!session.finished());
        assert_eq!(session.notes.iter().filter(|note| note.judged).count(), 1);
    }
}
