//! Best times, kept in one small JSON file.

use std::{collections::HashMap, fs, io, path::PathBuf};

use crate::game::Level;

pub struct Best {
    path: PathBuf,
    times: HashMap<Level, u64>,
}

impl Best {
    /// A missing or damaged file counts as "no best times yet".
    pub fn load(path: PathBuf) -> Self {
        let times = fs::read(&path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self { path, times }
    }

    pub fn get(&self, level: Level) -> Option<u64> {
        self.times.get(&level).copied()
    }

    /// Records a win and returns whether it is a new record.
    pub fn submit(&mut self, level: Level, seconds: u64) -> bool {
        if self.get(level).is_some_and(|best| best <= seconds) {
            return false;
        }
        self.times.insert(level, seconds);
        if let Err(error) = self.save() {
            eprintln!("could not save best times: {error}");
        }
        true
    }

    /// Writes a new file and swaps it in, so a crash can't leave a half-written one.
    fn save(&self) -> io::Result<()> {
        if let Some(folder) = self.path.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = self.path.with_extension("tmp");
        fs::write(&new, serde_json::to_vec(&self.times)?)?;
        fs::rename(new, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("ferris-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder.join("best.json")
    }

    #[test]
    fn records_survive_a_restart() {
        let path = temp_file("restart");
        let mut best = Best::load(path.clone());
        assert_eq!(best.get(Level::Beginner), None);
        assert!(best.submit(Level::Beginner, 20));
        assert!(!best.submit(Level::Beginner, 20));
        assert!(!best.submit(Level::Beginner, 21));
        assert!(best.submit(Level::Beginner, 9));
        assert!(best.submit(Level::Expert, 300));

        let best = Best::load(path);
        assert_eq!(best.get(Level::Beginner), Some(9));
        assert_eq!(best.get(Level::Intermediate), None);
        assert_eq!(best.get(Level::Expert), Some(300));
    }

    #[test]
    fn damaged_file_starts_empty_and_is_replaced() {
        let path = temp_file("damaged");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{\"beginner\":").unwrap();
        let mut best = Best::load(path.clone());
        assert_eq!(best.get(Level::Beginner), None);
        assert!(best.submit(Level::Beginner, 5));
        assert_eq!(Best::load(path).get(Level::Beginner), Some(5));
    }

    #[test]
    fn unwritable_file_still_counts_the_win() {
        let folder = temp_file("unwritable");
        // The target is a folder, so the swap has to fail.
        fs::create_dir_all(folder.join("full")).unwrap();
        let mut best = Best::load(folder);
        assert!(best.submit(Level::Beginner, 5));
        assert_eq!(best.get(Level::Beginner), Some(5));
    }
}
