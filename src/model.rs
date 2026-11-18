use serde::{Deserialize, Serialize};
use webkit6::WebView;

pub type TabId = u64;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TabLayout {
    Side,
    Top,
}

impl Default for TabLayout {
    fn default() -> Self {
        Self::Side
    }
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
    pub view: WebView,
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
    next_tab_id: TabId,
}

impl BrowserState {
    pub fn new(bookmarks: Vec<Bookmark>, history: Vec<HistoryEntry>, layout: TabLayout) -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            layout,
            bookmarks,
            history,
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

    pub fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let id = self.active?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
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
            active: self.active.filter(|active| self.tab(*active).is_some_and(|tab| !tab.private)),
            layout: self.layout.clone(),
        }
    }

    pub fn is_bookmarked(&self, uri: &str) -> bool {
        self.bookmarks.iter().any(|bookmark| bookmark.uri == uri)
    }

    pub fn toggle_bookmark(&mut self, title: String, uri: String, now: u64) {
        if let Some(index) = self.bookmarks.iter().position(|bookmark| bookmark.uri == uri) {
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
