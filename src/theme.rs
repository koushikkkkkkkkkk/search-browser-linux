use gtk::gdk;

pub const CSS: &str = r#"
/* Search-derived Linux chrome. Keep all app-specific colours and measurements
 * here so visual changes remain deliberate and reviewable. */
window {
  background: #f4f4f4;
  color: #171717;
  font-family: Inter, Cantarell, sans-serif;
}

#sable-root {
  background: #f4f4f4;
}

#sable-sidebar {
  min-width: 232px;
  background: #f4f4f4;
  border-right: 1px solid #e8e8e8;
  padding: 8px;
}

#sable-sidebar-header {
  min-height: 36px;
  margin: 0 0 7px;
}

#sable-brand {
  color: #171717;
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.04em;
}

#sable-tab-scroll,
#sable-tabs {
  background: transparent;
}

.sable-tab {
  min-height: 32px;
  margin: 1px 0;
  padding: 0 8px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  box-shadow: none;
  color: #8c8c8c;
  font-size: 12px;
  font-weight: 500;
}

.sable-tab:hover {
  background: #eaeaea;
  color: #171717;
}

.sable-tab.active {
  background: #dbdbdb;
  color: #171717;
}

.sable-tab.pinned {
  font-weight: 700;
}

.sable-tab-private {
  color: #b5540a;
}

#sable-new-tab,
#sable-close,
#sable-new-private,
#sable-reader,
#sable-split,
#sable-downloads,
#sable-settings,
#sable-layout,
#sable-back,
#sable-forward,
#sable-reload,
#sable-bookmark,
#sable-library {
  min-width: 30px;
  min-height: 30px;
  padding: 0;
  border-radius: 7px;
  border: 0;
  background: transparent;
  box-shadow: none;
  color: #8c8c8c;
}

#sable-new-tab:hover,
#sable-close:hover,
#sable-new-private:hover,
#sable-reader:hover,
#sable-split:hover,
#sable-downloads:hover,
#sable-settings:hover,
#sable-layout:hover,
#sable-back:hover,
#sable-forward:hover,
#sable-reload:hover,
#sable-bookmark:hover,
#sable-library:hover {
  background: #e6e6e6;
  color: #171717;
}

#sable-page-area {
  padding: 8px;
}

#sable-page-card {
  background: #ffffff;
  border: 1px solid #e8e8e8;
  border-radius: 10px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

#sable-topbar {
  min-height: 52px;
  padding: 0 10px;
  border-bottom: 1px solid #e8e8e8;
  background: #f4f4f4;
}

#sable-address {
  min-height: 32px;
  min-width: 240px;
  max-width: 560px;
  padding: 0 10px;
  margin: 0 8px;
  border: 1px solid #e8e8e8;
  border-radius: 8px;
  background: #ffffff;
  color: #171717;
  box-shadow: none;
  font-size: 13px;
}

#sable-address:focus {
  border-color: #171717;
  box-shadow: 0 0 0 2px rgba(23, 23, 23, 0.82);
}

#sable-panel {
  min-width: 260px;
  max-width: 380px;
  padding: 14px;
  background: #ffffff;
  border-left: 1px solid #e8e8e8;
}

.sable-panel-title {
  margin: 2px 0 8px;
  color: #171717;
  font-size: 13px;
  font-weight: 700;
}

.sable-panel-row {
  min-height: 34px;
  padding: 5px 8px;
  border-radius: 7px;
  color: #171717;
}

.sable-panel-row:hover {
  background: #efefef;
}

.sable-empty {
  margin: 16px 4px;
  color: #8c8c8c;
  font-size: 12px;
}

.sable-status {
  padding: 5px 12px;
  background: #f4f4f4;
  color: #8c8c8c;
  font-size: 11px;
}

@media (prefers-color-scheme: dark) {
  window,
  #sable-root,
  #sable-sidebar,
  #sable-topbar,
  .sable-status {
    background: #131313;
    color: #ededed;
  }

  #sable-sidebar {
    border-right-color: #333333;
  }

  #sable-brand { color: #ededed; }
  .sable-tab { color: #949494; }
  .sable-tab:hover { background: #212121; color: #ededed; }
  .sable-tab.active { background: #303030; color: #ededed; }
  .sable-tab-private { color: #facc15; }

  #sable-new-tab,
  #sable-close,
  #sable-new-private,
  #sable-reader,
  #sable-split,
  #sable-downloads,
  #sable-settings,
  #sable-layout,
  #sable-back,
  #sable-forward,
  #sable-reload,
  #sable-bookmark,
  #sable-library { color: #949494; }

  #sable-new-tab:hover,
  #sable-close:hover,
  #sable-new-private:hover,
  #sable-reader:hover,
  #sable-split:hover,
  #sable-downloads:hover,
  #sable-settings:hover,
  #sable-layout:hover,
  #sable-back:hover,
  #sable-forward:hover,
  #sable-reload:hover,
  #sable-bookmark:hover,
  #sable-library:hover { background: #363636; color: #ededed; }

  #sable-page-card,
  #sable-address,
  #sable-panel { background: #1c1c1c; border-color: #333333; color: #ededed; }
  #sable-topbar { border-bottom-color: #333333; }
  #sable-address { color: #ededed; }
  #sable-address:focus { border-color: #ededed; box-shadow: 0 0 0 2px rgba(237, 237, 237, 0.75); }
  .sable-panel-title, .sable-panel-row { color: #ededed; }
  .sable-panel-row:hover { background: #2d2d2d; }
  .sable-empty, .sable-status { color: #949494; }
}
"#;

pub fn install() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(CSS);

    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
