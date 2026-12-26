use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Sparkline, Wrap};

use crate::app::{App, ConfigField, MenuItem, Outcome, Screen};
use crate::history::summarize;
use crate::session::TypingSession;

pub fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Menu => draw_menu(frame, app),
        Screen::Duration => draw_duration(frame, app),
        Screen::Config => draw_config(frame, app),
        Screen::Typing => draw_typing(frame, app),
        Screen::Rhythm => draw_rhythm(frame, app),
        Screen::Result => draw_result(frame, app),
    }
    if app.show_help && app.screen == Screen::Menu {
        draw_help(frame);
    }
    if app.show_stats && app.screen == Screen::Menu {
        draw_stats(frame, app);
    }
}

fn draw_menu(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    let title = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            "TYPING MASTER PRO",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from("Terminal typing trainer  |  words, numbers, symbols, difficult"),
        Line::from("Inspired by focused terminal practice. Built in Rust."),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title(" Title "));
    frame.render_widget(title, chunks[0]);

    let mut lines = vec![Line::from("")];
    for (index, item) in MenuItem::ALL.iter().enumerate() {
        let selected = index == app.menu_index;
        let marker = if selected { "> " } else { "  " };
        let style = if selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(
            format!("  {marker}{}", item.label()),
            style,
        )));
    }

    let show_logo = chunks[1].width >= 72;
    let menu_area = if show_logo {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(34), Constraint::Length(38)])
            .split(chunks[1]);
        let logo_style = Style::default().fg(Color::Rgb(222, 165, 132));
        let mut logo_lines: Vec<Line> = RUST_LOGO
            .iter()
            .map(|row| Line::from(Span::styled(*row, logo_style)))
            .collect();
        logo_lines.push(Line::from(""));
        logo_lines.push(Line::from(Span::styled(
            "Rust",
            Style::default()
                .fg(Color::Rgb(222, 165, 132))
                .add_modifier(Modifier::BOLD),
        )));
        frame.render_widget(
            Paragraph::new(logo_lines)
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).title(" Rust ")),
            columns[1],
        );
        columns[0]
    } else {
        chunks[1]
    };

    let menu = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .block(Block::default().borders(Borders::ALL).title(" Menu "));
    frame.render_widget(menu, menu_area);

    let footer = app
        .status
        .clone()
        .unwrap_or_else(|| "Up/Down move   Enter select   h help   q quit".to_string());
    frame.render_widget(
        Paragraph::new(footer)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        chunks[2],
    );
}

fn draw_duration(frame: &mut Frame, app: &App) {
    let area = centered(frame.area(), 64, 14);
    frame.render_widget(Clear, area);
    let mode = if app.pending_practice {
        format!("Practice / {}", app.pending_mode.label())
    } else {
        app.pending_mode.label().to_string()
    };
    let mut lines = vec![
        Line::from(format!("Choose a session length for {mode}.")),
        Line::from("Longer sessions allocate more words and mixed text."),
        Line::from(""),
    ];
    for (index, choice) in crate::app::DurationChoice::ALL.iter().enumerate() {
        let selected = index == app.duration_index;
        let chars = app.config.game.chars_for_duration(choice.seconds());
        let marker = if selected { "> " } else { "  " };
        let style = if selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        lines.push(Line::from(Span::styled(
            format!("{marker}{}   (~{chars} characters)", choice.label()),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from("Enter starts   Esc returns to menu"));
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Session Time "),
        ),
        area,
    );
}

fn draw_config(frame: &mut Frame, app: &App) {
    let area = centered(frame.area(), 70, 16);
    frame.render_widget(Clear, area);
    let mut lines = vec![
        Line::from("Edit game settings. Enter saves, Esc discards."),
        Line::from(""),
    ];
    for (index, field) in ConfigField::ALL.iter().enumerate() {
        let selected = index == app.config_index;
        let value = match field {
            ConfigField::Timeout => app.draft.timeout.clone(),
            ConfigField::TextScale => app.draft.text_scale.clone(),
            ConfigField::RhythmSpeed => app.draft.rhythm_speed.clone(),
            ConfigField::Freq => app.draft.freq.clone(),
            ConfigField::SoundEnabled => app.draft.sound_enabled.clone(),
        };
        let display = if selected && *field != ConfigField::SoundEnabled {
            with_cursor(&value, app.config_cursor)
        } else {
            value
        };
        let style = if selected {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        lines.push(Line::from(Span::styled(
            format!(
                "{} {:<12} {}",
                if selected { ">" } else { " " },
                field.label(),
                display
            ),
            style,
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(
        "Timeout 0 = no limit. TextScale * 5 = target length. Space toggles sound.",
    ));
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Config ")),
        area,
    );
}

fn draw_typing(frame: &mut Frame, app: &App) {
    let Some(session) = app.typing.as_ref() else {
        return;
    };
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(6),
            Constraint::Length(3),
        ])
        .split(area);

    let timer = match session.remaining_secs() {
        Some(remaining) => format!("Time {}", format_clock(remaining)),
        None => format!("Time {:>5.1}s", session.elapsed_secs()),
    };
    let header = format!(
        " {}   WPM {:>5.1}   Typed {:>3}   Miss {:>3}   Acc {:>5.1}%   {}",
        session.source,
        session.wpm(),
        session.typed.len(),
        session.misses,
        session.accuracy(),
        timer
    );
    frame.render_widget(
        Paragraph::new(header).block(Block::default().borders(Borders::ALL).title(" Status ")),
        chunks[0],
    );

    let inner_width = chunks[1].width.saturating_sub(2) as usize;
    let inner_height = chunks[1].height.saturating_sub(2) as usize;
    let text = Paragraph::new(visible_target(
        session,
        inner_width.max(8),
        inner_height.max(3),
    ))
    .wrap(Wrap { trim: false })
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Target Text "),
    );
    frame.render_widget(text, chunks[1]);

    let samples: Vec<u64> = session
        .wpm_samples
        .iter()
        .map(|value| value.max(0.0).round() as u64)
        .collect();
    frame.render_widget(
        Sparkline::default()
            .data(&samples)
            .style(Style::default().fg(Color::LightYellow))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::LightYellow))
                    .title(" WPM Trend "),
            ),
        chunks[2],
    );

    let hint = if session.practice {
        "Practice: only a correct key advances.  Backspace undo   Esc menu"
    } else {
        "Type the highlighted character. Mistakes advance.  Backspace undo   Esc menu"
    };
    frame.render_widget(
        Paragraph::new(hint)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        chunks[3],
    );
}

fn draw_rhythm(frame: &mut Frame, app: &App) {
    let Some(session) = app.rhythm.as_ref() else {
        return;
    };
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(7),
            Constraint::Length(3),
        ])
        .split(area);

    let last = session
        .last
        .map(|judgement| judgement.label())
        .unwrap_or("--");
    let header = format!(
        " Rhythm   Last {last:<4}   Miss {:>3}   Hit+OK {:>3}   Combo {:>3}",
        session.miss,
        session.hit + session.ok,
        session.combo
    );
    frame.render_widget(
        Paragraph::new(header).block(Block::default().borders(Borders::ALL).title(" Status ")),
        chunks[0],
    );

    let width = chunks[1].width.saturating_sub(2) as usize;
    let hit_col = 2usize;
    let mut cells = vec![' '; width];
    if hit_col < width {
        cells[hit_col] = '^';
    }
    for (column, ch, judged) in session.visible_chars(width, hit_col) {
        if column >= 0 {
            let index = column as usize;
            if index < width && index != hit_col {
                cells[index] = if judged && ch != ' ' { '.' } else { ch };
            }
        }
    }
    let mut spans = Vec::new();
    for (index, ch) in cells.iter().enumerate() {
        let style = if index == hit_col {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else if *ch == '.' {
            Style::default().fg(Color::DarkGray)
        } else {
            Style::default().fg(Color::White)
        };
        spans.push(Span::styled(ch.to_string(), style));
    }
    let mut lines = vec![
        Line::from(""),
        Line::from(""),
        Line::from(spans),
        Line::from(""),
    ];
    if session.combo >= 2 {
        lines.push(Line::from(Span::styled(
            format!("  {} Combo!!", session.combo),
            Style::default().fg(Color::Green),
        )));
    } else if let Some(judgement) = session.last {
        lines.push(Line::from(format!("  {}", judgement.label())));
    }
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Rhythm ")),
        chunks[1],
    );
    frame.render_widget(
        Paragraph::new("Type a non-space character when it reaches ^.  Esc returns to menu")
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        chunks[2],
    );
}

fn draw_result(frame: &mut Frame, app: &App) {
    let area = centered(frame.area(), 64, 16);
    frame.render_widget(Clear, area);
    let mut lines = vec![Line::from("")];
    match app.outcome.as_ref() {
        Some(Outcome::Typing(result)) => {
            lines.push(Line::from(format!("Typed characters : {}", result.typed)));
            lines.push(Line::from(format!("WPM              : {:.1}", result.wpm)));
            lines.push(Line::from(format!(
                "Accuracy         : {:.1}%",
                result.accuracy
            )));
            lines.push(Line::from(format!("Miss count       : {}", result.misses)));
            lines.push(Line::from(format!(
                "Elapsed time     : {:.1}s",
                result.elapsed_secs
            )));
            lines.push(Line::from(format!("Source           : {}", result.source)));
            lines.push(Line::from(""));
            let samples: Vec<u64> = result
                .wpm_samples
                .iter()
                .map(|value| value.max(0.0).round() as u64)
                .collect();
            if !samples.is_empty() {
                let preview = samples
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                lines.push(Line::from(format!("WPM trend        : {preview}")));
            }
        }
        Some(Outcome::Rhythm(result)) => {
            lines.push(Line::from(format!("Typed            : {}", result.typed)));
            lines.push(Line::from(format!("Correct          : {}", result.correct)));
            lines.push(Line::from(format!("Hit              : {}", result.hit)));
            lines.push(Line::from(format!("OK               : {}", result.ok)));
            lines.push(Line::from(format!("Miss             : {}", result.miss)));
            lines.push(Line::from(format!(
                "Accuracy         : {:.1}%",
                result.accuracy
            )));
            lines.push(Line::from(format!(
                "Max combo        : {}",
                result.max_combo
            )));
        }
        None => lines.push(Line::from("No result available.")),
    }
    lines.push(Line::from(""));
    lines.push(Line::from("Press ENTER to return to menu"));
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Result ")),
        area,
    );
}

fn draw_help(frame: &mut Frame) {
    let area = centered(frame.area(), 74, 22);
    frame.render_widget(Clear, area);
    let text = vec![
        Line::from("Title: Up/Down move, Enter select, h help, q or Esc quit"),
        Line::from("Play modes: Mixed, Words, Numbers, Symbols, Difficult"),
        Line::from("Choose 2, 3, or 5 minutes; longer times allocate more text"),
        Line::from("Practice: only correct keys advance; results are not saved"),
        Line::from("Rhythm: type notes when they reach the ^ mark"),
        Line::from("Typing: Backspace undo, Esc returns to the title menu"),
        Line::from("Config: arrows move, type to edit, Space toggles sound"),
        Line::from("Stats: saved timed runs with WPM, accuracy, and misses"),
        Line::from(""),
        Line::from("WPM = (typed chars - misses) / (5 * minutes)"),
        Line::from("Mixed drills combine words, numbers, and keyboard symbols."),
        Line::from(""),
        Line::from("Press h or Esc to close help"),
    ];
    frame.render_widget(
        Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(" Help ")),
        area,
    );
}

fn draw_stats(frame: &mut Frame, app: &App) {
    let area = centered(frame.area(), 74, 20);
    frame.render_widget(Clear, area);
    let stats = summarize(&app.history);
    let mut lines = vec![
        Line::from(format!(
            "Best WPM {:>6.1}   Avg WPM {:>6.1}   Avg Acc {:>5.1}%   Runs {}",
            stats.best_wpm, stats.avg_wpm, stats.avg_accuracy, stats.runs
        )),
        Line::from(""),
        Line::from("Recent WPM"),
    ];
    if stats.recent_wpm.is_empty() {
        lines.push(Line::from("No timed runs saved yet."));
    } else {
        let preview = stats
            .recent_wpm
            .iter()
            .map(|value| format!("{value:.0}"))
            .collect::<Vec<_>>()
            .join("  ");
        lines.push(Line::from(preview));
        lines.push(Line::from(mini_graph(&stats.recent_wpm)));
    }
    lines.push(Line::from(""));
    lines.push(Line::from("Frequent missed characters"));
    if stats.frequent_misses.is_empty() {
        lines.push(Line::from("None yet."));
    } else {
        let max = stats
            .frequent_misses
            .first()
            .map(|(_, count)| *count)
            .unwrap_or(1)
            .max(1);
        for (ch, count) in stats.frequent_misses {
            let width = ((count * 20) / max).max(1);
            let label = if ch == ' ' {
                "space".to_string()
            } else {
                ch.to_string()
            };
            lines.push(Line::from(format!(
                "{label:<6} {:<20} {count}",
                "#".repeat(width)
            )));
        }
    }
    lines.push(Line::from(""));
    lines.push(Line::from("Enter / Esc closes Stats"));
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Stats ")),
        area,
    );
}

fn visible_target(session: &TypingSession, width: usize, height: usize) -> Vec<Line<'static>> {
    let lines = wrap_target(session, width);
    if lines.len() <= height {
        return lines;
    }
    let current_line = session.typed.len() / width.max(1);
    let start = current_line
        .saturating_sub(1)
        .min(lines.len().saturating_sub(height));
    lines.into_iter().skip(start).take(height).collect()
}

fn wrap_target(session: &TypingSession, width: usize) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut spans = Vec::new();
    let mut col = 0usize;
    for (index, ch) in session.target.iter().enumerate() {
        let style = if index < session.typed.len() {
            if session.typed[index] == *ch {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::White).bg(Color::Red)
            }
        } else if index == session.typed.len() {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let shown = if *ch == ' ' && index < session.typed.len() && session.typed[index] != ' ' {
            '_'
        } else {
            *ch
        };
        spans.push(Span::styled(shown.to_string(), style));
        col += 1;
        if col >= width {
            lines.push(Line::from(std::mem::take(&mut spans)));
            col = 0;
        }
    }
    if !spans.is_empty() {
        lines.push(Line::from(spans));
    }
    lines
}

fn format_clock(total_secs: u64) -> String {
    format!("{}:{:02}", total_secs / 60, total_secs % 60)
}

fn with_cursor(value: &str, cursor: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    let cursor = cursor.min(chars.len());
    let mut out = String::new();
    for (index, ch) in chars.iter().enumerate() {
        if index == cursor {
            out.push('|');
        }
        out.push(*ch);
    }
    if cursor == chars.len() {
        out.push('|');
    }
    out
}

fn mini_graph(values: &[f64]) -> String {
    const BARS: &[char] = &['.', '-', '=', '+', '*', '#'];
    let max = values.iter().copied().fold(1.0_f64, f64::max);
    values
        .iter()
        .map(|value| {
            let index = ((*value / max) * (BARS.len() as f64 - 1.0)).round() as usize;
            BARS[index.min(BARS.len() - 1)]
        })
        .collect()
}

const RUST_LOGO: &[&str] = &[
    "            ▗▄ ▄▄ ▄▖            ",
    "        ▄▝█▌▐█▖█▛▐█▌▟█ ▄        ",
    "     ▗▄▀█▙▟████▀▜████▙▟█▘▄▖     ",
    "   ▗▄▀▜▙▟██████▙▟██████▙█▛▘▄    ",
    "  ▗▝▜███████▀▀ ▄▖ ▀▀███████▀▘   ",
    "  ▀██████▛▘▗▟██████▙▖▝███████▘  ",
    " ▐█▄▟▙ █▛ ▟██▌▗▄▄▖▜██▙ ▜▙ █▙▟█▌ ",
    " ▄▄▄████▘▐███▌▝▀▀▘▄███▖▐████▄▄▄ ",
    " ▀▀▜████▖▝███▌▐█▄▝▜███▘▐████▛▀▘ ",
    " ▐▛▀▜███▙ ▜██▙▟██▙▄██▀ ████▛▀█▘ ",
    "  ▟█▛████▙▖▝▜██████▀▘▗████▛██▌  ",
    "   ▗▟█▜██▛▜█▄▄▄  ▄▄▄█▀▜██▛█▙▖   ",
    "    ▀▄█▛▜▙▄██████████▄▟▛▜▙▄▀    ",
    "     ▝▘▄█▛▜██████████▛▜█▖▀▘     ",
    "        ▘ █▌▐█▘█▙▐█▌▜█ ▀        ",
    "             ▀ ▀▀ ▀             ",
];

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::config::AppConfig;
    use crate::generate::ContentMode;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn menu_screen_renders_title_and_modes() {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        let app = App::new(AppConfig::default(), Vec::new());
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let text = buffer_text(&terminal);
        assert!(text.contains("TYPING MASTER PRO"));
        assert!(text.contains("Play Mixed Challenge"));
        assert!(text.contains("Play Numbers"));
        assert!(text.contains("Play Symbols"));
        assert!(text.contains("Practice Mode"));
        assert!(text.contains("Play Difficult Words"));
        assert!(text.contains("Rust"));
        assert!(text.contains("████"));
        assert_eq!(
            RUST_LOGO.iter().map(|row| row.chars().count()).max(),
            Some(32)
        );
        assert!(RUST_LOGO.iter().all(|row| row.chars().count() == 32));
    }

    #[test]
    fn duration_screen_lists_two_three_and_five_minutes() {
        let backend = TestBackend::new(90, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new(AppConfig::default(), Vec::new());
        app.open_duration(ContentMode::Difficult, false);
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let text = buffer_text(&terminal);
        assert!(text.contains("2 minutes"));
        assert!(text.contains("3 minutes"));
        assert!(text.contains("5 minutes"));
    }

    #[test]
    fn mixed_typing_screen_shows_generated_target() {
        let backend = TestBackend::new(90, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new(AppConfig::default(), Vec::new());
        app.start_typing(ContentMode::Mixed, false, 120);
        terminal.draw(|frame| draw(frame, &app)).unwrap();
        let text = buffer_text(&terminal);
        assert!(text.contains("Target Text"));
        assert!(text.contains("WPM"));
        let session = app.typing.as_ref().unwrap();
        assert!(session.target.iter().any(|ch| ch.is_ascii_alphabetic()));
        assert!(session.target.iter().any(|ch| ch.is_ascii_digit()));
        assert!(
            session
                .target
                .iter()
                .any(|ch| !ch.is_ascii_alphanumeric() && !ch.is_ascii_whitespace())
        );
    }
}
