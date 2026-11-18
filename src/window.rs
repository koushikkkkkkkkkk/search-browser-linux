use crate::bridge::{self, ChromeAction, ChromeState, ChromeTab, TabId};
use crate::session::{SavedSession, SavedTab, Store};
use gtk::gio;
use gtk::prelude::*;
use gtk::{gdk, Application, ApplicationWindow, Box as GtkBox, Orientation};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use webkit6::prelude::*;
use webkit6::{LoadEvent, NetworkSession, UserContentManager, WebView};

const NEW_TAB_URI: &str = "sable://new-tab";
const CHROME_DOCUMENT: &str = include_str!("../ui/chrome.html");
const NEW_TAB_DOCUMENT: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="color-scheme" content="light dark">
<title>New Tab</title>
<style>
  :root { color-scheme: light dark; }
  * { box-sizing: border-box; }
  html, body { width: 100%; height: 100%; margin: 0; }
  body {
    display: grid;
    place-items: center;
    background: #fff;
    color: #202124;
    font: 15px/1.5 Inter, system-ui, sans-serif;
  }
  main { width: min(560px, calc(100% - 48px)); padding: 28px; }
  .mark { color: #8d765f; font-size: 12px; font-weight: 750; letter-spacing: .16em; text-transform: uppercase; }
  h1 { margin: 10px 0 6px; font-size: 27px; font-weight: 620; letter-spacing: -.035em; }
  p { margin: 0; color: #6e7075; }
  kbd { padding: 2px 6px; border: 1px solid #dedfe1; border-radius: 5px; background: #f5f5f5; color: #303136; font: 12px ui-monospace, monospace; }
  @media (prefers-color-scheme: dark) {
    body { background: #1d1e21; color: #f1f2f3; }
    p { color: #a6a8ad; }
    kbd { background: #292a2e; border-color: #393b40; color: #f1f2f3; }
  }
</style>
</head>
<body>
<main>
  <div class="mark">Sable</div>
  <h1>A quieter way to browse.</h1>
  <p>Use the address field to search or enter a URL. Press <kbd>Ctrl</kbd> <kbd>L</kbd> from any page to return to it.</p>
</main>
</body>
</html>"#;

struct Ui {
    window: ApplicationWindow,
    chrome: WebView,
    page_host: GtkBox,
}

struct BrowserTab {
    id: TabId,
    title: String,
    uri: String,
    private: bool,
    stage: GtkBox,
    view: Option<WebView>,
}

struct BrowserState {
    tabs: Vec<BrowserTab>,
    active: Option<TabId>,
    next_tab_id: TabId,
    status: String,
    loading: bool,
}

impl BrowserState {
    fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            next_tab_id: 1,
            status: "Ready".to_owned(),
            loading: false,
        }
    }

    fn reserve_id(&mut self, requested: Option<TabId>) -> TabId {
        if let Some(id) = requested {
            self.next_tab_id = self.next_tab_id.max(id.saturating_add(1));
            id
        } else {
            let id = self.next_tab_id;
            self.next_tab_id = self.next_tab_id.saturating_add(1);
            id
        }
    }

    fn tab(&self, id: TabId) -> Option<&BrowserTab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    fn tab_mut(&mut self, id: TabId) -> Option<&mut BrowserTab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    fn snapshot(&self) -> SavedSession {
        SavedSession {
            format_version: 2,
            tabs: self
                .tabs
                .iter()
                .filter(|tab| !tab.private)
                .map(|tab| SavedTab {
                    id: tab.id,
                    title: tab.title.clone(),
                    uri: tab.uri.clone(),
                })
                .collect(),
            active: self
                .active
                .filter(|id| self.tab(*id).is_some_and(|tab| !tab.private)),
        }
    }
}

/// Native controller for the Option B split architecture:
///
/// - `chrome` is one trusted, local HTML/CSS WebKit document.
/// - page tabs are ordinary, separate WebKit views held by GTK.
/// - the two sides exchange a tiny JSON action/state protocol only.
///
/// In particular, untrusted websites are never loaded in the chrome view and
/// cannot send browser commands through its `UserContentManager`.
pub struct BrowserWindow {
    store: Store,
    normal_session: NetworkSession,
    private_session: NetworkSession,
    state: RefCell<BrowserState>,
    chrome_ready: Cell<bool>,
    /// Exactly one page stage is parented into the direct GTK page host. The
    /// inactive stages retain their WebKit view but are detached rather than
    /// composited inside a GtkStack.
    attached_tab: Cell<Option<TabId>>,
    ui: Ui,
}

impl BrowserWindow {
    pub fn present(application: &Application, store: Store) -> Rc<Self> {
        let normal_session =
            NetworkSession::default().expect("WebKit did not provide a default network session");
        normal_session.set_itp_enabled(true);
        let private_session = NetworkSession::new_ephemeral();
        private_session.set_itp_enabled(true);

        let window = ApplicationWindow::builder()
            .application(application)
            .title("Sable")
            .default_width(1240)
            .default_height(800)
            .build();
        window.set_widget_name("sable-root");

        let host = GtkBox::new(Orientation::Horizontal, 0);
        host.set_widget_name("sable-browser-host");
        host.set_hexpand(true);
        host.set_vexpand(true);

        let chrome_manager = UserContentManager::new();
        let chrome = WebView::builder()
            .user_content_manager(&chrome_manager)
            .build();
        chrome.set_widget_name("sable-chrome-view");
        chrome.set_hexpand(true);
        chrome.set_vexpand(true);
        chrome.set_background_color(&gdk::RGBA::new(0.968, 0.968, 0.968, 1.0));

        let chrome_shell = GtkBox::new(Orientation::Vertical, 0);
        chrome_shell.set_widget_name("sable-chrome-shell");
        chrome_shell.set_width_request(252);
        chrome_shell.set_vexpand(true);
        chrome_shell.append(&chrome);

        // A direct, one-child page host is intentional. The target compositor
        // showed GtkStack/WebKit allocations that covered only a corner of the
        // right pane, leaving the rest of the toplevel transparent. Keeping
        // the active native WebKit widget as the host's only child gives it the
        // entire remaining allocation and leaves no intermediate compositing
        // surface between the page and the window.
        let page_host = GtkBox::new(Orientation::Vertical, 0);
        page_host.set_widget_name("sable-page-host");
        page_host.set_hexpand(true);
        page_host.set_vexpand(true);

        host.append(&chrome_shell);
        host.append(&page_host);
        window.set_child(Some(&host));

        let browser = Rc::new(Self {
            store,
            normal_session,
            private_session,
            state: RefCell::new(BrowserState::new()),
            chrome_ready: Cell::new(false),
            attached_tab: Cell::new(None),
            ui: Ui {
                window,
                chrome,
                page_host,
            },
        });

        Self::connect_chrome(&browser, &chrome_manager);
        Self::connect_actions(&browser, application);
        browser.restore_session();
        browser.load_chrome();
        browser.ui.window.present();
        browser
    }

    fn connect_chrome(this: &Rc<Self>, manager: &UserContentManager) {
        let weak = Rc::downgrade(this);
        manager.connect_script_message_received(Some("sable"), move |_, value| {
            let Some(browser) = weak.upgrade() else {
                return;
            };
            let message = value.to_str();
            match bridge::parse_action(message.as_str()) {
                Ok(action) => browser.handle_chrome_action(action),
                Err(error) => eprintln!("Sable ignored an invalid chrome message: {error}"),
            }
        });

        if !manager.register_script_message_handler("sable", None) {
            eprintln!("Sable could not register the local chrome message bridge");
        }

        let weak = Rc::downgrade(this);
        this.ui.chrome.connect_load_changed(move |_, event| {
            if event == LoadEvent::Finished {
                if let Some(browser) = weak.upgrade() {
                    browser.chrome_ready.set(true);
                    browser.sync_chrome_state();
                }
            }
        });
    }

    fn connect_actions(this: &Rc<Self>, application: &Application) {
        let new_tab = gio::SimpleAction::new("new-tab", None);
        let weak = Rc::downgrade(this);
        new_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.add_tab("New Tab", NEW_TAB_URI, false, None, true);
                browser.focus_chrome_address();
            }
        });
        this.ui.window.add_action(&new_tab);
        application.set_accels_for_action("win.new-tab", &["<Primary>t"]);

        let private_tab = gio::SimpleAction::new("new-private-tab", None);
        let weak = Rc::downgrade(this);
        private_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.add_tab("Private Tab", NEW_TAB_URI, true, None, true);
                browser.focus_chrome_address();
            }
        });
        this.ui.window.add_action(&private_tab);
        application.set_accels_for_action("win.new-private-tab", &["<Primary><Shift>t"]);

        let close_tab = gio::SimpleAction::new("close-tab", None);
        let weak = Rc::downgrade(this);
        close_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                let active = browser.state.borrow().active;
                if let Some(id) = active {
                    browser.close_tab(id);
                }
            }
        });
        this.ui.window.add_action(&close_tab);
        application.set_accels_for_action("win.close-tab", &["<Primary>w"]);

        let focus_address = gio::SimpleAction::new("focus-address", None);
        let weak = Rc::downgrade(this);
        focus_address.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.focus_chrome_address();
            }
        });
        this.ui.window.add_action(&focus_address);
        application.set_accels_for_action("win.focus-address", &["<Primary>l"]);

        let back = gio::SimpleAction::new("go-back", None);
        let weak = Rc::downgrade(this);
        back.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.go_back();
            }
        });
        this.ui.window.add_action(&back);
        application.set_accels_for_action("win.go-back", &["<Alt>Left"]);

        let forward = gio::SimpleAction::new("go-forward", None);
        let weak = Rc::downgrade(this);
        forward.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.go_forward();
            }
        });
        this.ui.window.add_action(&forward);
        application.set_accels_for_action("win.go-forward", &["<Alt>Right"]);

        let reload = gio::SimpleAction::new("reload", None);
        let weak = Rc::downgrade(this);
        reload.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.reload();
            }
        });
        this.ui.window.add_action(&reload);
        application.set_accels_for_action("win.reload", &["<Primary>r"]);
    }

    fn load_chrome(&self) {
        self.ui
            .chrome
            .load_html(CHROME_DOCUMENT, Some("sable://chrome/"));
    }

    fn restore_session(self: &Rc<Self>) {
        let session = self.store.load();
        let fallback = session.tabs.first().map(|tab| tab.id);
        for tab in session.tabs {
            self.add_tab(&tab.title, &tab.uri, false, Some(tab.id), false);
        }

        let active = session
            .active
            .filter(|id| self.state.borrow().tab(*id).is_some())
            .or(fallback);
        if let Some(id) = active {
            self.activate_tab(id);
        } else {
            self.add_tab("New Tab", NEW_TAB_URI, false, None, true);
        }
    }

    fn add_tab(
        self: &Rc<Self>,
        title: &str,
        uri: &str,
        private: bool,
        restored_id: Option<TabId>,
        select: bool,
    ) -> TabId {
        let id = self.state.borrow_mut().reserve_id(restored_id);
        let stage = GtkBox::new(Orientation::Vertical, 0);
        stage.set_widget_name("sable-page-stage");
        stage.set_hexpand(true);
        stage.set_vexpand(true);

        self.state.borrow_mut().tabs.push(BrowserTab {
            id,
            title: title.to_owned(),
            uri: uri.to_owned(),
            private,
            stage,
            view: None,
        });

        if select {
            self.activate_tab(id);
        } else {
            self.persist();
            self.sync_chrome_state();
        }
        id
    }

    fn activate_tab(self: &Rc<Self>, id: TabId) {
        if self.state.borrow().tab(id).is_none() {
            return;
        }
        self.state.borrow_mut().active = Some(id);
        if self.hydrate_tab(id).is_none() {
            return;
        }
        self.attach_tab(id);
        self.persist();
        self.sync_chrome_state();
    }

    fn attach_tab(&self, id: TabId) {
        let previous = self.attached_tab.replace(Some(id));
        if previous == Some(id) {
            return;
        }

        if let Some(previous) = previous {
            let stage = self
                .state
                .borrow()
                .tab(previous)
                .map(|tab| tab.stage.clone());
            if let Some(stage) = stage {
                self.ui.page_host.remove(&stage);
            }
        }

        let stage = self
            .state
            .borrow()
            .tab(id)
            .map(|tab| tab.stage.clone());
        if let Some(stage) = stage {
            self.ui.page_host.append(&stage);
        }
    }

    fn hydrate_tab(self: &Rc<Self>, id: TabId) -> Option<WebView> {
        if let Some(view) = self.state.borrow().tab(id).and_then(|tab| tab.view.clone()) {
            return Some(view);
        }

        let (uri, private, stage) = {
            let state = self.state.borrow();
            let tab = state.tab(id)?;
            (tab.uri.clone(), tab.private, tab.stage.clone())
        };
        let view = self.build_page_view(private);
        stage.append(&view);
        if let Some(tab) = self.state.borrow_mut().tab_mut(id) {
            tab.view = Some(view.clone());
        } else {
            stage.remove(&view);
            return None;
        }
        self.connect_page_view(id, &view);

        if is_new_tab_uri(&uri) {
            view.load_html(NEW_TAB_DOCUMENT, Some(NEW_TAB_URI));
        } else {
            view.load_uri(&uri);
        }
        Some(view)
    }

    fn build_page_view(&self, private: bool) -> WebView {
        let session = if private {
            &self.private_session
        } else {
            &self.normal_session
        };
        let view = WebView::builder().network_session(session).build();
        view.set_widget_name("sable-page-view");
        view.set_hexpand(true);
        view.set_vexpand(true);
        // Explicit alpha one is important on Hyprland and other compositors:
        // neither a newly-created WebKit page nor its GTK staging surface may
        // blend with the desktop while the first frame is pending.
        view.set_background_color(&gdk::RGBA::new(1.0, 1.0, 1.0, 1.0));
        view
    }

    fn connect_page_view(self: &Rc<Self>, id: TabId, view: &WebView) {
        let weak = Rc::downgrade(self);
        view.connect_load_changed(move |view, event| {
            if let Some(browser) = weak.upgrade() {
                browser.page_load_changed(id, view, event);
            }
        });

        let weak = Rc::downgrade(self);
        view.connect_title_notify(move |view| {
            if let Some(browser) = weak.upgrade() {
                let title = view.title().unwrap_or_default().to_string();
                browser.update_tab_title(id, title);
            }
        });

        let weak = Rc::downgrade(self);
        view.connect_uri_notify(move |view| {
            if let Some(browser) = weak.upgrade() {
                let uri = view.uri().unwrap_or_default().to_string();
                browser.update_tab_uri(id, uri);
            }
        });

        // A new application should not silently grant camera, microphone, or
        // geolocation while the dedicated permission UI is still unbuilt.
        view.connect_permission_request(|_, request| {
            request.deny();
            true
        });
    }

    fn page_load_changed(&self, id: TabId, view: &WebView, event: LoadEvent) {
        let active = self.state.borrow().active == Some(id);
        if !active {
            return;
        }

        let mut state = self.state.borrow_mut();
        match event {
            LoadEvent::Started => {
                state.loading = true;
                state.status = "Loading…".to_owned();
            }
            LoadEvent::Finished => {
                state.loading = false;
                let uri = view.uri().unwrap_or_default();
                state.status = if is_new_tab_uri(uri.as_str()) {
                    "Ready".to_owned()
                } else {
                    display_host(uri.as_str())
                };
            }
            _ => return,
        }
        drop(state);
        self.persist();
        self.sync_chrome_state();
    }

    fn update_tab_title(&self, id: TabId, title: String) {
        if title.trim().is_empty() {
            return;
        }
        {
            let mut state = self.state.borrow_mut();
            let Some(tab) = state.tab_mut(id) else {
                return;
            };
            tab.title = title;
        }
        self.persist();
        // Titles are visible in every tab row, including background tabs.
        self.sync_chrome_state();
    }

    fn update_tab_uri(&self, id: TabId, uri: String) {
        if uri.is_empty() {
            return;
        }
        let active = {
            let mut state = self.state.borrow_mut();
            let Some(tab) = state.tab_mut(id) else {
                return;
            };
            tab.uri = uri;
            state.active == Some(id)
        };
        self.persist();
        if active {
            self.sync_chrome_state();
        }
    }

    fn handle_chrome_action(self: &Rc<Self>, action: ChromeAction) {
        match action {
            ChromeAction::NewTab { private } => {
                self.add_tab(
                    if private { "Private Tab" } else { "New Tab" },
                    NEW_TAB_URI,
                    private,
                    None,
                    true,
                );
                self.focus_chrome_address();
            }
            ChromeAction::SelectTab { id } => self.activate_tab(id),
            ChromeAction::CloseTab { id } => self.close_tab(id),
            ChromeAction::Navigate { value } => self.navigate_active(&value),
            ChromeAction::Back => self.go_back(),
            ChromeAction::Forward => self.go_forward(),
            ChromeAction::Reload => self.reload(),
        }
    }

    fn close_tab(self: &Rc<Self>, id: TabId) {
        let (stage, was_active, replacement, empty_after) = {
            let mut state = self.state.borrow_mut();
            let Some(index) = state.tabs.iter().position(|tab| tab.id == id) else {
                return;
            };
            let was_active = state.active == Some(id);
            let removed = state.tabs.remove(index);
            let replacement = if was_active {
                state
                    .tabs
                    .get(index)
                    .or_else(|| {
                        index
                            .checked_sub(1)
                            .and_then(|previous| state.tabs.get(previous))
                    })
                    .map(|tab| tab.id)
            } else {
                state.active
            };
            state.active = replacement;
            (
                removed.stage,
                was_active,
                replacement,
                state.tabs.is_empty(),
            )
        };
        if self.attached_tab.get() == Some(id) {
            self.ui.page_host.remove(&stage);
            self.attached_tab.set(None);
        }

        if empty_after {
            self.add_tab("New Tab", NEW_TAB_URI, false, None, true);
        } else if was_active {
            if let Some(next) = replacement {
                self.activate_tab(next);
            }
        } else {
            self.persist();
            self.sync_chrome_state();
        }
    }

    fn navigate_active(self: &Rc<Self>, input: &str) {
        let uri = normalize_address(input);
        if uri.is_empty() {
            return;
        }
        let active = match self.state.borrow().active {
            Some(id) => id,
            None => return,
        };
        if let Some(tab) = self.state.borrow_mut().tab_mut(active) {
            tab.uri = uri.clone();
            tab.title = display_host(&uri);
        }
        {
            let mut state = self.state.borrow_mut();
            state.loading = true;
            state.status = "Loading…".to_owned();
        }
        if let Some(view) = self.hydrate_tab(active) {
            view.load_uri(&uri);
        }
        self.persist();
        self.sync_chrome_state();
    }

    fn go_back(self: &Rc<Self>) {
        self.with_active_view(|view| {
            if view.can_go_back() {
                view.go_back();
            }
        });
    }

    fn go_forward(self: &Rc<Self>) {
        self.with_active_view(|view| {
            if view.can_go_forward() {
                view.go_forward();
            }
        });
    }

    fn reload(self: &Rc<Self>) {
        self.with_active_view(|view| view.reload());
    }

    fn with_active_view(self: &Rc<Self>, action: impl FnOnce(&WebView)) {
        let Some(id) = self.state.borrow().active else {
            return;
        };
        if let Some(view) = self.hydrate_tab(id) {
            action(&view);
            self.sync_chrome_state();
        }
    }

    fn focus_chrome_address(&self) {
        self.ui.chrome.evaluate_javascript(
            "window.sable && window.sable.focusAddress && window.sable.focusAddress();",
            None,
            Some("sable://chrome/"),
            gio::Cancellable::NONE,
            |_| {},
        );
    }

    fn persist(&self) {
        self.store.save(&self.state.borrow().snapshot());
    }

    fn sync_chrome_state(&self) {
        if !self.chrome_ready.get() {
            return;
        }

        let (tabs, active, url, status, loading, active_view) = {
            let state = self.state.borrow();
            let active_view = state
                .active
                .and_then(|id| state.tab(id))
                .and_then(|tab| tab.view.clone());
            (
                state
                    .tabs
                    .iter()
                    .map(|tab| ChromeTab {
                        id: tab.id,
                        title: tab.title.clone(),
                        private: tab.private,
                    })
                    .collect(),
                state.active,
                state
                    .active
                    .and_then(|id| state.tab(id))
                    .map(|tab| display_url(&tab.uri))
                    .unwrap_or_default(),
                state.status.clone(),
                state.loading,
                active_view,
            )
        };

        let state = ChromeState {
            tabs,
            active,
            url,
            status,
            can_go_back: active_view.as_ref().is_some_and(|view| view.can_go_back()),
            can_go_forward: active_view
                .as_ref()
                .is_some_and(|view| view.can_go_forward()),
            loading,
        };
        let Ok(json) = serde_json::to_string(&state) else {
            return;
        };
        let script = format!("window.sable && window.sable.receiveState({json});");
        self.ui.chrome.evaluate_javascript(
            &script,
            None,
            Some("sable://chrome/"),
            gio::Cancellable::NONE,
            |_| {},
        );
    }
}

fn is_new_tab_uri(uri: &str) -> bool {
    uri.starts_with(NEW_TAB_URI)
}

fn display_url(uri: &str) -> String {
    if is_new_tab_uri(uri) {
        String::new()
    } else {
        uri.to_owned()
    }
}

fn display_host(uri: &str) -> String {
    let without_scheme = uri.split_once("://").map(|(_, rest)| rest).unwrap_or(uri);
    let host = without_scheme.split('/').next().unwrap_or_default();
    (if host.is_empty() { "New Tab" } else { host }).to_owned()
}

fn normalize_address(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return String::new();
    }
    if input.starts_with("http://")
        || input.starts_with("https://")
        || input.starts_with("file://")
        || input.starts_with("about:")
    {
        return input.to_owned();
    }
    if input.starts_with("localhost") || input.starts_with("127.") || input.starts_with("[::1]") {
        return format!("http://{input}");
    }
    if !input.contains(char::is_whitespace) && input.contains('.') {
        return format!("https://{input}");
    }
    format!("https://duckduckgo.com/?q={}", percent_encode_query(input))
}

fn percent_encode_query(input: &str) -> String {
    input
        .bytes()
        .fold(String::with_capacity(input.len()), |mut encoded, byte| {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    encoded.push(byte as char)
                }
                b' ' => encoded.push('+'),
                _ => {
                    const HEX: &[u8; 16] = b"0123456789ABCDEF";
                    encoded.push('%');
                    encoded.push(HEX[(byte >> 4) as usize] as char);
                    encoded.push(HEX[(byte & 0x0f) as usize] as char);
                }
            }
            encoded
        })
}

#[cfg(test)]
mod tests {
    use super::{display_host, normalize_address, percent_encode_query};

    #[test]
    fn recognizes_addresses_and_searches() {
        assert_eq!(
            normalize_address("example.com/path"),
            "https://example.com/path"
        );
        assert_eq!(
            normalize_address("https://example.com"),
            "https://example.com"
        );
        assert_eq!(normalize_address("localhost:3000"), "http://localhost:3000");
        assert_eq!(
            normalize_address("quiet web browser"),
            "https://duckduckgo.com/?q=quiet+web+browser"
        );
    }

    #[test]
    fn encodes_a_search_query_without_leaking_control_characters() {
        assert_eq!(percent_encode_query("tea & biscuits"), "tea+%26+biscuits");
    }

    #[test]
    fn formats_a_short_tab_title_from_a_uri() {
        assert_eq!(display_host("https://example.com/a/page"), "example.com");
        assert_eq!(display_host("about:blank"), "about:blank");
    }
}
