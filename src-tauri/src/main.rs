#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod best;
mod game;

use std::sync::Mutex;

use best::Best;
use game::{Game, Level, Status, View};
use serde::Serialize;
use tauri::{Manager, State};

struct Session {
    game: Game,
    best: Best,
}

#[derive(Serialize)]
struct Reply {
    #[serde(flatten)]
    view: View,
    best: Option<u64>,
    /// True only in the reply to the dig that won the game in record time.
    record: bool,
}

impl Session {
    fn reply(&self) -> Reply {
        let view = self.game.view();
        Reply {
            best: self.best.get(view.level),
            record: false,
            view,
        }
    }
}

#[tauri::command]
fn new_game(level: Level, session: State<Mutex<Session>>) -> Reply {
    let mut session = session.lock().unwrap();
    session.game = Game::new(level);
    session.reply()
}

#[tauri::command]
fn dig(cell: usize, session: State<Mutex<Session>>) -> Reply {
    let mut session = session.lock().unwrap();
    let was_won = session.game.view().status == Status::Won;
    session.game.dig(cell);
    let View {
        level,
        status,
        seconds,
        ..
    } = session.game.view();
    let record = !was_won && status == Status::Won && session.best.submit(level, seconds);
    Reply {
        record,
        ..session.reply()
    }
}

#[tauri::command]
fn flag(cell: usize, session: State<Mutex<Session>>) -> Reply {
    let mut session = session.lock().unwrap();
    session.game.flag(cell);
    session.reply()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let best = Best::load(app.path().app_data_dir()?.join("best.json"));
            app.manage(Mutex::new(Session {
                game: Game::new(Level::Beginner),
                best,
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![new_game, dig, flag])
        .run(tauri::generate_context!())
        .expect("error while starting Ferris Minesweeper");
}
