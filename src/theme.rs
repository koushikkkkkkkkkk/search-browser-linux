use gtk::gdk;

pub const CSS: &str = r#"
/* Search-derived Linux chrome. Values below are transcribed from Search's
 * Design.swift metrics/palette: frame 0.955, hairline 0.91, card edge 0.08,
 * card shadow 0.07, 232px side rail, 28px side rows, and 8/10px card geometry. */
window {
  background: #f4f4f4;
  color: #171717;
  font-family: Inter, Cantarell, sans-serif;
}

/* GTK boxes are transparent unless their own CSS node paints a background.
 * Keep every chrome and page staging layer explicitly opaque so WebKit's empty
 * pages can never reveal the compositor or desktop behind Sable. */
#sable-root,
#sable-window-content,
#sable-page-area {
  background: #f4f4f4;
}

#sable-content-overlay,
#sable-content-row,
#sable-page-stack,
#sable-page-stage,
#sable-page-card {
  background: #ffffff;
}

#sable-sidebar {
  min-width: 232px;
  background: #f4f4f4;
  border-right: 1px solid #e8e8e8;
  padding: 8px 10px;
}

#sable-sidebar-header {
  min-height: 52px;
  margin: 0;
  spacing: 4px;
}

/* Sable's distinct mark occupies the same restrained 30px tile rhythm as
 * Search's pinned tiles, without reusing Search branding or macOS controls. */
#sable-brand,
#sable-sidebar-header button {
  min-width: 30px;
  min-height: 30px;
  border-radius: 9px;
}

#sable-brand {
  background: #ececec;
  color: #8c8c8c;
  font-size: 10px;
  font-weight: 700;
}

#sable-sidebar-header button {
  background: #ececec;
}

#sable-sidebar-header button:hover {
  background: #e9e9e9;
}

#sable-tab-scroll,
#sable-tabs {
  background: transparent;
}

#sable-top-tab-slot {
  min-height: 28px;
  padding: 4px 8px;
  border-bottom: 1px solid #e8e8e8;
  background: #ffffff;
}

#sable-top-tab-slot .sable-tab {
  margin: 0 1px;
}

.sable-tab {
  min-height: 28px;
  margin: 1px 0;
  padding: 0 10px;
  border: 0;
  border-radius: 9px;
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
  /* sideWash on Search's 0.955 frame: black at 0.0628 alpha */
  background: #e4e4e4;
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
  border: 1px solid rgba(23, 23, 23, 0.08);
  border-radius: 10px;
  box-shadow: 0 1px 6px rgba(0, 0, 0, 0.07);
}

/* The command field is raised above the page, as Search's over-page
 * omnibox is. It is intentionally the only item in this surface. */
#sable-topbar {
  background: transparent;
}

#sable-address {
  min-height: 50px;
  min-width: 240px;
  max-width: 560px;
  padding: 0 22px;
  margin: 0;
  border: 1px solid #e8e8e8;
  border-radius: 14px;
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
  #sable-window-content,
  #sable-page-area,
  #sable-sidebar,
  .sable-status {
    background: #131313;
    color: #ededed;
  }

  #sable-sidebar {
    border-right-color: #333333;
  }

  #sable-top-tab-slot { background: #1c1c1c; border-bottom-color: #333333; }
  #sable-brand { background: #1d1d1d; color: #949494; }
  #sable-sidebar-header button { background: #1d1d1d; }
  #sable-sidebar-header button:hover { background: #212121; }
  .sable-tab { color: #949494; }
  .sable-tab:hover { background: #212121; color: #ededed; }
  .sable-tab.active { background: #272727; color: #ededed; }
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

  #sable-content-overlay,
  #sable-content-row,
  #sable-page-stack,
  #sable-page-stage,
  #sable-page-card,
  #sable-address,
  #sable-panel { background: #1c1c1c; border-color: #333333; color: #ededed; }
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

#[cfg(test)]
mod tests {
    use super::CSS;

    #[test]
    fn keeps_the_measured_search_layout_tokens() {
        for token in [
            "#sable-window-content",
            "#sable-page-stage",
            "min-width: 232px;",
            "min-height: 28px;",
            "padding: 8px;",
            "border-radius: 10px;",
            "max-width: 560px;",
            "min-height: 50px;",
            "border-radius: 14px;",
            "box-shadow: 0 1px 6px rgba(0, 0, 0, 0.07);",
        ] {
            assert!(
                CSS.contains(token),
                "missing visual reference token: {token}"
            );
        }
    }

    #[test]
    fn keeps_light_and_dark_reference_palette_steps() {
        for token in [
            "background: #f4f4f4;",
            "background: #ffffff;",
            "color: #171717;",
            "background: #131313;",
            "background: #1c1c1c;",
            "color: #ededed;",
        ] {
            assert!(
                CSS.contains(token),
                "missing palette reference token: {token}"
            );
        }
    }
}
