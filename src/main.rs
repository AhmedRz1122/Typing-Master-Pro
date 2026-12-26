mod app;
mod audio;
mod config;
mod difficult;
mod generate;
mod history;
mod rhythm;
mod session;
mod ui;

use std::io::{self, stdout};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{cursor::Show, execute};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use crate::app::{App, ConfigField, Screen};
use crate::audio::play_click;
use crate::config::load_config;
use crate::history::load_history;

fn main() -> io::Result<()> {
    if std::env::args().any(|arg| arg == "--help" || arg == "-h") {
        print_help();
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--version" || arg == "-V") {
        println!("typing-master-pro {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    prepare_console();

    let (config, config_warnings) = match load_config() {
        Ok((config, warnings)) => (config, warnings),
        Err(err) => (
            crate::config::AppConfig::default(),
            vec![format!("Failed to load config: {err}")],
        ),
    };
    let (history, history_warning) = match load_history() {
        Ok(entries) => (entries, None),
        Err(err) => (Vec::new(), Some(format!("Failed to load history: {err}"))),
    };

    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(config, history);
    let mut startup = config_warnings;
    if let Some(warning) = history_warning {
        startup.push(warning);
    }
    if !startup.is_empty() {
        app.status = Some(startup.join(" / "));
    }

    let result = run(&mut terminal, &mut app);
    restore_terminal(&mut terminal)?;
    result
}

fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>, app: &mut App) -> io::Result<()> {
    loop {
        terminal.draw(|frame| ui::draw(frame, app))?;
        if app.should_quit {
            break;
        }

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    handle_key(app, key.code, key.modifiers)
                }
                _ => {}
            }
        }

        match app.screen {
            Screen::Typing => app.finish_typing_if_needed(),
            Screen::Rhythm => app.finish_rhythm_if_needed(),
            _ => {}
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    if modifiers.contains(KeyModifiers::CONTROL)
        && matches!(code, KeyCode::Char('c') | KeyCode::Char('C'))
    {
        app.should_quit = true;
        return;
    }

    match app.screen {
        Screen::Menu => handle_menu(app, code),
        Screen::Duration => handle_duration(app, code),
        Screen::Config => handle_config(app, code),
        Screen::Typing => handle_typing(app, code),
        Screen::Rhythm => handle_rhythm(app, code),
        Screen::Result => {
            if matches!(code, KeyCode::Enter | KeyCode::Esc) {
                app.return_to_menu();
            }
        }
    }
}

fn handle_menu(app: &mut App, code: KeyCode) {
    if app.show_help {
        if matches!(code, KeyCode::Esc | KeyCode::Char('h') | KeyCode::Char('H')) {
            app.show_help = false;
        }
        return;
    }
    if app.show_stats {
        if matches!(code, KeyCode::Enter | KeyCode::Esc) {
            app.show_stats = false;
        }
        return;
    }
    match code {
        KeyCode::Up => app.move_menu(-1),
        KeyCode::Down => app.move_menu(1),
        KeyCode::Enter => app.activate_menu(),
        KeyCode::Char('h') | KeyCode::Char('H') => app.show_help = true,
        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => app.should_quit = true,
        _ => {}
    }
}

fn handle_duration(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Up => app.move_duration(-1),
        KeyCode::Down => app.move_duration(1),
        KeyCode::Enter => app.confirm_duration(),
        KeyCode::Esc => app.return_to_menu(),
        _ => {}
    }
}

fn handle_config(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Up => app.move_config(-1),
        KeyCode::Down => app.move_config(1),
        KeyCode::Left => app.move_config_cursor(-1),
        KeyCode::Right => app.move_config_cursor(1),
        KeyCode::Backspace => app.backspace_config(),
        KeyCode::Enter => app.save_draft_config(),
        KeyCode::Esc => app.return_to_menu(),
        KeyCode::Char(' ') if app.current_field() == ConfigField::SoundEnabled => {
            app.draft.toggle_sound();
        }
        KeyCode::Char(ch) if !ch.is_control() => app.insert_config_char(ch),
        _ => {}
    }
}

fn handle_typing(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => app.return_to_menu(),
        KeyCode::Backspace => {
            if let Some(session) = app.typing.as_mut() {
                session.backspace();
            }
        }
        KeyCode::Char(ch) => {
            if let Some(session) = app.typing.as_mut() {
                session.type_char(ch);
                play_click(
                    app.config.game.sound_enabled_value(),
                    app.config.game.freq_value(),
                );
            }
        }
        _ => {}
    }
}

fn handle_rhythm(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Esc => app.return_to_menu(),
        KeyCode::Char(ch) => {
            if let Some(session) = app.rhythm.as_mut() {
                session.type_char(ch);
                play_click(
                    app.config.game.sound_enabled_value(),
                    app.config.game.freq_value(),
                );
            }
        }
        _ => {}
    }
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;
    Ok(())
}

fn prepare_console() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn SetConsoleOutputCP(code_page: u32) -> i32;
            fn SetConsoleCP(code_page: u32) -> i32;
        }
        unsafe {
            SetConsoleOutputCP(65001);
            SetConsoleCP(65001);
        }
    }
}

fn print_help() {
    println!(
        "\
Typing Master Pro
Terminal typing trainer for Windows CMD and Linux shells.

Usage:
  typing-master-pro
  typing-master-pro --help
  typing-master-pro --version

Modes:
  Play Mixed Challenge   words + numbers + symbols
  Play Words             sentence drills
  Play Numbers           digit, date, and amount drills
  Play Symbols           keyboard symbol drills
  Play Difficult Words   medicines, organisms, and long field terms
  Rhythm Mode            type moving characters on the beat
  Practice Mode          accuracy practice with mixed text

Session times:
  2 minutes, 3 minutes, or 5 minutes
  Longer sessions allocate more text so you can keep typing

Config and history:
  Windows  %APPDATA%\\typing-master-pro\\
  Linux    ~/.config/typing-master-pro/
"
    );
}
