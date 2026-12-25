//! The rules of Minesweeper. Knows nothing about windows, files or the UI.

use std::time::Instant;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Beginner,
    Intermediate,
    Expert,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Nothing dug yet, so no mines are placed and the clock stands still.
    Ready,
    Playing,
    Won,
    Lost,
}

/// Everything the UI may know. Mines only appear once the game is over.
#[derive(Debug, Serialize)]
pub struct View {
    pub level: Level,
    pub width: usize,
    pub status: Status,
    /// Mines minus flags, negative when there are too many flags.
    pub mines_left: i32,
    /// Whole seconds since the first dig, at most 999.
    pub seconds: u64,
    /// One character per cell, row by row: `#` hidden, `F` flag, `0` to `8` open,
    /// and after a loss `*` mine, `!` mine that was dug, `X` wrong flag.
    pub cells: String,
}

pub struct Game {
    level: Level,
    status: Status,
    mines: Vec<bool>,
    open: Vec<bool>,
    flags: Vec<bool>,
    started: Option<Instant>,
    ended: Option<Instant>,
}

/// Width, height and number of mines.
fn size(level: Level) -> (usize, usize, usize) {
    match level {
        Level::Beginner => (9, 9, 10),
        Level::Intermediate => (16, 16, 40),
        Level::Expert => (30, 16, 99),
    }
}

impl Game {
    pub fn new(level: Level) -> Self {
        let (width, height, _) = size(level);
        let empty = vec![false; width * height];
        Self {
            level,
            status: Status::Ready,
            mines: empty.clone(),
            open: empty.clone(),
            flags: empty,
            started: None,
            ended: None,
        }
    }

    /// Digs a hidden cell, or the neighbours of an open number that has all its flags.
    pub fn dig(&mut self, cell: usize) {
        if self.over() || cell >= self.open.len() || self.flags[cell] {
            return;
        }
        if !self.open[cell] {
            if self.status == Status::Ready {
                self.start(cell);
            }
            self.reveal(cell);
        } else {
            let number = self.count(cell, &self.mines);
            if number == 0 || self.count(cell, &self.flags) != number {
                return;
            }
            for neighbour in self.neighbours(cell) {
                self.reveal(neighbour);
            }
        }
        self.settle();
    }

    pub fn flag(&mut self, cell: usize) {
        if !self.over() && self.open.get(cell) == Some(&false) {
            self.flags[cell] = !self.flags[cell];
        }
    }

    pub fn view(&self) -> View {
        let (width, _, mines) = size(self.level);
        let flags = self.flags.iter().filter(|&&flag| flag).count();
        View {
            level: self.level,
            width,
            status: self.status,
            mines_left: mines as i32 - flags as i32,
            seconds: self.seconds_at(Instant::now()),
            cells: (0..self.open.len()).map(|c| self.symbol(c)).collect(),
        }
    }

    /// Places the mines anywhere but on the first dug cell and starts the clock.
    fn start(&mut self, first: usize) {
        let (_, _, mines) = size(self.level);
        let others = (0..self.mines.len()).filter(|&c| c != first);
        for cell in fastrand::choose_multiple(others, mines) {
            self.mines[cell] = true;
        }
        self.status = Status::Playing;
        self.started = Some(Instant::now());
    }

    /// Opens a cell and, from every 0, its neighbours. Flags and open cells stay as they are.
    fn reveal(&mut self, cell: usize) {
        let mut stack = vec![cell];
        while let Some(c) = stack.pop() {
            if self.open[c] || self.flags[c] {
                continue;
            }
            self.open[c] = true;
            if !self.mines[c] && self.count(c, &self.mines) == 0 {
                stack.extend(self.neighbours(c));
            }
        }
    }

    /// Ends the game if the last dig lost or won it.
    fn settle(&mut self) {
        let mut cells = self.open.iter().zip(&self.mines);
        if cells.clone().any(|(&open, &mine)| open && mine) {
            self.status = Status::Lost;
        } else if cells.all(|(&open, &mine)| open || mine) {
            self.status = Status::Won;
            self.flags.clone_from(&self.mines);
        } else {
            return;
        }
        self.ended = Some(Instant::now());
    }

    fn over(&self) -> bool {
        matches!(self.status, Status::Won | Status::Lost)
    }

    // `use<>`: the iterator doesn't borrow the game, so cells can be opened while walking it.
    fn neighbours(&self, cell: usize) -> impl Iterator<Item = usize> + use<> {
        let (width, height, _) = size(self.level);
        let (x, y) = (cell % width, cell / width);
        (y.saturating_sub(1)..=(y + 1).min(height - 1))
            .flat_map(move |ny| {
                (x.saturating_sub(1)..=(x + 1).min(width - 1)).map(move |nx| ny * width + nx)
            })
            .filter(move |&n| n != cell)
    }

    /// How many neighbours of `cell` are set in `marks`.
    fn count(&self, cell: usize, marks: &[bool]) -> u8 {
        self.neighbours(cell).map(|n| u8::from(marks[n])).sum()
    }

    fn symbol(&self, cell: usize) -> char {
        let lost = self.status == Status::Lost;
        match (self.open[cell], self.flags[cell], self.mines[cell]) {
            // A mine is only ever open after it was dug, which loses the game.
            (true, _, true) => '!',
            (true, _, false) => char::from(b'0' + self.count(cell, &self.mines)),
            (false, true, false) if lost => 'X',
            (false, true, _) => 'F',
            (false, false, true) if lost => '*',
            _ => '#',
        }
    }

    fn seconds_at(&self, now: Instant) -> u64 {
        self.started.map_or(0, |started| {
            let until = self.ended.unwrap_or(now);
            until.duration_since(started).as_secs().min(999)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const LEVELS: [Level; 3] = [Level::Beginner, Level::Intermediate, Level::Expert];

    /// A running Beginner game with mines exactly here.
    fn with_mines(mines: [usize; 10]) -> Game {
        let mut game = Game::new(Level::Beginner);
        for cell in mines {
            game.mines[cell] = true;
        }
        game.status = Status::Playing;
        game.started = Some(Instant::now());
        game
    }

    /// Row 4 is a wall of mines and one more sits in the top left corner.
    fn walled() -> Game {
        with_mines([0, 36, 37, 38, 39, 40, 41, 42, 43, 44])
    }

    /// Rows 5 to 8 of `walled` once opened: the numbered border, then zeros.
    const BELOW_WALL: &str = "233333332000000000000000000000000000";

    fn symbol(game: &Game, cell: usize) -> char {
        char::from(game.view().cells.as_bytes()[cell])
    }

    #[test]
    fn first_dig_is_safe_and_places_every_mine() {
        for level in LEVELS {
            let (width, height, mines) = size(level);
            let mut numbered = false;
            for _ in 0..500 {
                let mut game = Game::new(level);
                let cell = fastrand::usize(..width * height);
                game.dig(cell);
                assert_eq!(game.mines.iter().filter(|&&m| m).count(), mines);
                assert!(!game.mines[cell] && game.open[cell]);
                assert!(matches!(game.status, Status::Playing | Status::Won));
                assert_eq!(game.view().cells.len(), width * height);
                numbered |= symbol(&game, cell) != '0';
            }
            // Only the cell itself is protected, not a whole opening around it.
            assert!(numbered);
        }
    }

    #[test]
    fn any_cell_but_the_first_can_hold_a_mine() {
        let mut mined = [false; 81];
        for _ in 0..2000 {
            let mut game = Game::new(Level::Beginner);
            game.dig(40);
            for (seen, &mine) in mined.iter_mut().zip(&game.mines) {
                *seen |= mine;
            }
        }
        assert!(mined.iter().enumerate().all(|(cell, &m)| m == (cell != 40)));
    }

    #[test]
    fn counts_at_corners_and_edges_do_not_wrap() {
        // Mines around three corners, one next to the fourth.
        let mines = [1, 9, 10, 7, 16, 17, 63, 64, 73, 79];
        for (cell, number) in [
            (0, '3'),
            (8, '3'), // cell 9, one index further, is on the next row
            (72, '3'),
            (80, '1'),
            (18, '2'), // cell 17, one index back, is on the previous row
            (26, '2'),
            (4, '0'),
            (74, '2'),
        ] {
            let mut game = with_mines(mines);
            game.dig(cell);
            assert_eq!(symbol(&game, cell), number, "cell {cell}");
        }
    }

    #[test]
    fn expert_neighbours_stay_on_the_board() {
        let game = Game::new(Level::Expert);
        let around = |cell| game.neighbours(cell).collect::<Vec<_>>();
        assert_eq!(around(0), [1, 30, 31]);
        assert_eq!(around(29), [28, 58, 59]);
        assert_eq!(around(479), [448, 449, 478]);
    }

    #[test]
    fn flood_stops_at_numbers() {
        let mut game = walled();
        game.dig(80);
        assert_eq!(game.view().cells, "#".repeat(45) + BELOW_WALL);
        assert_eq!(game.status, Status::Playing);
    }

    #[test]
    fn flood_neither_opens_nor_passes_flags() {
        let mut game = walled();
        for cell in [49, 58, 67, 76] {
            game.flag(cell);
        }
        game.dig(80);
        for cell in 45..81 {
            let expected = match cell % 9 {
                0..4 => '#',
                4 => 'F',
                _ => char::from(BELOW_WALL.as_bytes()[cell - 45]),
            };
            assert_eq!(symbol(&game, cell), expected, "cell {cell}");
        }
    }

    #[test]
    fn opening_every_safe_cell_wins_and_flags_the_mines() {
        let mut game = walled();
        game.flag(36);
        game.dig(80);
        game.dig(8);
        assert_eq!(game.status, Status::Won);
        let view = game.view();
        assert_eq!(view.mines_left, 0);
        let top = "F10000000110000000000000000233333332";
        assert_eq!(view.cells, top.to_owned() + "FFFFFFFFF" + BELOW_WALL);
    }

    #[test]
    fn digging_a_mine_loses_and_reveals() {
        let mut game = walled();
        game.dig(53);
        game.flag(36);
        game.flag(80);
        game.dig(37);
        assert_eq!(game.status, Status::Lost);
        let mut expected = vec!['#'; 81];
        expected[0] = '*';
        expected[36..45].fill('*');
        expected[36] = 'F';
        expected[37] = '!';
        expected[53] = '2';
        expected[80] = 'X';
        assert_eq!(game.view().cells, String::from_iter(expected));
        assert_eq!(game.view().mines_left, 8);
    }

    #[test]
    fn chord_with_right_flags_digs_the_rest() {
        let mut game = walled();
        game.dig(45);
        game.flag(36);
        game.flag(37);
        game.dig(45);
        assert_eq!(game.status, Status::Playing);
        // Cell 54 is a 0, so the chord floods on from it.
        assert_eq!(game.view().cells[45..], *BELOW_WALL);
    }

    #[test]
    fn chord_needs_exactly_as_many_flags_as_the_number() {
        for flags in [&[36][..], &[36, 37, 46]] {
            let mut game = walled();
            game.dig(45);
            for &cell in flags {
                game.flag(cell);
            }
            let before = game.view().cells;
            game.dig(45);
            assert_eq!(game.view().cells, before);
            assert_eq!(game.status, Status::Playing);
        }
    }

    #[test]
    fn chord_with_wrong_flags_loses() {
        let mut game = walled();
        game.dig(45);
        game.flag(36);
        game.flag(46);
        game.dig(45);
        assert_eq!(game.status, Status::Lost);
        for (cell, expected) in [(36, 'F'), (37, '!'), (46, 'X'), (38, '*')] {
            assert_eq!(symbol(&game, cell), expected, "cell {cell}");
        }

        let mut game = walled();
        game.dig(45);
        game.flag(46);
        game.flag(54);
        game.dig(45);
        assert_eq!(game.status, Status::Lost);
        assert_eq!(game.view().cells[36..38], *"!!");
    }

    #[test]
    fn digging_an_open_zero_does_nothing() {
        let mut game = walled();
        game.flag(72);
        game.dig(80);
        game.flag(72);
        game.dig(73);
        assert_eq!(symbol(&game, 72), '#');
    }

    #[test]
    fn flags_toggle_protect_and_count() {
        let mut game = Game::new(Level::Beginner);
        game.flag(3);
        assert_eq!(symbol(&game, 3), 'F');
        game.dig(3);
        assert_eq!(game.status, Status::Ready);
        assert!(!game.mines.contains(&true));
        assert_eq!(game.view().seconds, 0);
        game.flag(3);
        assert_eq!(symbol(&game, 3), '#');
        assert_eq!(game.view().mines_left, 10);
        for cell in 0..12 {
            game.flag(cell);
        }
        assert_eq!(game.view().mines_left, -2);

        let mut game = walled();
        game.dig(45);
        game.flag(45);
        assert_eq!(symbol(&game, 45), '2');
        assert_eq!(game.view().mines_left, 10);
    }

    #[test]
    fn nothing_changes_after_the_end() {
        let mut won = walled();
        won.dig(80);
        won.dig(8);
        let mut lost = walled();
        lost.dig(0);
        for mut game in [won, lost] {
            let (status, cells) = (game.status, game.view().cells);
            for cell in 0..81 {
                game.flag(cell);
                game.dig(cell);
            }
            assert_eq!((game.status, game.view().cells), (status, cells));
        }
    }

    #[test]
    fn out_of_range_cells_are_ignored() {
        let mut game = Game::new(Level::Beginner);
        for cell in [81, usize::MAX] {
            game.dig(cell);
            game.flag(cell);
        }
        assert_eq!(game.status, Status::Ready);
        assert_eq!(game.view().cells, "#".repeat(81));
    }

    #[test]
    fn view_hides_mines_until_the_game_is_over() {
        for level in LEVELS {
            for _ in 0..50 {
                let mut game = Game::new(level);
                let len = game.open.len();
                game.flag(fastrand::usize(..len));
                while matches!(game.status, Status::Ready | Status::Playing) {
                    let cells = game.view().cells;
                    assert!(cells.chars().all(|c| "#F012345678".contains(c)));
                    game.dig(fastrand::usize(..len));
                }
            }
        }
    }

    #[test]
    fn clock_runs_from_the_first_dig_to_the_end() {
        let mut game = Game::new(Level::Beginner);
        let later = |secs| Instant::now() + Duration::from_secs(secs);
        assert_eq!(game.seconds_at(later(60)), 0);

        game = walled();
        let started = game.started.unwrap();
        let after = |secs| started + Duration::from_secs(secs);
        assert_eq!(game.seconds_at(after(5)), 5);
        assert_eq!(game.seconds_at(after(2000)), 999);

        game.dig(0);
        assert!(game.ended.is_some());
        assert_eq!(game.seconds_at(after(100)), 0);
    }
}
