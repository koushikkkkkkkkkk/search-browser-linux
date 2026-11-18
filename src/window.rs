use crate::model::{
    Bookmark, BrowserState, DownloadRecord, HistoryEntry, Preferences, SavedTab, Tab, TabId,
    TabLayout,
};
use crate::storage::{unix_time, Store};
use gtk::gio;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Dialog, Entry,
    FileChooserAction, FileChooserNative, Label, Orientation, Overlay, ResponseType, Revealer,
    ScrolledWindow, Stack,
};
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use webkit6::prelude::*;
use webkit6::{
    LoadEvent, NetworkSession, Settings, UserContentInjectedFrames, UserContentManager, UserScript,
    UserScriptInjectionTime, UserStyleLevel, UserStyleSheet, WebView,
};

const BLANK_PAGE: &str = "about:blank";

struct Ui {
    window: ApplicationWindow,
    sidebar: GtkBox,
    sidebar_tab_slot: GtkBox,
    top_tab_slot: GtkBox,
    tab_list: GtkBox,
    tab_scroller: ScrolledWindow,
    stack: Stack,
    topbar: GtkBox,
    command_scrim: GtkBox,
    status: Label,
    address: Entry,
    library: Revealer,
    library_list: GtkBox,
    import_bookmarks: Button,
}

pub struct BrowserWindow {
    store: Store,
    state: RefCell<BrowserState>,
    normal_session: NetworkSession,
    private_session: NetworkSession,
    extensions_directory: PathBuf,
    ui: Ui,
}

impl BrowserWindow {
    pub fn present(application: &Application, store: Store) -> Rc<Self> {
        let saved = store.load_session();
        let bookmarks = store.load_bookmarks();
        let history = store.load_history();
        let preferences = store.load_preferences();
        let extensions_directory = store.extensions_directory();
        let layout = saved.layout.clone();
        let normal_session =
            NetworkSession::default().expect("WebKit did not provide a network session");
        normal_session.set_itp_enabled(true);
        normal_session
            .set_persistent_credential_storage_enabled(preferences.persistent_credentials);
        let private_session = NetworkSession::new_ephemeral();
        private_session.set_itp_enabled(true);
        private_session.set_persistent_credential_storage_enabled(false);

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
        let brand = Label::new(Some("S"));
        brand.set_widget_name("sable-brand");
        brand.set_tooltip_text(Some("Sable"));
        brand.set_halign(Align::Start);
        brand.set_hexpand(false);
        let new_tab = icon_button("+", "New tab", "sable-new-tab");
        let new_private = icon_button("◒", "New private tab", "sable-new-private");
        let layout_button = icon_button("⇆", "Move tabs between the side and top", "sable-layout");
        side_header.append(&brand);
        side_header.append(&new_tab);
        side_header.append(&new_private);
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
        top_tab_slot.set_widget_name("sable-top-tab-slot");
        // Search raises its one address field over the page instead of keeping
        // a permanent toolbar. The navigation buttons remain attached to this
        // command surface for keyboard/action parity, but CSS keeps the
        // focused field as the only visible command affordance.
        let topbar = GtkBox::new(Orientation::Horizontal, 3);
        topbar.set_widget_name("sable-topbar");
        topbar.set_halign(Align::Center);
        topbar.set_valign(Align::Center);
        let top_new_tab = icon_button("+", "New tab", "sable-new-tab");
        let top_new_private = icon_button("◒", "New private tab", "sable-new-private");
        let top_close_tab = icon_button("×", "Close current tab", "sable-close");
        let top_reader = icon_button("Aa", "Toggle reader view", "sable-reader");
        let top_split = icon_button("▯", "Toggle split view", "sable-split");
        let top_layout_button =
            icon_button("⇆", "Move tabs between the side and top", "sable-layout");
        let back = icon_button("←", "Back", "sable-back");
        let forward = icon_button("→", "Forward", "sable-forward");
        let reload = icon_button("↻", "Reload", "sable-reload");
        let address = Entry::new();
        address.set_widget_name("sable-address");
        address.set_hexpand(true);
        address.set_width_request(560);
        address.set_placeholder_text(Some("Search or enter an address"));
        let bookmark = icon_button("☆", "Bookmark this page", "sable-bookmark");
        let downloads_button = icon_button("⇩", "Downloads", "sable-downloads");
        let library_button = icon_button("☷", "History and bookmarks", "sable-library");
        let settings_button = icon_button("⚙", "Settings", "sable-settings");
        topbar.append(&top_new_tab);
        topbar.append(&top_new_private);
        topbar.append(&top_close_tab);
        topbar.append(&top_reader);
        topbar.append(&top_split);
        topbar.append(&top_layout_button);
        topbar.append(&back);
        topbar.append(&forward);
        topbar.append(&reload);
        topbar.append(&address);
        topbar.append(&bookmark);
        topbar.append(&downloads_button);
        topbar.append(&library_button);
        topbar.append(&settings_button);
        for control in [
            &top_new_tab,
            &top_new_private,
            &top_close_tab,
            &top_reader,
            &top_split,
            &top_layout_button,
            &back,
            &forward,
            &reload,
            &bookmark,
            &downloads_button,
            &library_button,
            &settings_button,
        ] {
            control.set_visible(false);
        }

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
        let library_header = GtkBox::new(Orientation::Horizontal, 6);
        let library_title = Label::new(Some("Library"));
        library_title.add_css_class("sable-panel-title");
        library_title.set_halign(Align::Start);
        library_title.set_hexpand(true);
        let import_bookmarks = Button::with_label("Import");
        import_bookmarks.add_css_class("sable-panel-row");
        import_bookmarks.set_tooltip_text(Some("Import bookmarks.html from another browser"));
        library_header.append(&library_title);
        library_header.append(&import_bookmarks);
        library_box.append(&library_header);
        let library_scroll = ScrolledWindow::new();
        library_scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        library_scroll.set_vexpand(true);
        let library_list = GtkBox::new(Orientation::Vertical, 3);
        library_scroll.set_child(Some(&library_list));
        library_box.append(&library_scroll);
        library.set_child(Some(&library_box));
        content_row.append(&library);

        let content_overlay = Overlay::new();
        content_overlay.set_hexpand(true);
        content_overlay.set_vexpand(true);
        content_overlay.set_child(Some(&content_row));
        let command_scrim = GtkBox::new(Orientation::Vertical, 0);
        command_scrim.set_widget_name("sable-command-scrim");
        command_scrim.set_hexpand(true);
        command_scrim.set_vexpand(true);
        content_overlay.add_overlay(&command_scrim);
        content_overlay.add_overlay(&topbar);

        let status = Label::new(Some("Ready"));
        status.set_widget_name("sable-status");
        status.set_halign(Align::Start);

        page_card.append(&top_tab_slot);
        page_card.append(&content_overlay);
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
            topbar,
            command_scrim,
            status,
            address,
            library,
            library_list,
            import_bookmarks,
        };
        let browser = Rc::new(Self {
            store,
            state: RefCell::new(BrowserState::new(bookmarks, history, layout, preferences)),
            normal_session: normal_session.clone(),
            private_session: private_session.clone(),
            extensions_directory,
            ui,
        });
        // Search keeps page chrome out of the page's way. Sable follows that
        // model with a transient over-page command field invoked by shortcuts.
        browser.ui.topbar.set_visible(false);
        browser.ui.command_scrim.set_visible(false);
        browser.ui.status.set_visible(false);
        let dismiss_scrim = gtk::GestureClick::new();
        let weak = Rc::downgrade(&browser);
        dismiss_scrim.connect_pressed(move |_, _, _, _| {
            if let Some(browser) = weak.upgrade() {
                browser.dismiss_command_bar();
            }
        });
        browser.ui.command_scrim.add_controller(dismiss_scrim);

        BrowserWindow::connect_actions(
            &browser,
            new_tab,
            new_private,
            top_new_tab,
            top_new_private,
            top_close_tab,
            top_reader,
            layout_button,
            top_layout_button,
            back,
            forward,
            reload,
            bookmark,
            downloads_button,
            library_button,
            settings_button,
        );
        let weak = Rc::downgrade(&browser);
        top_split.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_split_view();
            }
        });
        browser.connect_downloads(&normal_session);
        browser.connect_downloads(&private_session);
        BrowserWindow::connect_shortcuts(&browser, application);
        BrowserWindow::apply_layout(&browser);
        BrowserWindow::restore_session(&browser, saved.tabs, saved.active);
        if browser.state.borrow().tabs.is_empty() {
            browser.create_tab(BLANK_PAGE, false, None, None, true);
        }
        browser.ui.window.present();
        browser
    }

    #[allow(clippy::too_many_arguments)]
    fn connect_actions(
        this: &Rc<Self>,
        new_tab: Button,
        new_private: Button,
        top_new_tab: Button,
        top_new_private: Button,
        top_close_tab: Button,
        reader: Button,
        layout: Button,
        top_layout: Button,
        back: Button,
        forward: Button,
        reload: Button,
        bookmark: Button,
        downloads: Button,
        library: Button,
        settings: Button,
    ) {
        let weak = Rc::downgrade(this);
        new_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_tab(BLANK_PAGE, false, None, None, true);
                browser.show_command_bar();
            }
        });

        let weak = Rc::downgrade(this);
        new_private.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_private_tab();
                browser.show_command_bar();
            }
        });

        let weak = Rc::downgrade(this);
        top_new_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_tab(BLANK_PAGE, false, None, None, true);
                browser.show_command_bar();
            }
        });

        let weak = Rc::downgrade(this);
        top_new_private.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.create_private_tab();
                browser.show_command_bar();
            }
        });

        let weak = Rc::downgrade(this);
        top_close_tab.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.close_active_tab();
            }
        });

        let weak = Rc::downgrade(this);
        reader.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_reader();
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
        downloads.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.ui.library.set_reveal_child(true);
                browser.refresh_library();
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
        settings.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.show_settings();
            }
        });

        let weak = Rc::downgrade(this);
        this.ui.import_bookmarks.connect_clicked(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.choose_bookmark_import();
            }
        });

        let weak = Rc::downgrade(this);
        this.ui.address.connect_activate(move |entry| {
            if let Some(browser) = weak.upgrade() {
                browser.navigate_active(&entry.text());
            }
        });
    }

    fn connect_shortcuts(this: &Rc<Self>, application: &Application) {
        let new_tab = gio::SimpleAction::new("new-tab", None);
        let weak = Rc::downgrade(this);
        new_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.create_tab(BLANK_PAGE, false, None, None, true);
                browser.show_command_bar();
            }
        });
        this.ui.window.add_action(&new_tab);
        application.set_accels_for_action("win.new-tab", &["<Primary>t"]);

        let private_tab = gio::SimpleAction::new("new-private-tab", None);
        let weak = Rc::downgrade(this);
        private_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.create_private_tab();
                browser.show_command_bar();
            }
        });
        this.ui.window.add_action(&private_tab);
        application.set_accels_for_action("win.new-private-tab", &["<Primary><Shift>t"]);

        let close_tab = gio::SimpleAction::new("close-tab", None);
        let weak = Rc::downgrade(this);
        close_tab.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.close_active_tab();
            }
        });
        this.ui.window.add_action(&close_tab);
        application.set_accels_for_action("win.close-tab", &["<Primary>w"]);

        let focus_address = gio::SimpleAction::new("focus-address", None);
        let weak = Rc::downgrade(this);
        focus_address.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.show_command_bar();
            }
        });
        this.ui.window.add_action(&focus_address);
        application.set_accels_for_action("win.focus-address", &["<Primary>l"]);

        let go_back = gio::SimpleAction::new("go-back", None);
        let weak = Rc::downgrade(this);
        go_back.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| {
                    if view.can_go_back() {
                        view.go_back();
                    }
                });
            }
        });
        this.ui.window.add_action(&go_back);
        application.set_accels_for_action("win.go-back", &["<Alt>Left"]);

        let go_forward = gio::SimpleAction::new("go-forward", None);
        let weak = Rc::downgrade(this);
        go_forward.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| {
                    if view.can_go_forward() {
                        view.go_forward();
                    }
                });
            }
        });
        this.ui.window.add_action(&go_forward);
        application.set_accels_for_action("win.go-forward", &["<Alt>Right"]);

        let reload = gio::SimpleAction::new("reload", None);
        let weak = Rc::downgrade(this);
        reload.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.with_active_view(|view| view.reload());
            }
        });
        this.ui.window.add_action(&reload);
        application.set_accels_for_action("win.reload", &["<Primary>r"]);

        let bookmark = gio::SimpleAction::new("toggle-bookmark", None);
        let weak = Rc::downgrade(this);
        bookmark.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_bookmark();
            }
        });
        this.ui.window.add_action(&bookmark);
        application.set_accels_for_action("win.toggle-bookmark", &["<Primary>d"]);

        let downloads = gio::SimpleAction::new("show-downloads", None);
        let weak = Rc::downgrade(this);
        downloads.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.ui.library.set_reveal_child(true);
                browser.refresh_library();
            }
        });
        this.ui.window.add_action(&downloads);
        application.set_accels_for_action("win.show-downloads", &["<Primary><Shift>j"]);

        let reader = gio::SimpleAction::new("toggle-reader", None);
        let weak = Rc::downgrade(this);
        reader.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_reader();
            }
        });
        this.ui.window.add_action(&reader);
        application.set_accels_for_action("win.toggle-reader", &["<Primary><Shift>r"]);

        let split = gio::SimpleAction::new("toggle-split", None);
        let weak = Rc::downgrade(this);
        split.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.toggle_split_view();
            }
        });
        this.ui.window.add_action(&split);
        application.set_accels_for_action("win.toggle-split", &["<Primary><Shift>Return"]);

        let library = gio::SimpleAction::new("toggle-library", None);
        let weak = Rc::downgrade(this);
        library.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                let visible = browser.ui.library.reveals_child();
                browser.ui.library.set_reveal_child(!visible);
                if !visible {
                    browser.refresh_library();
                }
            }
        });
        this.ui.window.add_action(&library);
        application
            .set_accels_for_action("win.toggle-library", &["<Primary><Shift>h", "<Primary>y"]);

        let settings = gio::SimpleAction::new("show-settings", None);
        let weak = Rc::downgrade(this);
        settings.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.show_settings();
            }
        });
        this.ui.window.add_action(&settings);
        application.set_accels_for_action("win.show-settings", &["<Primary>comma"]);

        let dismiss_command_bar = gio::SimpleAction::new("dismiss-command-bar", None);
        let weak = Rc::downgrade(this);
        dismiss_command_bar.connect_activate(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.dismiss_command_bar();
            }
        });
        this.ui.window.add_action(&dismiss_command_bar);
        application.set_accels_for_action("win.dismiss-command-bar", &["Escape"]);
    }

    fn restore_session(this: &Rc<Self>, tabs: Vec<SavedTab>, active: Option<TabId>) {
        // Restored tabs deliberately do not make WebKit views while the
        // session is reconstructed. Only the selected tab is hydrated below.
        // They are also inserted as one batch: repeatedly redrawing and
        // rewriting a 200-tab session makes launch needlessly quadratic.
        let fallback = tabs.first().map(|tab| tab.id);
        for tab in tabs {
            this.create_restored_tab(tab);
        }
        let selected = active
            .filter(|id| this.state.borrow().tab(*id).is_some())
            .or(fallback);
        if let Some(active) = selected {
            this.activate(active);
        }
    }

    fn create_restored_tab(self: &Rc<Self>, tab: SavedTab) {
        let container = GtkBox::new(Orientation::Horizontal, 1);
        container.set_hexpand(true);
        container.set_vexpand(true);
        let id = self.state.borrow_mut().reserve_id(Some(tab.id));
        self.ui.stack.add_named(&container, Some(&id.to_string()));
        self.state.borrow_mut().tabs.push(Tab {
            id,
            title: tab.title,
            uri: tab.uri,
            pinned: tab.pinned,
            private: false,
            reader_mode: false,
            view: None,
            container,
            split_view: None,
        });
    }

    fn create_tab(
        self: &Rc<Self>,
        uri: &str,
        pinned: bool,
        restored_id: Option<TabId>,
        restored_title: Option<String>,
        select: bool,
    ) {
        self.create_tab_with_privacy(uri, pinned, restored_id, restored_title, select, false);
    }

    fn create_private_tab(self: &Rc<Self>) {
        self.create_tab_with_privacy(BLANK_PAGE, false, None, None, true, true);
    }

    fn create_tab_with_privacy(
        self: &Rc<Self>,
        uri: &str,
        pinned: bool,
        restored_id: Option<TabId>,
        restored_title: Option<String>,
        select: bool,
        private: bool,
    ) {
        let container = GtkBox::new(Orientation::Horizontal, 1);
        container.set_hexpand(true);
        container.set_vexpand(true);
        let id = self.state.borrow_mut().reserve_id(restored_id);
        let title = restored_title.unwrap_or_else(|| "New Tab".to_owned());
        let saved_uri = uri.to_owned();
        self.ui.stack.add_named(&container, Some(&id.to_string()));

        self.state.borrow_mut().tabs.push(Tab {
            id,
            title,
            uri: saved_uri,
            pinned,
            private,
            reader_mode: false,
            view: None,
            container,
            split_view: None,
        });
        if select {
            self.activate(id);
        } else {
            self.render_tabs();
        }
        self.persist();
    }

    /// Hydrate one tab on demand. Session restore records every saved tab but
    /// waits to make its WebKit view until it is selected.
    fn ensure_tab_view(self: &Rc<Self>, id: TabId) -> Option<WebView> {
        if let Some(view) = self.state.borrow().tab(id).and_then(|tab| tab.view.clone()) {
            return Some(view);
        }

        let (private, uri, container) = {
            let state = self.state.borrow();
            let tab = state.tab(id)?;
            (tab.private, tab.uri.clone(), tab.container.clone())
        };
        let view = self.build_web_view(private);
        container.append(&view);
        if let Some(tab) = self.state.borrow_mut().tab_mut(id) {
            tab.view = Some(view.clone());
        } else {
            container.remove(&view);
            return None;
        }
        self.connect_view(id, &view);
        view.load_uri(&uri);
        Some(view)
    }

    fn build_web_view(&self, private: bool) -> WebView {
        let preferences = self.state.borrow().preferences.clone();
        let content_manager = UserContentManager::new();
        configure_user_content(&content_manager, &preferences, &self.extensions_directory);
        let settings = web_settings(&preferences);
        let session = if private {
            &self.private_session
        } else {
            &self.normal_session
        };
        let view = WebView::builder()
            .network_session(session)
            .settings(&settings)
            .user_content_manager(&content_manager)
            .build();
        view.set_hexpand(true);
        view.set_vexpand(true);
        view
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

        let weak = Rc::downgrade(self);
        view.connect_permission_request(move |_, request| {
            if let Some(browser) = weak.upgrade() {
                let state = browser.state.borrow();
                let is_private = state.tab(id).is_some_and(|tab| tab.private);
                let allow = state.preferences.allow_permission_requests && !is_private;
                drop(state);
                if allow {
                    request.allow();
                    browser
                        .ui
                        .status
                        .set_text("Site permission allowed for this session");
                } else {
                    request.deny();
                    browser
                        .ui
                        .status
                        .set_text("Site permission blocked — change it in Settings");
                }
            } else {
                request.deny();
            }
            true
        });
    }

    fn page_finished(&self, id: TabId, view: &WebView) {
        let (title, uri, private) = {
            let state = self.state.borrow();
            let tab = match state.tab(id) {
                Some(tab) => tab,
                None => return,
            };
            (tab.title.clone(), tab.uri.clone(), tab.private)
        };
        if !private {
            self.state
                .borrow_mut()
                .record_visit(title, uri, unix_time());
        }
        self.ui
            .status
            .set_text(if private { "Private tab" } else { "Loaded" });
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
        let _ = self.ensure_tab_view(id);
        self.ui.stack.set_visible_child_name(&id.to_string());
        self.ui.address.set_text(&uri);
        self.render_tabs();
        self.persist();
    }

    fn close_active_tab(self: &Rc<Self>) {
        let (container, replacement) = {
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
            (removed.container, replacement)
        };

        self.ui.stack.remove(&container);
        match replacement {
            Some(id) => self.activate(id),
            None => self.create_tab(BLANK_PAGE, false, None, None, true),
        }
        self.render_tabs();
        self.persist();
    }

    fn show_command_bar(&self) {
        self.ui.command_scrim.set_visible(true);
        self.ui.topbar.set_visible(true);
        self.ui.address.grab_focus();
        self.ui.address.select_region(0, -1);
    }

    fn dismiss_command_bar(&self) {
        self.ui.topbar.set_visible(false);
        self.ui.command_scrim.set_visible(false);
    }

    fn navigate_active(self: &Rc<Self>, input: &str) {
        let search_template = self.state.borrow().preferences.search_template.clone();
        let uri = normalize_address_with_template(input, &search_template);
        self.with_active_view(|view| view.load_uri(&uri));
        self.ui.status.set_text("Loading…");
        self.dismiss_command_bar();
    }

    fn with_active_view(self: &Rc<Self>, operation: impl FnOnce(&WebView)) {
        let Some(id) = self.state.borrow().active else {
            return;
        };
        if let Some(view) = self.ensure_tab_view(id) {
            operation(&view);
        }
    }

    fn toggle_split_view(self: &Rc<Self>) {
        let Some(id) = self.state.borrow().active else {
            return;
        };
        if self.ensure_tab_view(id).is_none() {
            return;
        }
        let (uri, private, container, split_view) = {
            let state = self.state.borrow();
            let Some(tab) = state.tab(id) else {
                return;
            };
            (
                tab.uri.clone(),
                tab.private,
                tab.container.clone(),
                tab.split_view.clone(),
            )
        };

        if let Some(split_view) = split_view {
            container.remove(&split_view);
            if let Some(tab) = self.state.borrow_mut().tab_mut(id) {
                tab.split_view = None;
            }
            self.ui.status.set_text("Split view closed");
        } else {
            let secondary = self.build_web_view(private);
            container.set_homogeneous(true);
            container.append(&secondary);
            secondary.load_uri(&uri);
            if let Some(tab) = self.state.borrow_mut().tab_mut(id) {
                tab.split_view = Some(secondary);
            }
            self.ui.status.set_text("Split view opened");
        }
        self.render_tabs();
    }

    fn toggle_reader(self: &Rc<Self>) {
        let Some(active) = self.state.borrow().active else {
            return;
        };
        let Some(view) = self.ensure_tab_view(active) else {
            return;
        };
        let enabled = {
            let mut state = self.state.borrow_mut();
            let Some(tab) = state.tab_mut(active) else {
                return;
            };
            tab.reader_mode = !tab.reader_mode;
            tab.reader_mode
        };
        let script = if enabled {
            READER_ENABLE_SCRIPT
        } else {
            READER_DISABLE_SCRIPT
        };
        view.evaluate_javascript(script, None, None, None::<&gio::Cancellable>, |_| {});
        self.ui.status.set_text(if enabled {
            "Reader view enabled"
        } else {
            "Reader view disabled"
        });
    }

    fn toggle_bookmark(self: &Rc<Self>) {
        let (title, uri) = match self.state.borrow().active_tab() {
            Some(tab) if !tab.private && tab.uri != BLANK_PAGE => {
                (tab.title.clone(), tab.uri.clone())
            }
            Some(_) => {
                self.ui
                    .status
                    .set_text("Private tabs cannot create persistent bookmarks");
                return;
            }
            None => return,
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

    fn choose_bookmark_import(self: &Rc<Self>) {
        let chooser = FileChooserNative::builder()
            .title("Import browser bookmarks")
            .transient_for(&self.ui.window)
            .action(FileChooserAction::Open)
            .accept_label("Import")
            .cancel_label("Cancel")
            .build();
        let weak = Rc::downgrade(self);
        chooser.connect_response(move |chooser, response| {
            if response == ResponseType::Accept {
                if let (Some(browser), Some(file)) = (weak.upgrade(), chooser.file()) {
                    if let Some(path) = file.path() {
                        browser.import_bookmarks_from_path(&path);
                    }
                }
            }
            chooser.destroy();
        });
        chooser.show();
    }

    fn import_bookmarks_from_path(self: &Rc<Self>, path: &Path) {
        let Ok(contents) = fs::read_to_string(path) else {
            self.ui
                .status
                .set_text("Could not read the bookmark export");
            return;
        };
        let imported = parse_bookmark_html(&contents, unix_time());
        let added = {
            let mut state = self.state.borrow_mut();
            let mut added = 0;
            for bookmark in imported {
                if !state
                    .bookmarks
                    .iter()
                    .any(|saved| saved.uri == bookmark.uri)
                {
                    state.bookmarks.push(bookmark);
                    added += 1;
                }
            }
            added
        };
        self.persist();
        self.ui
            .status
            .set_text(&format!("Imported {added} bookmarks"));
        if self.ui.library.reveals_child() {
            self.refresh_library();
        }
    }

    fn show_settings(self: &Rc<Self>) {
        let preferences = self.state.borrow().preferences.clone();
        let dialog = Dialog::builder()
            .transient_for(&self.ui.window)
            .modal(true)
            .title("Sable settings")
            .default_width(480)
            .build();
        dialog.add_button("Cancel", ResponseType::Cancel);
        dialog.add_button("Save", ResponseType::Accept);

        let content = dialog.content_area();
        content.set_spacing(10);
        content.set_margin_top(16);
        content.set_margin_bottom(16);
        content.set_margin_start(16);
        content.set_margin_end(16);

        let search_label = Label::new(Some("Search URL — use {query} for the typed search"));
        search_label.set_halign(Align::Start);
        let search_template = Entry::new();
        search_template.set_text(&preferences.search_template);
        search_template.set_hexpand(true);
        content.append(&search_label);
        content.append(&search_template);

        let downloads_label = Label::new(Some("Download directory"));
        downloads_label.set_halign(Align::Start);
        let download_directory = Entry::new();
        download_directory.set_text(&preferences.download_directory);
        download_directory.set_hexpand(true);
        content.append(&downloads_label);
        content.append(&download_directory);

        let javascript = CheckButton::with_label("Enable JavaScript");
        javascript.set_active(preferences.javascript_enabled);
        let content_blocking =
            CheckButton::with_label("Hide common advertising and tracking elements");
        content_blocking.set_active(preferences.content_blocking);
        let permissions = CheckButton::with_label("Automatically allow site permission requests");
        permissions.set_active(preferences.allow_permission_requests);
        let credentials = CheckButton::with_label("Let WebKit remember website credentials");
        credentials.set_active(preferences.persistent_credentials);
        let extensions = CheckButton::with_label("Enable local Sable content extensions");
        extensions.set_active(preferences.extensions_enabled);
        content.append(&javascript);
        content.append(&content_blocking);
        content.append(&permissions);
        content.append(&credentials);
        content.append(&extensions);

        let weak = Rc::downgrade(self);
        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Accept {
                if let Some(browser) = weak.upgrade() {
                    let search = search_template.text().trim().to_owned();
                    let downloads = download_directory.text().trim().to_owned();
                    let mut next = browser.state.borrow().preferences.clone();
                    if !search.is_empty() {
                        next.search_template = search;
                    }
                    if !downloads.is_empty() {
                        next.download_directory = downloads;
                    }
                    next.javascript_enabled = javascript.is_active();
                    next.content_blocking = content_blocking.is_active();
                    next.allow_permission_requests = permissions.is_active();
                    next.persistent_credentials = credentials.is_active();
                    next.extensions_enabled = extensions.is_active();
                    browser.apply_preferences(next);
                }
            }
            dialog.close();
        });
        dialog.present();
    }

    fn apply_preferences(self: &Rc<Self>, preferences: Preferences) {
        let views = {
            let mut state = self.state.borrow_mut();
            state.preferences = preferences.clone();
            state
                .tabs
                .iter()
                .flat_map(|tab| {
                    tab.view
                        .iter()
                        .cloned()
                        .chain(tab.split_view.iter().cloned())
                })
                .collect::<Vec<_>>()
        };
        self.normal_session
            .set_persistent_credential_storage_enabled(preferences.persistent_credentials);
        self.private_session
            .set_persistent_credential_storage_enabled(false);
        for view in views {
            if let Some(settings) = webkit6::prelude::WebViewExt::settings(&view) {
                configure_web_settings(&settings, &preferences);
            }
            if let Some(manager) = view.user_content_manager() {
                configure_user_content(&manager, &preferences, &self.extensions_directory);
            }
        }
        self.persist();
        self.ui.status.set_text("Settings saved");
    }

    fn connect_downloads(self: &Rc<Self>, session: &NetworkSession) {
        let weak = Rc::downgrade(self);
        session.connect_download_started(move |_, download| {
            if let Some(browser) = weak.upgrade() {
                browser.track_download(download);
            }
        });
    }

    fn track_download(self: &Rc<Self>, download: &webkit6::Download) {
        let uri = download
            .request()
            .and_then(|request| request.uri())
            .map(|uri| uri.to_string())
            .unwrap_or_else(|| "Download".to_owned());
        self.state.borrow_mut().downloads.push(DownloadRecord {
            uri: uri.clone(),
            filename: "Preparing download…".to_owned(),
            received_bytes: 0,
            finished: false,
            failed: false,
        });
        self.ui.status.set_text("Download started");

        let weak = Rc::downgrade(self);
        let destination_uri = uri.clone();
        download.connect_decide_destination(move |download, suggested_filename| {
            if let Some(browser) = weak.upgrade() {
                let destination = browser.download_destination(suggested_filename);
                let file = gio::File::for_path(&destination);
                download.set_allow_overwrite(false);
                download.set_destination(&file.uri());
                browser.update_download(&destination_uri, |record| {
                    record.filename = destination
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or(suggested_filename)
                        .to_owned();
                });
                true
            } else {
                false
            }
        });

        let weak = Rc::downgrade(self);
        let progress_uri = uri.clone();
        download.connect_received_data(move |download, _| {
            if let Some(browser) = weak.upgrade() {
                let received = download.received_data_length();
                browser.update_download(&progress_uri, |record| record.received_bytes = received);
            }
        });

        let weak = Rc::downgrade(self);
        let finished_uri = uri.clone();
        download.connect_finished(move |_| {
            if let Some(browser) = weak.upgrade() {
                browser.update_download(&finished_uri, |record| record.finished = true);
                browser.ui.status.set_text("Download finished");
                if browser.ui.library.reveals_child() {
                    browser.refresh_library();
                }
            }
        });

        let weak = Rc::downgrade(self);
        let failed_uri = uri;
        download.connect_failed(move |_, _| {
            if let Some(browser) = weak.upgrade() {
                browser.update_download(&failed_uri, |record| record.failed = true);
                browser.ui.status.set_text("Download failed");
                if browser.ui.library.reveals_child() {
                    browser.refresh_library();
                }
            }
        });
    }

    fn download_destination(&self, suggested_filename: &str) -> PathBuf {
        let directory = self.state.borrow().preferences.download_directory.clone();
        let directory = expand_home_directory(&directory);
        let _ = fs::create_dir_all(&directory);
        directory.join(safe_filename(suggested_filename))
    }

    fn update_download(&self, uri: &str, change: impl FnOnce(&mut DownloadRecord)) {
        if let Some(record) = self
            .state
            .borrow_mut()
            .downloads
            .iter_mut()
            .rev()
            .find(|record| record.uri == uri)
        {
            change(record);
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
                    .map(|tab| {
                        (
                            tab.id,
                            tab.title.clone(),
                            tab.pinned,
                            tab.private,
                            tab.split_view.is_some(),
                        )
                    })
                    .collect::<Vec<_>>(),
                state.active,
            )
        };

        for (id, title, pinned, private, split) in tabs {
            let title = if pinned {
                title.chars().next().unwrap_or('•').to_string()
            } else {
                title
            };
            let label = if private {
                format!("◒ {title}")
            } else {
                title
            };
            let label = if split { format!("▯ {label}") } else { label };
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

        let (downloads, bookmarks, history): (
            Vec<DownloadRecord>,
            Vec<Bookmark>,
            Vec<HistoryEntry>,
        ) = {
            let state = self.state.borrow();
            (
                state.downloads.clone(),
                state.bookmarks.clone(),
                state.history.clone(),
            )
        };

        append_section(&self.ui.library_list, "Downloads");
        if downloads.is_empty() {
            append_empty(&self.ui.library_list, "No downloads in this session");
        } else {
            for download in downloads.iter().rev().take(12) {
                append_download(&self.ui.library_list, download);
            }
        }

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
        self.store.save_preferences(&state.preferences);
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

fn append_download(container: &GtkBox, download: &DownloadRecord) {
    let status = if download.failed {
        "failed"
    } else if download.finished {
        "finished"
    } else {
        "downloading"
    };
    let label = Label::new(Some(&format!(
        "{} · {} · {}",
        download.filename,
        human_bytes(download.received_bytes),
        status
    )));
    label.add_css_class("sable-empty");
    label.set_halign(Align::Start);
    label.set_wrap(true);
    label.set_tooltip_text(Some(&download.uri));
    container.append(&label);
}

fn normalize_address_with_template(input: &str, search_template: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return BLANK_PAGE.to_owned();
    }
    if input.contains("://") || input.starts_with("about:") || input.starts_with("file:") {
        return input.to_owned();
    }
    if input.contains(char::is_whitespace) {
        let query = percent_encode(input);
        return if search_template.contains("{query}") {
            search_template.replace("{query}", &query)
        } else {
            format!("{search_template}{query}")
        };
    }
    format!("https://{input}")
}

fn parse_bookmark_html(contents: &str, imported_at: u64) -> Vec<Bookmark> {
    let mut bookmarks = Vec::new();
    for line in contents.lines() {
        let lower = line.to_ascii_lowercase();
        let Some(anchor) = lower.find("<a ") else {
            continue;
        };
        let Some(href_start) = lower[anchor..].find("href=\"") else {
            continue;
        };
        let href_start = anchor + href_start + "href=\"".len();
        let Some(href_end) = contents[href_start..].find('"') else {
            continue;
        };
        let href_end = href_start + href_end;
        let uri = html_unescape(&contents[href_start..href_end]);
        if uri.is_empty() || !uri.contains(':') {
            continue;
        }
        let title_start = contents[href_end..]
            .find('>')
            .map(|offset| href_end + offset + 1);
        let title_end = lower[href_end..]
            .find("</a>")
            .map(|offset| href_end + offset);
        let title = match (title_start, title_end) {
            (Some(start), Some(end)) if end >= start => {
                html_unescape(&strip_html(&contents[start..end]))
            }
            _ => uri.clone(),
        };
        if !bookmarks
            .iter()
            .any(|bookmark: &Bookmark| bookmark.uri == uri)
        {
            bookmarks.push(Bookmark {
                title: if title.is_empty() { uri.clone() } else { title },
                uri,
                created_at: imported_at,
            });
        }
    }
    bookmarks
}

fn strip_html(value: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(character),
            _ => {}
        }
    }
    result.trim().to_owned()
}

fn html_unescape(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn web_settings(preferences: &Preferences) -> Settings {
    let settings = Settings::new();
    configure_web_settings(&settings, preferences);
    settings
}

fn configure_web_settings(settings: &Settings, preferences: &Preferences) {
    settings.set_enable_javascript(preferences.javascript_enabled);
    settings.set_enable_hyperlink_auditing(false);
    settings.set_enable_dns_prefetching(false);
    settings.set_enable_webgl(true);
    settings.set_enable_media(true);
}

fn configure_user_content(
    manager: &UserContentManager,
    preferences: &Preferences,
    extensions_directory: &Path,
) {
    manager.remove_all_style_sheets();
    manager.remove_all_scripts();
    if preferences.content_blocking {
        let stylesheet = UserStyleSheet::new(
            ".ad, .ads, .advertisement, .advert, [id*='advert'], [class*='advert'], \
             [id*='sponsor'], [class*='sponsor'], iframe[src*='doubleclick'], \
             iframe[src*='googlesyndication'] { display: none !important; }",
            UserContentInjectedFrames::AllFrames,
            UserStyleLevel::User,
            &[],
            &[],
        );
        manager.add_style_sheet(&stylesheet);
    }
    if !preferences.extensions_enabled {
        return;
    }

    let mut extension_files = fs::read_dir(extensions_directory)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    extension_files.sort();
    for path in extension_files {
        let Some(extension) = path.extension().and_then(|extension| extension.to_str()) else {
            continue;
        };
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        match extension {
            "css" => {
                let stylesheet = UserStyleSheet::new(
                    &source,
                    UserContentInjectedFrames::AllFrames,
                    UserStyleLevel::User,
                    &[],
                    &[],
                );
                manager.add_style_sheet(&stylesheet);
            }
            "js" => {
                let script = UserScript::new(
                    &source,
                    UserContentInjectedFrames::AllFrames,
                    UserScriptInjectionTime::Start,
                    &[],
                    &[],
                );
                manager.add_script(&script);
            }
            _ => {}
        }
    }
}

fn expand_home_directory(directory: &str) -> PathBuf {
    if directory == "~" {
        return std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(directory));
    }
    if let Some(rest) = directory.strip_prefix("~/") {
        return std::env::var("HOME")
            .map(|home| Path::new(&home).join(rest))
            .unwrap_or_else(|_| PathBuf::from(directory));
    }
    PathBuf::from(directory)
}

fn safe_filename(name: &str) -> String {
    let cleaned = name
        .chars()
        .map(|character| match character {
            '/' | '\\' | '\0' => '_',
            _ => character,
        })
        .collect::<String>();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        "download".to_owned()
    } else {
        cleaned
    }
}

fn human_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

const READER_ENABLE_SCRIPT: &str = r#"
(() => {
  const id = 'sable-reader-style';
  if (document.getElementById(id)) return;
  const focus = document.querySelector('article, main, [role="main"]');
  if (focus) focus.setAttribute('data-sable-reader-focus', 'true');
  const style = document.createElement('style');
  style.id = id;
  style.textContent = `
    body { background: #f7f7f5 !important; color: #232323 !important; }
    body > *:not(article):not(main):not([role="main"]):not(style):not(script) { display: none !important; }
    article, main, [role="main"], [data-sable-reader-focus] {
      display: block !important; max-width: 760px !important; margin: 52px auto !important;
      padding: 0 28px !important; font: 20px/1.72 Georgia, serif !important;
    }
    img, video { max-width: 100% !important; height: auto !important; }
  `;
  document.documentElement.appendChild(style);
})();
"#;

const READER_DISABLE_SCRIPT: &str = r#"
(() => {
  document.getElementById('sable-reader-style')?.remove();
  document.querySelectorAll('[data-sable-reader-focus]').forEach((node) =>
    node.removeAttribute('data-sable-reader-focus'));
})();
"#;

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
    use super::{normalize_address_with_template, parse_bookmark_html, BLANK_PAGE};

    const DEFAULT_SEARCH_TEMPLATE: &str = "https://duckduckgo.com/?q={query}";

    #[test]
    fn turns_words_into_a_search() {
        assert_eq!(
            normalize_address_with_template("quiet linux browser", DEFAULT_SEARCH_TEMPLATE),
            "https://duckduckgo.com/?q=quiet+linux+browser"
        );
    }

    #[test]
    fn recognizes_addresses() {
        assert_eq!(
            normalize_address_with_template("example.com", DEFAULT_SEARCH_TEMPLATE),
            "https://example.com"
        );
        assert_eq!(
            normalize_address_with_template("http://localhost:3000", DEFAULT_SEARCH_TEMPLATE),
            "http://localhost:3000"
        );
        assert_eq!(
            normalize_address_with_template("", DEFAULT_SEARCH_TEMPLATE),
            BLANK_PAGE
        );
    }

    #[test]
    fn uses_the_configured_search_template() {
        assert_eq!(
            normalize_address_with_template(
                "sable browser",
                "https://search.example/?term={query}"
            ),
            "https://search.example/?term=sable+browser"
        );
    }

    #[test]
    fn imports_standard_netscape_bookmark_exports() {
        let bookmarks = parse_bookmark_html(
            r#"<DT><A HREF="https://example.com/?a=1&amp;b=2">Example <B>bookmark</B></A>"#,
            42,
        );
        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0].title, "Example bookmark");
        assert_eq!(bookmarks[0].uri, "https://example.com/?a=1&b=2");
        assert_eq!(bookmarks[0].created_at, 42);
    }
}
