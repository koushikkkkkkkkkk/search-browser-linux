use crate::model::{Bookmark, HistoryEntry, Preferences, SavedSession};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn open() -> io::Result<Self> {
        let root = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("sable");
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn load_session(&self) -> SavedSession {
        self.read("session.json").unwrap_or_default()
    }

    pub fn save_session(&self, session: &SavedSession) {
        self.write("session.json", session);
    }

    pub fn load_bookmarks(&self) -> Vec<Bookmark> {
        self.read("bookmarks.json").unwrap_or_default()
    }

    pub fn save_bookmarks(&self, bookmarks: &[Bookmark]) {
        self.write("bookmarks.json", bookmarks);
    }

    pub fn load_history(&self) -> Vec<HistoryEntry> {
        self.read("history.json").unwrap_or_default()
    }

    pub fn save_history(&self, history: &[HistoryEntry]) {
        self.write("history.json", history);
    }

    pub fn load_preferences(&self) -> Preferences {
        self.read("preferences.json").unwrap_or_default()
    }

    pub fn save_preferences(&self, preferences: &Preferences) {
        self.write("preferences.json", preferences);
    }

    pub fn extensions_directory(&self) -> PathBuf {
        let directory = self.root.join("extensions");
        let _ = fs::create_dir_all(&directory);
        directory
    }

    fn read<T: DeserializeOwned + Default>(&self, name: &str) -> Option<T> {
        let data = fs::read(self.root.join(name)).ok()?;
        serde_json::from_slice(&data).ok()
    }

    fn write<T: Serialize + ?Sized>(&self, name: &str, value: &T) {
        let path = self.root.join(name);
        let temporary = path.with_extension("tmp");
        if let Ok(serialized) = serde_json::to_vec_pretty(value) {
            if fs::write(&temporary, serialized).is_ok() {
                let _ = fs::rename(temporary, path);
            }
        }
    }
}

pub fn unix_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}
