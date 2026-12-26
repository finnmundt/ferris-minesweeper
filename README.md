# Ferris Minesweeper

Classic Minesweeper as a tiny desktop app, watched over by a pixel Ferris, the Rust crab.

[![CI](https://github.com/finnmundt/ferris-minesweeper/actions/workflows/ci.yml/badge.svg)](https://github.com/finnmundt/ferris-minesweeper/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/finnmundt/ferris-minesweeper)](https://github.com/finnmundt/ferris-minesweeper/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-f7642a)](LICENSE)

<img src="docs/playing.png" width="276" alt="A running Beginner game with four flags and a calm Ferris above the board"> <img src="docs/won.png" width="276" alt="A won game with a new record, Ferris wears sunglasses">

## Features

- Three levels: Beginner (9×9, 10 mines), Intermediate (16×16, 40) and Expert (30×16, 99)
- The first tile is never a mine
- Play in a window that fits the board or fill the whole screen, everything scales along
- Ferris reacts: nervous while you press a tile, sunglasses when you win, knocked out when you lose
- Best time per level, saved on your computer
- 8-bit sounds that can be muted
- Playable with mouse, trackpad or keyboard
- Downloads of 1 to 2 MB, works offline, uses practically no CPU while it waits for you

## Install

Download the file for your system from the [latest release](https://github.com/finnmundt/ferris-minesweeper/releases/latest).

| System | File | First start |
|---|---|---|
| macOS 12 or later, Apple silicon and Intel | `.dmg` | macOS blocks the app because it isn't notarized. Open it once, then go to System Settings → Privacy & Security and click Open Anyway. |
| Windows 10 or 11 | `.exe` | SmartScreen warns because the installer isn't signed. Click More info → Run anyway. |
| Debian, Ubuntu | `.deb` | `sudo apt install ./<file>.deb` |
| Fedora | `.rpm` | `sudo dnf install ./<file>.rpm` |

## How to play

Clear every tile that has no mine under it. A number tells you how many of the surrounding tiles hide one.

| Action | Mouse | Keyboard |
|---|---|---|
| Dig | Left click | Space or Enter |
| Set or remove a flag | Right click, two-finger click or Ctrl+click | F |
| Open everything around a number | Click the number | Space or Enter on the number |
| New game | Click Ferris | N |
| Move | | Arrow keys |
| Zoom in, out, back to normal | | Ctrl or Cmd with +, − or 0 |

Opening everything around a number ("chording") is the quick way to play. It works once the number has as many flags around it as it says, and one wrong flag costs you the game. Hold the mouse button on a number to see which tiles it would open.

Best times are kept in `best.json`. Delete the file to reset them.

- macOS: `~/Library/Application Support/io.github.finnmundt.ferris-minesweeper/`
- Windows: `%APPDATA%\io.github.finnmundt.ferris-minesweeper\`
- Linux: `~/.local/share/io.github.finnmundt.ferris-minesweeper/`

## Development

You need [Rust](https://rustup.rs) 1.92 or later, [Node.js](https://nodejs.org) 22.12 or later and the [system packages for Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/finnmundt/ferris-minesweeper.git
cd ferris-minesweeper
npm install
npm run tauri dev
```

| Command | What it does |
|---|---|
| `npm run tauri dev` | Starts the app and reloads it when the code changes |
| `npm run tauri build` | Builds the app and installers into `src-tauri/target/release/bundle/` |
| `npm run check` | Type-checks the UI |
| `npm test` | Tests the window sizes, zoom and pressed tiles |
| `npm run build` | Builds the UI, needed once before the Rust commands below |
| `cargo test` in `src-tauri/` | Tests the rules and the best times |
| `cargo clippy --all-targets` in `src-tauri/` | Lints the Rust code |

The game runs entirely in Rust with [Tauri](https://tauri.app). The Svelte UI draws what Rust reports and never learns where the mines are before the game is over.

- `src-tauri/src/game.rs`: rules
- `src-tauri/src/best.rs`: best times
- `src-tauri/src/main.rs`: app window and the commands the UI can call
- `src/App.svelte`: UI
- `src/sprites.ts`: Ferris, flag and mine as text
- `src/sound.ts`: sounds as lists of notes

## Contributing

Bug reports and pull requests are welcome. For anything bigger than a fix, open an issue first.

## License

[MIT](LICENSE). Ferris was created by [Karen Rustad Tölva](https://rustacean.net) and is in the public domain. The font is [Press Start 2P](https://fonts.google.com/specimen/Press+Start+2P) by CodeMan38, under the SIL Open Font License.
