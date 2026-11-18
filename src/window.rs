use crate::model::{Bookmark, BrowserState, HistoryEntry, SavedTab, Tab, TabId, TabLayout};
use crate::storage::{unix_time, Store};
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Entry, Label, Orientation,
    Revealer, ScrolledWindow, Stack,
};
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use webkit6::prelude::*;
use webkit6::{LoadEvent, WebView};

const BLANK_PAGE: &str = "about:blank";
const SEARCH_ENDPOINT: &str = "https://duckduckgo.com/?q=";

struct Ui {
    window: ApplicationWindow,
    sidebar: GtkBox,
    sidebar_tab_slot: GtkBox,
    top_tab_slot: GtkBox,
    tab_list: GtkBox,
    tab_scroller: ScrolledWindow,
    stack: Stack,
    address: Entry,
    status: Label,
    library: Revealer,
    library_list: GtkBox,
}

pub struct BrowserWindow {
    store: Store,
    state: RefCell<BrowserState>,
    ui: Ui,
}

impl BrowserWindow {
    pub fn present(application: &Application, store: Store) -> Rc<Self> {
        let saved = store.load_session();
        let bookmarks = store.load_bookmarks();
        let history = store.load_history();
        let layout = saved.layout.clone();

        let window = ApplicationWindow::builder()
            .application(application)
            .title("Sable")
            .default_width(1180)
            .default_height(780)
            .build();
        window.set_widget_name("sable-root");

        let root = GtkBox::new(Orientation::Horizontal, 0);
        root.set_hexpand(true);
        root.set_vexpand(true);

        let sidebar = GtkBox::new(Orientation::Vertical, 0);
        sidebar.set_widget_name("sable-sidebar");
        sidebar.set_width_request(232);
        sidebar.set_vexpand(true);

        let side_header = GtkBox::new(Orientation::Horizontal, 4);
        side_header.set_widget_name("sable-sidebar-header");
        let brand = Label::new(Some("SABLE"));
        brand.set_widget_name("sable-brand");
        brand.set_halign(Align::Start);
        brand.set_hexpand(true);
        let new_tab = icon_button("+", "New tab", "sable-new-tab");
        let layout_button = icon_button("⇆", "Move tabs between the side and top", "sable-layout");
        side_header.append(&brand);
        side_header.append(&new_tab);
        side_header.append(&layout_button);
        sidebar.append(&side_header);

        let sidebar_tab_slot = GtkBox::new(Orientation::Vertical, 0);
        sidebar_tab_slot.set_vexpand(true);
        let tab_scroller = ScrolledWindow::new();
        tab_scroller.set_widget_name("sable-tab-scroll");
        tab_scroller.set_vexpand(true);
        tab_scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        let tab_list = GtkBox::new(Orientation::Vertical, 0);
        tab_list.set_widget_name("sable-tabs");
        tab_list.set_vexpand(true);
        tab_scroller.set_child(Some(&tab_list));
        sidebar_tab_slot.append(&tab_scroller);
        sidebar.append(&sidebar_tab_slot);

        let page_area = GtkBox::new(Orientation::Vertical, 0);
        page_area.set_widget_name("sable-page-area");
        page_area.set_hexpand(true);
        page_area.set_vexpand(true);

        let page_card = GtkBox::new(Orientation::Vertical, 0);
        page_card.set_widget_name("sable-page-card");
        page_card.set_hexpand(true);
        page_card.set_vexpand(true);

        let top_tab_slot = GtkBox::new(Orientation::Vertical, 0);
        let topbar = GtkBox::new(Orientation::Horizontal, 3);
        topbar.set_widget_name("sable-topbar");
        let top_new_tab = icon_button("+", "New tab", "sable-new-tab");
        let top_close_tab = icon_button("×", "Close current tab", "sable-close");
        let top_layout_button =
            icon_button("⇆", "Move tabs between the side and top", "sable-layout");
        let back = icon_button("←", "Back", "sable-back");
        let forward = icon_button("→", "Forward", "sable-forward");
        let reload = icon_button("↻", "Reload", "sable-reload");
        let address = Entry::new();
        address.set_widget_name("sable-address");
        address.set_hexpand(true);
        address.set_placeholder_text(Some("Search or enter an address"));
        let bookmark = icon_button("☆", "Bookmark this page", "sable-bookmark");
        let library_button = icon_button("☷", "History and bookmarks", "sable-library");
        topbar.append(&top_new_tab);
        topbar.append(&top_close_tab);
        topbar.append(&top_layout_button);
        topbar.append(&back);
        topbar.append(&forward);
        topbar.append(&reload);
        topbar.append(&address);
        topbar.append(&bookmark);
        topbar.append(&library_button);

        let content_row = GtkBox::new(Orientation::Horizontal, 0);
        content_row.set_hexpand(true);
        content_row.set_vexpand(true);
        let stack = Stack::new();
        stack.set_hexpand(true);
        stack.set_vexpand(true);
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        stack.set_transition_duration(100);
        content_row.append(&stack);

        let library = Revealer::new();
        library.set_transition_type(gtk::RevealerTransitionType::SlideLeft);
        library.set_reveal_child(false);
        let library_box = GtkBox::new(Orientation::Vertical, 0);
        library_box.set_widget_name("sable-panel");
        let library_title = Label::new(Some("Library"));
        library_title.add_css_class("sable-panel-title");
        library_title.set_halign(Align::Start);
        library_box.append(&library_title);
        let library_scroll = ScrolledWindow::new();
        library_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        library_scroll.set_vexpand(true);
        let library_list = GtkBox::new(Orientation::Vertical, 3);
        library_scroll.set_child(Some(&library_list));
        library_box.append(&library_scroll);
        library.set_child(Some(&library_box));
        content_row.append(&library);

        let status = Label::new(Some("Ready"));
        status.set_widget_name("sable-status");
        status.set_halign(Align::Start);

        page_card.append(&top_tab_slot);
        page_card.append(&topbar);
        page_card.append(&content_row);
        page_card.append(&status);
        page_area.append(&page_card);
        root.append(&sidebar);
        root.append(&page_area);
        window.set_child(Some(&root));

        let ui = Ui {
            window,
            sidebar,
            sidebar_tab_slot,
            top_tab_slot,
            tab_list,
            tab_scroller,
            stack,
            address,
            status,
            library,
            library_list,
        };
        let browser = Rc::new(Self {
            store,
            state: RefCell::new(BrowserState::new(bookmarks, history, layout)),
            ui,
        });

        BrowserWindow::connect_actions(
            &browser,
            new_tab,
            top_new_tab,
            top_close_tab,
            layout_button,
            top_layout_button,
            back,
            forward,
            reload,
            bookmark,
            library_button,
        );
        BrowserWindow::apply_layout(&browser);
        BrowserWindow::restore_session(&browser, saved.tabs, saved.active);
        if browser.state.borrow().tabs.is_empty() {
            browser.create_tab(BLANK_PAGE, false, None, None, false);
        }
        browser.ui.window.present();
        browser
    }

    #[allow(clippy::too_many_arguments)]
    fn connect_actions(
        this: &Rc<Self>,
        new_tab: Button,
        top_new_tab: Button,
        top_close_tab: Button,
        layout: Button,
        top_layout: Button,
        back: Button,
        forward: Button,
        reload: Button,
        bookmark: Button,
        library: Button,
    ) {
        let weak = Rc::downgrade(this);
        new_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_tab(BLANK_PAGE, false, None, None, true);
            }
        });

        let weak = Rc::downgrade(this);
        top_new_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_tab(BLANK_PAGE, false, None, None, true);
            }
        });

        let weak = Rc::downgrade(this);
        top_close_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.close_active_tab();
            }
        });

        let weak = Rc::downgrade(this);
        layout.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_layout();
            }
        });

        let weak = Rc::downgrade(this);
        top_layout.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_layout();
            }
        });

        let weak = Rc::downgrade(this);
        back.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| {
                    if view.can_go_back() {
                        view.go_back();
                    }
                });
            }
        });

        let weak = Rc::downgrade(this);
        forward.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| {
                    if view.can_go_forward() {
                        view.go_forward();
                    }
                });
            }
        });

        let weak = Rc::downgrade(this);
        reload.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| view.reload());
            }
        });

        let weak = Rc::downgrade(this);
        bookmark.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_bookmark();
            }
        });

        let weak = Rc::downgrade(this);
        library.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                let visible = browser.ui.library.reveals_child();
                browser.ui.library.set_reveal_child(!visible);
                if !visible {
                    browser.refresh_library();
                }
            }
        });

        let weak = Rc::downgrade(this);
        this.ui.address.connect_activate(move |entry| {
            if let Some(browser) = weak.upgrade() {
                browser.navigate_active(&entry.text());
            }
        });
    }

    fn restore_session(this: &Rc<Self>, tabs: Vec<SavedTab>, active: Option<TabId>) {
        for tab in tabs {
            this.create_tab(&tab.uri, tab.pinned, Some(tab.id), Some(tab.title), false);
        }
        if let Some(active) = active {
            this.activate(active);
        }
    }

    fn create_tab(
        self: &Rc<Self>,
        uri: &str,
        pinned: bool,
        restored_id: Option<TabId>,
        restored_title: Option<String>,
        select: bool,
    ) {
        let view = WebView::new();
        view.set_hexpand(true);
        view.set_vexpand(true);
        let id = self.state.borrow_mut().reserve_id(restored_id);
        let title = restored_title.unwrap_or_else(|| "New Tab".to_owned());
        let saved_uri = uri.to_owned();
        self.ui.stack.add_named(&view, Some(&id.to_string()));

        self.state.borrow_mut().tabs.push(Tab {
            id,
            title,
            uri: saved_uri,
            pinned,
            private: false,
            view: view.clone(),
        });
        self.connect_view(id, &view);
        view.load_uri(uri);
        if select || self.state.borrow().active.is_none() {
            self.activate(id);
        } else {
            self.render_tabs();
        }
        self.persist();
    }

    fn connect_view(self: &Rc<Self>, id: TabId, view: &WebView) {
        let weak = Rc::downgrade(self);
        view.connect_load_changed(move |view, event| {
            if event == LoadEvent::Finished {
                if let Some(browser) = weak.upgrade() {
                    browser.page_finished(id, view);
                }
            }
        });

        let weak = Rc::downgrade(self);
        view.connect_title_notify(move |view| {
            if let Some(browser) = weak.upgrade() {
                browser.update_tab_title(id, view.title().unwrap_or_default().to_string());
            }
        });

        let weak = Rc::downgrade(self);
        view.connect_uri_notify(move |view| {
            if let Some(browser) = weak.upgrade() {
                browser.update_tab_uri(id, view.uri().unwrap_or_default().to_string());
            }
        });
    }

    fn page_finished(&self, id: TabId, view: &WebView) {
        let (title, uri) = {
            let state = self.state.borrow();
            let tab = match state.tab(id) {
                Some(tab) => tab,
                None => return,
            };
            (tab.title.clone(), tab.uri.clone())
        };
        self.state
            .borrow_mut()
            .record_visit(title, uri, unix_time());
        self.ui.status.set_text("Loaded");
        if self.state.borrow().active == Some(id) {
            self.ui.address.set_text(&view.uri().unwrap_or_default());
        }
        self.persist();
    }

    fn update_tab_title(&self, id: TabId, title: String) {
        if title.is_empty() {
            return;
        }
        if let Some(tab) = self.state.borrow_mut().tab_mut(id) {
            tab.title = title;
        }
        // The tab list is rebuilt at every selection/create/layout change. That
        // keeps title updates cheap while a page is still emitting changes.
    }

    fn update_tab_uri(&self, id: TabId, uri: String) {
        let active = {
            let mut state = self.state.borrow_mut();
            if let Some(tab) = state.tab_mut(id) {
                tab.uri = uri.clone();
            }
            state.active == Some(id)
        };
        if active {
            self.ui.address.set_text(&uri);
            self.ui.status.set_text(&display_host(&uri));
        }
    }

    fn activate(self: &Rc<Self>, id: TabId) {
        let uri = {
            let mut state = self.state.borrow_mut();
            if state.tab(id).is_none() {
                return;
            }
            state.active = Some(id);
            state.tab(id).map(|tab| tab.uri.clone()).unwrap_or_default()
        };
        self.ui.stack.set_visible_child_name(&id.to_string());
        self.ui.address.set_text(&uri);
        self.render_tabs();
        self.persist();
    }

    fn close_active_tab(self: &Rc<Self>) {
        let (view, replacement) = {
            let mut state = self.state.borrow_mut();
            let Some(active) = state.active else {
                return;
            };
            let Some(index) = state.tabs.iter().position(|tab| tab.id == active) else {
                return;
            };
            let removed = state.tabs.remove(index);
            let replacement = state
                .tabs
                .get(index)
                .or_else(|| {
                    index
                        .checked_sub(1)
                        .and_then(|previous| state.tabs.get(previous))
                })
                .map(|tab| tab.id);
            state.active = replacement;
            (removed.view, replacement)
        };

        self.ui.stack.remove(&view);
        match replacement {
            Some(id) => self.activate(id),
            None => self.create_tab(BLANK_PAGE, false, None, None, true),
        }
        self.render_tabs();
        self.persist();
    }

    fn navigate_active(&self, input: &str) {
        let uri = normalize_address(input);
        self.with_active_view(|view| view.load_uri(&uri));
        self.ui.status.set_text("Loading…");
    }

    fn with_active_view(&self, operation: impl FnOnce(&WebView)) {
        let view = self.state.borrow().active_tab().map(|tab| tab.view.clone());
        if let Some(view) = view {
            operation(&view);
        }
    }

    fn toggle_bookmark(self: &Rc<Self>) {
        let (title, uri) = match self.state.borrow().active_tab() {
            Some(tab) if tab.uri != BLANK_PAGE => (tab.title.clone(), tab.uri.clone()),
            _ => return,
        };
        let was_bookmarked = self.state.borrow().is_bookmarked(&uri);
        self.state
            .borrow_mut()
            .toggle_bookmark(title, uri, unix_time());
        self.ui.status.set_text(if was_bookmarked {
            "Bookmark removed"
        } else {
            "Bookmarked"
        });
        self.persist();
        if self.ui.library.reveals_child() {
            self.refresh_library();
        }
    }

    fn toggle_layout(&self) {
        {
            let mut state = self.state.borrow_mut();
            state.layout = match state.layout {
                TabLayout::Side => TabLayout::Top,
                TabLayout::Top => TabLayout::Side,
            };
        }
        self.apply_layout();
        self.persist();
    }

    fn apply_layout(&self) {
        // A GTK widget has one parent. Move the native tab scroller between
        // deliberate slots rather than maintaining two divergent tab widgets.
        if let Some(parent) = self.ui.tab_scroller.parent() {
            if let Ok(slot) = parent.downcast::<GtkBox>() {
                slot.remove(&self.ui.tab_scroller);
            }
        }

        let layout = self.state.borrow().layout.clone();
        match layout {
            TabLayout::Side => {
                self.ui.tab_list.set_orientation(Orientation::Vertical);
                self.ui
                    .tab_scroller
                    .set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
                self.ui.tab_scroller.set_vexpand(true);
                self.ui.sidebar_tab_slot.append(&self.ui.tab_scroller);
                self.ui.sidebar.set_visible(true);
            }
            TabLayout::Top => {
                self.ui.tab_list.set_orientation(Orientation::Horizontal);
                self.ui
                    .tab_scroller
                    .set_policy(gtk::PolicyType::Automatic, gtk::PolicyType::Never);
                self.ui.tab_scroller.set_vexpand(false);
                self.ui.top_tab_slot.append(&self.ui.tab_scroller);
                self.ui.sidebar.set_visible(false);
            }
        }
    }

    fn render_tabs(self: &Rc<Self>) {
        while let Some(child) = self.ui.tab_list.first_child() {
            self.ui.tab_list.remove(&child);
        }

        let (tabs, active) = {
            let state = self.state.borrow();
            (
                state
                    .tabs
                    .iter()
                    .map(|tab| (tab.id, tab.title.clone(), tab.pinned, tab.private))
                    .collect::<Vec<_>>(),
                state.active,
            )
        };

        for (id, title, pinned, private) in tabs {
            let label = if pinned {
                title.chars().next().unwrap_or('•').to_string()
            } else {
                title
            };
            let tab_button = Button::with_label(&label);
            tab_button.add_css_class("sable-tab");
            if active == Some(id) {
                tab_button.add_css_class("active");
            }
            if pinned {
                tab_button.add_css_class("pinned");
            }
            if private {
                tab_button.add_css_class("sable-tab-private");
            }
            tab_button.set_halign(Align::Fill);
            tab_button.set_hexpand(true);
            tab_button.set_tooltip_text(Some(&label));
            let weak = Rc::downgrade(self);
            tab_button.connect_clicked(move |_| {
                if let Some(browser) = weak.upgrade() {
                    browser.activate(id);
                }
            });
            self.ui.tab_list.append(&tab_button);
        }
    }

    fn refresh_library(self: &Rc<Self>) {
        while let Some(child) = self.ui.library_list.first_child() {
            self.ui.library_list.remove(&child);
        }

        let (bookmarks, history): (Vec<Bookmark>, Vec<HistoryEntry>) = {
            let state = self.state.borrow();
            (state.bookmarks.clone(), state.history.clone())
        };

        append_section(&self.ui.library_list, "Bookmarks");
        if bookmarks.is_empty() {
            append_empty(&self.ui.library_list, "No bookmarks yet");
        } else {
            for bookmark in bookmarks {
                self.append_library_link(&bookmark.title, &bookmark.uri);
            }
        }

        append_section(&self.ui.library_list, "Recent history");
        if history.is_empty() {
            append_empty(&self.ui.library_list, "No history yet");
        } else {
            for entry in history.into_iter().take(24) {
                self.append_library_link(&entry.title, &entry.uri);
            }
        }
    }

    fn append_library_link(self: &Rc<Self>, title: &str, uri: &str) {
        let label = if title.is_empty() {
            uri.to_owned()
        } else {
            title.to_owned()
        };
        let button = Button::with_label(&label);
        button.add_css_class("sable-panel-row");
        button.set_halign(Align::Fill);
        button.set_hexpand(true);
        button.set_tooltip_text(Some(uri));
        let uri = uri.to_owned();
        let weak: Weak<Self> = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.navigate_active(&uri);
                browser.ui.library.set_reveal_child(false);
            }
        });
        self.ui.library_list.append(&button);
    }

    fn persist(&self) {
        let state = self.state.borrow();
        self.store.save_session(&state.snapshot());
        self.store.save_bookmarks(&state.bookmarks);
        self.store.save_history(&state.history);
    }
}

fn icon_button(label: &str, tooltip: &str, widget_name: &str) -> Button {
    let button = Button::with_label(label);
    button.set_widget_name(widget_name);
    button.set_tooltip_text(Some(tooltip));
    button
}

fn append_section(container: &GtkBox, title: &str) {
    let label = Label::new(Some(title));
    label.add_css_class("sable-panel-title");
    label.set_halign(Align::Start);
    label.set_margin_top(10);
    container.append(&label);
}

fn append_empty(container: &GtkBox, message: &str) {
    let label = Label::new(Some(message));
    label.add_css_class("sable-empty");
    label.set_halign(Align::Start);
    label.set_wrap(true);
    container.append(&label);
}

fn normalize_address(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return BLANK_PAGE.to_owned();
    }
    if input.contains("://") || input.starts_with("about:") || input.starts_with("file:") {
        return input.to_owned();
    }
    if input.contains(char::is_whitespace) {
        return format!("{SEARCH_ENDPOINT}{}", percent_encode(input));
    }
    format!("https://{input}")
}

fn percent_encode(text: &str) -> String {
    text.bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            b' ' => vec!['+'],
            _ => format!("%{byte:02X}").chars().collect(),
        })
        .collect()
}

fn display_host(uri: &str) -> String {
    uri.split("://")
        .nth(1)
        .unwrap_or(uri)
        .split('/')
        .next()
        .unwrap_or(uri)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{normalize_address, BLANK_PAGE};

    #[test]
    fn turns_words_into_a_search() {
        assert_eq!(
            normalize_address("quiet linux browser"),
            "https://duckduckgo.com/?q=quiet+linux+browser"
        );
    }

    #[test]
    fn recognizes_addresses() {
        assert_eq!(normalize_address("example.com"), "https://example.com");
        assert_eq!(
            normalize_address("http://localhost:3000"),
            "http://localhost:3000"
        );
        assert_eq!(normalize_address(""), BLANK_PAGE);
    }
}
