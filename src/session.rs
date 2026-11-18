use crate::bridge::TabId;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;

const FORMAT_VERSION: u8 = 2;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedTab {
    pub id: TabId,
    pub title: String,
    pub uri: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSession {
    pub format_version: u8,
    pub tabs: Vec<SavedTab>,
    pub active: Option<TabId>,
}

impl Default for SavedSession {
    fn default() -> Self {
        Self {
            format_version: FORMAT_VERSION,
            tabs: Vec::new(),
            active: None,
        }
    }
}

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

    /// Deliberately do not reinterpret the data model from the retired native
    /// chrome. An older `session.json` starts this architecture with one blank
    /// tab and is replaced on the next normal-session save.
    pub fn load(&self) -> SavedSession {
        let path = self.root.join("session.json");
        let Ok(bytes) = fs::read(path) else {
            return SavedSession::default();
        };
        let Ok(session) = serde_json::from_slice::<SavedSession>(&bytes) else {
            return SavedSession::default();
        };
        if session.format_version == FORMAT_VERSION {
            session
        } else {
            SavedSession::default()
        }
    }

    pub fn save(&self, session: &SavedSession) {
        let path = self.root.join("session.json");
        let temporary = self.root.join("session.json.tmp");
        if let Ok(data) = serde_json::to_vec_pretty(session) {
            if fs::write(&temporary, data).is_ok() {
                let _ = fs::rename(temporary, path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SavedSession;

    #[test]
    fn new_sessions_are_marked_for_the_html_chrome_architecture() {
        assert_eq!(SavedSession::default().format_version, 2);
    }
}
