use gtk::Box as GtkBox;
use serde::{Deserialize, Serialize};
use webkit6::WebView;

pub type TabId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub search_template: String,
    pub javascript_enabled: bool,
    pub content_blocking: bool,
    pub allow_permission_requests: bool,
    pub persistent_credentials: bool,
    pub extensions_enabled: bool,
    pub download_directory: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            search_template: "https://duckduckgo.com/?q={query}".to_owned(),
            javascript_enabled: true,
            content_blocking: true,
            allow_permission_requests: false,
            persistent_credentials: true,
            extensions_enabled: true,
            download_directory: default_download_directory(),
        }
    }
}

fn default_download_directory() -> String {
    std::env::var("XDG_DOWNLOAD_DIR")
        .ok()
        .filter(|value| !value.is_empty() && value != "$HOME/Downloads")
        .unwrap_or_else(|| {
            std::env::var("HOME")
                .map(|home| format!("{home}/Downloads"))
                .unwrap_or_else(|_| "Downloads".to_owned())
        })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum TabLayout {
    #[default]
    Side,
    Top,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub id: TabId,
    pub title: String,
    pub uri: String,
    pub pinned: bool,
    pub private: bool,
}

#[derive(Clone)]
pub struct Tab {
    pub id: TabId,
    pub title: String,
    pub uri: String,
    pub pinned: bool,
    pub private: bool,
    pub reader_mode: bool,
    /// Restored tabs keep only their inexpensive session metadata until they
    /// become active. This avoids initializing a WebKit view for every tab at
    /// launch; BrowserWindow builds and attaches the view on first selection.
    pub view: Option<WebView>,
    pub container: GtkBox,
    pub split_view: Option<WebView>,
}

#[derive(Debug, Clone)]
pub struct DownloadRecord {
    pub uri: String,
    pub filename: String,
    pub received_bytes: u64,
    pub finished: bool,
    pub failed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub uri: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub uri: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SavedSession {
    pub tabs: Vec<SavedTab>,
    pub active: Option<TabId>,
    pub layout: TabLayout,
}

pub struct BrowserState {
    pub tabs: Vec<Tab>,
    pub active: Option<TabId>,
    pub layout: TabLayout,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub preferences: Preferences,
    pub downloads: Vec<DownloadRecord>,
    next_tab_id: TabId,
}

impl BrowserState {
    pub fn new(
        bookmarks: Vec<Bookmark>,
        history: Vec<HistoryEntry>,
        layout: TabLayout,
        preferences: Preferences,
    ) -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            layout,
            bookmarks,
            history,
            preferences,
            downloads: Vec::new(),
            next_tab_id: 1,
        }
    }

    pub fn reserve_id(&mut self, preferred: Option<TabId>) -> TabId {
        if let Some(id) = preferred {
            self.next_tab_id = self.next_tab_id.max(id.saturating_add(1));
            id
        } else {
            let id = self.next_tab_id;
            self.next_tab_id = self.next_tab_id.saturating_add(1);
            id
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        let id = self.active?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    pub fn snapshot(&self) -> SavedSession {
        SavedSession {
            tabs: self
                .tabs
                .iter()
                .filter(|tab| !tab.private)
                .map(|tab| SavedTab {
                    id: tab.id,
                    title: tab.title.clone(),
                    uri: tab.uri.clone(),
                    pinned: tab.pinned,
                    private: false,
                })
                .collect(),
            active: self
                .active
                .filter(|active| self.tab(*active).is_some_and(|tab| !tab.private)),
            layout: self.layout.clone(),
        }
    }

    pub fn is_bookmarked(&self, uri: &str) -> bool {
        self.bookmarks.iter().any(|bookmark| bookmark.uri == uri)
    }

    pub fn toggle_bookmark(&mut self, title: String, uri: String, now: u64) {
        if let Some(index) = self
            .bookmarks
            .iter()
            .position(|bookmark| bookmark.uri == uri)
        {
            self.bookmarks.remove(index);
        } else {
            self.bookmarks.push(Bookmark {
                title,
                uri,
                created_at: now,
            });
        }
    }

    pub fn record_visit(&mut self, title: String, uri: String, now: u64) {
        if uri.is_empty() || uri == "about:blank" {
            return;
        }
        self.history.retain(|entry| entry.uri != uri);
        self.history.insert(
            0,
            HistoryEntry {
                title,
                uri,
                visited_at: now,
            },
        );
        self.history.truncate(2_000);
    }
}
