# Typing Master Pro

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/rust-logo-white.svg">
    <img src="docs/rust-logo.svg" alt="Rust logo" width="96" height="96">
  </picture>
</p>

Terminal typing trainer written in Rust. It runs in Windows CMD, Windows Terminal, and Linux shells.

The flow follows a classic terminal typing game: title menu, config, live typing, rhythm mode, results, and saved stats. Target text is harder than plain prose. Drills include words, numbers, keyboard symbols, and mixed lines such as invoices, paths, and code-like snippets.

## Features

- Title menu, config screen, typing screen, result screen, and stats dialog
- Live WPM, timer, typed count, miss count, and accuracy
- Words, numbers, symbols, mixed, and difficult challenge modes
- Session times of 2, 3, or 5 minutes, with more text allocated for longer runs
- Practice mode that advances only on a correct key
- Rhythm mode with moving characters, Hit / OK / Miss, and combos
- Optional typing click
- Config and timed history saved on disk

## Requirements

- A terminal that can run a TUI: Windows CMD, Windows Terminal, or a Linux shell
- Rust 1.85 or later, only if you build from source

## Download

Get the latest Windows and Linux builds from [Releases](https://github.com/AhmedRz1122/Typing-Master-Pro/releases). Prebuilt binaries do not need Rust installed.

### Windows

1. Download `typing-master-pro-windows-x86_64.zip`
2. Extract the zip
3. Open **Command Prompt** in that folder
4. Run:

```bat
typing-master-pro.exe
```

Help:

```bat
typing-master-pro.exe --help
```

### Linux

1. Download `typing-master-pro-linux-x86_64.tar.gz`
2. Extract and run:

```shell
tar -xzf typing-master-pro-linux-x86_64.tar.gz
chmod +x typing-master-pro
./typing-master-pro
```

Help:

```shell
./typing-master-pro --help
```

The Linux release is a static x86_64 build, so it runs on most distributions.

## Run in CMD

1. Open **Command Prompt**:
   - Press `Win + R`, type `cmd`, then press Enter
   - Or open the Start menu, search for `cmd`, and open **Command Prompt**
2. Go to the project folder:

```bat
cd /d "D:\Yards\Typing for All"
```

3. Start the game:

```bat
cargo run
```

If the release build is already created, you can start it directly:

```bat
cargo build --release
target\release\typing-master-pro.exe
```

Help:

```bat
cargo run -- --help
```

## Run

```shell
cargo run
```

Release build:

```shell
cargo build --release
```

Linux:

```shell
./target/release/typing-master-pro
```

## Title Menu

- `Play Mixed Challenge`
- `Play Words`
- `Play Numbers`
- `Play Symbols`
- `Play Difficult Words`
- `Rhythm Mode`
- `Practice Mode`
- `Stats`
- `Config`

The title menu keeps the selections on the left and shows the Rust logo on the right.

After you choose a typing or practice mode, pick a session time:

- `2 minutes`
- `3 minutes`
- `5 minutes`

Longer sessions generate more words, numbers, symbols, and difficult terms so you can keep typing for the full time.

Controls:

- `Up / Down`: move
- `Enter`: select
- `h`: help
- `q` or `Esc`: quit
- `Ctrl+C`: quit

## Typing

- Current character is yellow and bold
- Future characters are gray
- Correct characters are green
- Mistakes are white on red
- Normal play advances after a mistake
- Practice mode waits for the correct key
- `Backspace`: undo
- `Esc`: return to the title menu

WPM uses `(typed chars - misses) / (5 * minutes)`.

`Play Difficult Words` mixes long scientific medicine names, biological organism names, and other hard field terms with doses, strain IDs, numbers, and symbols.

## Config

- `Timeout`: seconds, `0` means no time limit
- `TextScale`: target length is about `TextScale * 5` characters
- `RhythmSpeed`: `1` to `5` characters per second
- `Freq`: typing click frequency in Hz
- `SoundEnabled`: `true` or `false`

Saved files:

- Windows: `%APPDATA%\typing-master-pro\config.json` and `history.json`
- Linux: `~/.config/typing-master-pro/config.json` and `history.json`

Practice and rhythm results are not saved to timed history.

## Tests

```shell
cargo test
```
