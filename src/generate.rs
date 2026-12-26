use rand::RngExt;
use rand::prelude::IndexedRandom;
use rand::rng;

use crate::difficult::{DIFFICULT_TEMPLATES, FIELD_TERMS, MEDICINES, ORGANISMS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentMode {
    Words,
    Numbers,
    Symbols,
    Mixed,
    Difficult,
}

impl ContentMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Words => "Words",
            Self::Numbers => "Numbers",
            Self::Symbols => "Symbols",
            Self::Mixed => "Mixed",
            Self::Difficult => "Difficult",
        }
    }
}

const WORDS: &[&str] = &[
    "about",
    "after",
    "again",
    "always",
    "another",
    "around",
    "because",
    "before",
    "better",
    "between",
    "change",
    "city",
    "close",
    "company",
    "could",
    "country",
    "course",
    "during",
    "early",
    "every",
    "family",
    "first",
    "follow",
    "found",
    "friend",
    "general",
    "great",
    "group",
    "hand",
    "help",
    "house",
    "important",
    "interest",
    "keep",
    "large",
    "later",
    "learn",
    "letter",
    "light",
    "little",
    "local",
    "might",
    "money",
    "month",
    "morning",
    "never",
    "night",
    "number",
    "often",
    "order",
    "other",
    "paper",
    "people",
    "place",
    "point",
    "power",
    "problem",
    "program",
    "public",
    "question",
    "quick",
    "quite",
    "ready",
    "really",
    "right",
    "school",
    "second",
    "service",
    "should",
    "small",
    "social",
    "sound",
    "still",
    "story",
    "study",
    "system",
    "table",
    "their",
    "there",
    "these",
    "thing",
    "think",
    "those",
    "three",
    "through",
    "today",
    "together",
    "under",
    "until",
    "water",
    "where",
    "which",
    "while",
    "white",
    "whole",
    "world",
    "would",
    "write",
    "young",
    "account",
    "action",
    "address",
    "amount",
    "answer",
    "balance",
    "button",
    "camera",
    "center",
    "chance",
    "client",
    "column",
    "common",
    "control",
    "create",
    "credit",
    "current",
    "custom",
    "device",
    "direct",
    "driver",
    "effect",
    "energy",
    "engine",
    "error",
    "event",
    "factor",
    "figure",
    "filter",
    "folder",
    "format",
    "future",
    "global",
    "ground",
    "growth",
    "health",
    "history",
    "image",
    "include",
    "index",
    "input",
    "inside",
    "issue",
    "item",
    "journal",
    "keyboard",
    "language",
    "layout",
    "level",
    "library",
    "limit",
    "listen",
    "market",
    "master",
    "matrix",
    "memory",
    "method",
    "middle",
    "minute",
    "mobile",
    "model",
    "module",
    "moment",
    "motion",
    "native",
    "nature",
    "network",
    "object",
    "office",
    "online",
    "option",
    "output",
    "packet",
    "parent",
    "pattern",
    "period",
    "player",
    "policy",
    "portal",
    "practice",
    "press",
    "price",
    "print",
    "process",
    "product",
    "profile",
    "project",
    "prompt",
    "protect",
    "provide",
    "quality",
    "random",
    "range",
    "reason",
    "record",
    "region",
    "report",
    "result",
    "return",
    "review",
    "screen",
    "search",
    "season",
    "secure",
    "select",
    "server",
    "session",
    "signal",
    "simple",
    "single",
    "skill",
    "source",
    "space",
    "speed",
    "spirit",
    "spring",
    "square",
    "stable",
    "staff",
    "stage",
    "start",
    "state",
    "status",
    "stock",
    "store",
    "street",
    "string",
    "strong",
    "student",
    "style",
    "subject",
    "success",
    "summer",
    "supply",
    "support",
    "surface",
    "switch",
    "symbol",
    "target",
    "teacher",
    "ticket",
    "title",
    "token",
    "travel",
    "trend",
    "trial",
    "trust",
    "tunnel",
    "type",
    "unique",
    "update",
    "useful",
    "value",
    "vector",
    "vendor",
    "version",
    "video",
    "village",
    "volume",
    "window",
    "winter",
    "worker",
    "yellow",
    "zero",
];

const SYMBOLS: &[char] = &[
    '!', '@', '#', '$', '%', '^', '&', '*', '(', ')', '-', '_', '=', '+', '[', ']', '{', '}', '|',
    ';', ':', '\'', '"', ',', '.', '<', '>', '?', '/', '\\', '`', '~',
];

const MIXED_TEMPLATES: &[&str] = &[
    "Invoice #{id}: pay ${amount} by {date} (tax {pct}%).",
    "User {user} logged in from 192.168.{a}.{b} at {hour}:{min}:{sec}.",
    "Commit {hash} fixed bug #{id} in src/main.rs.",
    "Call +1-{a}{b}{c}-{d}{e}{f}-{g}{h}{i}{j} or email {user}@mail.test.",
    "Array[{n}] = {{x: {a}, y: {b}, flag: true}};",
    "Path: C:\\Users\\{user}\\Docs\\report_{id}.pdf",
    "Query: SELECT * FROM orders WHERE total >= {amount} AND status != 'void';",
    "Score {n}/100 | accuracy {pct}% | WPM {wpm} | rank #{rank}",
    "if (count >= {n} && ready) {{ total += {amount}; }}",
    "Ticket {id}-{hash}: reboot node-{n} after {hour}:00 UTC.",
    "Price dropped from ${amount} to ${amount2} (-{pct}%).",
    "JSON {{\"id\":{id},\"ok\":true,\"tags\":[\"{user}\",\"pro\"]}}",
    "Meet @ {hour}:{min} in room {n}B; bring ID #{id}.",
    "chmod 755 ./bin/typing-master-pro && ./typing-master-pro",
    "Error 0x{hash}: retry in {n}s; code={code}.",
];

pub fn generate_text(mode: ContentMode, target_chars: usize) -> String {
    let target = target_chars.max(40);
    let mut rng = rng();
    let mut text = match mode {
        ContentMode::Words => generate_words(&mut rng, target),
        ContentMode::Numbers => generate_numbers(&mut rng, target),
        ContentMode::Symbols => generate_symbols(&mut rng, target),
        ContentMode::Mixed => generate_mixed(&mut rng, target),
        ContentMode::Difficult => generate_difficult(&mut rng, target),
    };
    if text.chars().count() > target {
        text = text.chars().take(target).collect();
        if let Some(index) = text.rfind(' ') {
            text.truncate(index);
        }
        text = text.trim_end().to_string();
    }
    if text.is_empty() {
        text = "Practice typing with words, numbers, and symbols.".to_string();
    }
    text
}

fn generate_words(rng: &mut impl RngExt, target: usize) -> String {
    let mut parts = Vec::new();
    let mut len = 0;
    while len < target {
        let sentence_len = rng.random_range(6..14);
        let mut sentence = Vec::new();
        for i in 0..sentence_len {
            let word = WORDS.choose(rng).copied().unwrap_or("type");
            if i == 0 {
                sentence.push(capitalize(word));
            } else {
                sentence.push(word.to_string());
            }
        }
        let ending = ['.', '!', '?'][rng.random_range(0..3)];
        let mut built = sentence.join(" ");
        if rng.random_range(0..4) == 0 && sentence.len() > 4 {
            built.insert(sentence[0].len() + 1 + sentence[1].len(), ',');
        }
        built.push(ending);
        len += built.chars().count() + 1;
        parts.push(built);
    }
    parts.join(" ")
}

fn generate_numbers(rng: &mut impl RngExt, target: usize) -> String {
    let mut parts = Vec::new();
    let mut len = 0;
    while len < target {
        let chunk = match rng.random_range(0..6) {
            0 => {
                let len = rng.random_range(3..8);
                random_digits(rng, len)
            }
            1 => {
                let whole = rng.random_range(1..9999);
                let frac = rng.random_range(0..100);
                format!("{whole}.{frac:02}")
            }
            2 => {
                let month = rng.random_range(1..13);
                let day = rng.random_range(1..29);
                let year = rng.random_range(1999..2031);
                format!("{month:02}/{day:02}/{year}")
            }
            3 => {
                let pct = rng.random_range(1..100);
                format!("{pct}%")
            }
            4 => {
                let a = random_digits(rng, 3);
                let b = random_digits(rng, 3);
                let c = random_digits(rng, 4);
                format!("{a}-{b}-{c}")
            }
            _ => {
                let value = rng.random_range(0..1_000_000);
                let width = rng.random_range(4..8);
                format!("{value:>width$}").replace(' ', "0")
            }
        };
        len += chunk.chars().count() + 1;
        parts.push(chunk);
    }
    parts.join(" ")
}

fn generate_symbols(rng: &mut impl RngExt, target: usize) -> String {
    let mut parts = Vec::new();
    let mut len = 0;
    while len < target {
        let group_len = rng.random_range(2..7);
        let mut group = String::new();
        for _ in 0..group_len {
            let symbol = SYMBOLS.choose(rng).copied().unwrap_or('!');
            group.push(symbol);
        }
        if rng.random_range(0..3) == 0 {
            group.push(
                WORDS
                    .choose(rng)
                    .copied()
                    .unwrap_or("key")
                    .chars()
                    .next()
                    .unwrap_or('k'),
            );
        }
        len += group.chars().count() + 1;
        parts.push(group);
    }
    parts.join(" ")
}

fn generate_mixed(rng: &mut impl RngExt, target: usize) -> String {
    let mut parts = Vec::new();
    let mut len = 0;
    let mut saw_digit = false;
    let mut saw_symbol = false;
    let mut saw_letter = false;

    while len < target {
        let chunk = if rng.random_range(0..5) == 0 {
            fill_template(rng)
        } else {
            match rng.random_range(0..4) {
                0 => {
                    let word = WORDS.choose(rng).copied().unwrap_or("type");
                    word.to_string()
                }
                1 => {
                    let len = rng.random_range(2..6);
                    random_digits(rng, len)
                }
                2 => {
                    let symbol = SYMBOLS.choose(rng).copied().unwrap_or('#');
                    let len = rng.random_range(2..5);
                    format!("{symbol}{}", random_digits(rng, len))
                }
                _ => {
                    let word = WORDS.choose(rng).copied().unwrap_or("code");
                    let symbol = SYMBOLS.choose(rng).copied().unwrap_or('_');
                    format!("{word}{symbol}{}", rng.random_range(10..99))
                }
            }
        };
        saw_digit |= chunk.chars().any(|ch| ch.is_ascii_digit());
        saw_symbol |= chunk.chars().any(is_symbol);
        saw_letter |= chunk.chars().any(|ch| ch.is_ascii_alphabetic());
        len += chunk.chars().count() + 1;
        parts.push(chunk);
    }

    if !saw_letter {
        parts.push("type".into());
    }
    if !saw_digit {
        parts.push("2026".into());
    }
    if !saw_symbol {
        parts.push("#1!".into());
    }
    parts.join(" ")
}

fn generate_difficult(rng: &mut impl RngExt, target: usize) -> String {
    let mut parts = Vec::new();
    let mut len = 0;
    let mut saw_medicine = false;
    let mut saw_organism = false;
    let mut saw_digit = false;
    let mut saw_symbol = false;

    while len < target {
        let chunk = if rng.random_range(0..3) == 0 {
            fill_difficult_template(rng)
        } else {
            match rng.random_range(0..5) {
                0 => {
                    saw_medicine = true;
                    MEDICINES
                        .choose(rng)
                        .copied()
                        .unwrap_or("dexamethasone")
                        .to_string()
                }
                1 => {
                    saw_organism = true;
                    ORGANISMS
                        .choose(rng)
                        .copied()
                        .unwrap_or("Escherichia coli")
                        .to_string()
                }
                2 => FIELD_TERMS
                    .choose(rng)
                    .copied()
                    .unwrap_or("pharmacokinetics")
                    .to_string(),
                3 => {
                    let medicine = MEDICINES.choose(rng).copied().unwrap_or("azithromycin");
                    let dose = rng.random_range(5..900);
                    saw_medicine = true;
                    format!("{medicine} {dose}mg")
                }
                _ => {
                    let organism = ORGANISMS.choose(rng).copied().unwrap_or("Candida albicans");
                    saw_organism = true;
                    format!("{organism} ATCC-{}", rng.random_range(10000..99999))
                }
            }
        };
        saw_medicine |= MEDICINES.iter().any(|name| chunk.contains(name));
        saw_organism |= ORGANISMS.iter().any(|name| chunk.contains(name));
        saw_digit |= chunk.chars().any(|ch| ch.is_ascii_digit());
        saw_symbol |= chunk.chars().any(is_symbol);
        len += chunk.chars().count() + 1;
        parts.push(chunk);
    }

    if !saw_medicine {
        parts.push("methylprednisolone 16mg".into());
    }
    if !saw_organism {
        parts.push("Mycobacterium tuberculosis".into());
    }
    if !saw_digit {
        parts.push("500mg".into());
    }
    if !saw_symbol {
        parts.push("BSL-2; MIC=0.5ug/mL".into());
    }
    parts.join(" ")
}

fn fill_difficult_template(rng: &mut impl RngExt) -> String {
    let template = DIFFICULT_TEMPLATES
        .choose(rng)
        .copied()
        .unwrap_or("Rx: {medicine} {dose} mg.");
    let medicine = MEDICINES.choose(rng).copied().unwrap_or("dexamethasone");
    let organism = ORGANISMS.choose(rng).copied().unwrap_or("Escherichia coli");
    let term = FIELD_TERMS
        .choose(rng)
        .copied()
        .unwrap_or("pharmacokinetics");
    let dose = rng.random_range(5..900);
    let hours = rng.random_range(4..13);
    let strain = format!("O{}:H{}", rng.random_range(1..158), rng.random_range(1..56));
    let mic = format!("{}.{}", rng.random_range(0..8), rng.random_range(1..9));
    let pct = format!("{}.{}", rng.random_range(5..12), rng.random_range(0..9));
    let crp = format!("{}.{}", rng.random_range(1..40), rng.random_range(0..9));
    let egfr = rng.random_range(30..120);
    let bsl = rng.random_range(1..4);
    let id = rng.random_range(1000..9999);
    let formula = format!(
        "C{}H{}N{}O{}",
        rng.random_range(6..22),
        rng.random_range(6..30),
        rng.random_range(0..6),
        rng.random_range(1..8)
    );
    let temp = rng.random_range(2..9);
    let wave = rng.random_range(200..800);
    let cv = format!("{}.{}", rng.random_range(0..5), rng.random_range(1..9));
    let ct = format!("{}.{}", rng.random_range(12..35), rng.random_range(0..9));
    let tm = rng.random_range(52..68);

    template
        .replace("{medicine}", medicine)
        .replace("{organism}", organism)
        .replace("{term}", term)
        .replace("{dose}", &dose.to_string())
        .replace("{hours}", &hours.to_string())
        .replace("{strain}", &strain)
        .replace("{mic}", &mic)
        .replace("{pct}", &pct)
        .replace("{crp}", &crp)
        .replace("{egfr}", &egfr.to_string())
        .replace("{bsl}", &bsl.to_string())
        .replace("{id}", &id.to_string())
        .replace("{formula}", &formula)
        .replace("{temp}", &temp.to_string())
        .replace("{wave}", &wave.to_string())
        .replace("{cv}", &cv)
        .replace("{ct}", &ct)
        .replace("{tm}", &tm.to_string())
}

fn fill_template(rng: &mut impl RngExt) -> String {
    let template = MIXED_TEMPLATES
        .choose(rng)
        .copied()
        .unwrap_or("Order #{id} costs ${amount}.");
    let user = WORDS.choose(rng).copied().unwrap_or("alex");
    let id = rng.random_range(1000..9999);
    let amount_whole = rng.random_range(10..9000);
    let amount_frac = rng.random_range(0..100);
    let amount2_whole = rng.random_range(10..4000);
    let amount2_frac = rng.random_range(0..100);
    let month = rng.random_range(1..13);
    let day = rng.random_range(1..29);
    let pct = rng.random_range(1..30);
    let hour = rng.random_range(0..24);
    let min = rng.random_range(0..60);
    let sec = rng.random_range(0..60);
    let hash = random_hex(rng, 6);
    let n = rng.random_range(1..64);
    let wpm = rng.random_range(30..120);
    let rank = rng.random_range(1..50);
    let code = random_hex(rng, 4).to_uppercase();
    let digits: Vec<String> = (0..10)
        .map(|_| rng.random_range(0..10).to_string())
        .collect();

    template
        .replace("{id}", &id.to_string())
        .replace("{amount}", &format!("{amount_whole}.{amount_frac:02}"))
        .replace("{amount2}", &format!("{amount2_whole}.{amount2_frac:02}"))
        .replace("{date}", &format!("{month:02}/{day:02}/2026"))
        .replace("{pct}", &pct.to_string())
        .replace("{user}", user)
        .replace("{a}", &digits[0])
        .replace("{b}", &digits[1])
        .replace("{c}", &digits[2])
        .replace("{d}", &digits[3])
        .replace("{e}", &digits[4])
        .replace("{f}", &digits[5])
        .replace("{g}", &digits[6])
        .replace("{h}", &digits[7])
        .replace("{i}", &digits[8])
        .replace("{j}", &digits[9])
        .replace("{hour}", &format!("{hour:02}"))
        .replace("{min}", &format!("{min:02}"))
        .replace("{sec}", &format!("{sec:02}"))
        .replace("{hash}", &hash)
        .replace("{n}", &n.to_string())
        .replace("{wpm}", &wpm.to_string())
        .replace("{rank}", &rank.to_string())
        .replace("{code}", &code)
}

fn random_digits(rng: &mut impl RngExt, len: usize) -> String {
    (0..len)
        .map(|_| char::from(b'0' + rng.random_range(0..10) as u8))
        .collect()
}

fn random_hex(rng: &mut impl RngExt, len: usize) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    (0..len)
        .map(|_| HEX[rng.random_range(0..HEX.len())] as char)
        .collect()
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn is_symbol(ch: char) -> bool {
    !ch.is_ascii_alphanumeric() && !ch.is_ascii_whitespace()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_text_contains_letters_digits_and_symbols() {
        let text = generate_text(ContentMode::Mixed, 240);
        assert!(text.chars().any(|ch| ch.is_ascii_alphabetic()));
        assert!(text.chars().any(|ch| ch.is_ascii_digit()));
        assert!(text.chars().any(is_symbol));
        assert!(text.chars().count() <= 240);
    }

    #[test]
    fn numbers_mode_is_digit_heavy() {
        let text = generate_text(ContentMode::Numbers, 180);
        let digits = text.chars().filter(|ch| ch.is_ascii_digit()).count();
        assert!(digits * 2 > text.chars().count());
    }

    #[test]
    fn symbols_mode_includes_keyboard_symbols() {
        let text = generate_text(ContentMode::Symbols, 160);
        assert!(text.chars().any(is_symbol));
    }

    #[test]
    fn words_mode_is_mostly_letters() {
        let text = generate_text(ContentMode::Words, 180);
        let letters = text.chars().filter(|ch| ch.is_ascii_alphabetic()).count();
        assert!(letters * 2 > text.chars().count());
    }

    #[test]
    fn difficult_mode_mixes_long_terms_numbers_and_symbols() {
        let text = generate_text(ContentMode::Difficult, 900);
        assert!(MEDICINES.iter().any(|name| text.contains(name)));
        assert!(ORGANISMS.iter().any(|name| text.contains(name)));
        assert!(text.chars().any(|ch| ch.is_ascii_digit()));
        assert!(text.chars().any(is_symbol));
        assert!(
            text.split_whitespace()
                .any(|word| word.chars().count() >= 12)
        );
        assert!(text.chars().count() <= 900);
    }

    #[test]
    fn longer_targets_produce_more_text() {
        let short = generate_text(ContentMode::Difficult, 400);
        let long = generate_text(ContentMode::Difficult, 1600);
        assert!(long.chars().count() > short.chars().count());
        assert!(long.chars().count() >= 1400);
    }
}
