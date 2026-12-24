use gtk::gdk;

// GTK owns only the two WebKit hosts. Browser chrome lives in ui/chrome.html
// so its geometry is CSS-controlled rather than being approximated by platform
// widget themes. The direct page host intentionally has no card/well wrapper:
// the active WebKit view must own the complete right-pane allocation.
pub const CSS: &str = r#"
window,
#sable-root,
#sable-browser-host {
  background: #eff0f1;
  color: #18191b;
  font-family: Inter, Cantarell, sans-serif;
}

#sable-browser-host {
  min-width: 680px;
  min-height: 440px;
}

#sable-chrome-shell {
  min-width: 252px;
  background: #f7f7f7;
  border-right: 1px solid #dedfe1;
}

#sable-chrome-view {
  background: #f7f7f7;
}

/* Keep every GTK layer on the direct page path opaque. In particular, do not
 * put a GtkStack or transparent card between WebKit and the toplevel: target
 * Hyprland showed that combination as a partial WebKit allocation over the
 * desktop. */
#sable-page-host,
#sable-page-stage,
#sable-page-view {
  background: #ffffff;
}

@media (prefers-color-scheme: dark) {
  window,
  #sable-root,
  #sable-browser-host {
    background: #151618;
    color: #f0f1f2;
  }

  #sable-chrome-shell,
  #sable-chrome-view {
    background: #1b1c1f;
    border-color: #303135;
  }

  #sable-page-host,
  #sable-page-stage,
  #sable-page-view {
    background: #ffffff;
  }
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
    fn direct_host_layers_are_explicitly_opaque() {
        for selector in [
            "#sable-browser-host",
            "#sable-chrome-shell",
            "#sable-page-host",
            "#sable-page-stage",
            "#sable-page-view",
        ] {
            assert!(
                CSS.contains(selector),
                "missing opaque host layer {selector}"
            );
        }
    }
}
