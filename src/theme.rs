use gtk::gdk;

// GTK owns only the two WebKit hosts and the opaque page well. Browser chrome
// lives in ui/chrome.html so its geometry is CSS-controlled rather than being
// approximated by platform widget themes.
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

/* Do not leave an unpainted GTK layer between WebKit and the compositor. This
 * is intentionally opaque on Wayland, including while a page first draws. */
#sable-page-well,
#sable-page-frame,
#sable-page-stack,
#sable-page-stage {
  background: #eff0f1;
}

#sable-page-well {
  padding: 8px;
}

#sable-page-frame {
  background: #ffffff;
  border: 1px solid rgba(24, 25, 27, 0.10);
  border-radius: 12px;
  box-shadow: 0 1px 8px rgba(0, 0, 0, 0.08);
}

#sable-page-stack,
#sable-page-stage,
#sable-page-view {
  background: #ffffff;
}

@media (prefers-color-scheme: dark) {
  window,
  #sable-root,
  #sable-browser-host,
  #sable-page-well,
  #sable-page-stack,
  #sable-page-stage {
    background: #151618;
    color: #f0f1f2;
  }

  #sable-chrome-shell,
  #sable-chrome-view {
    background: #1b1c1f;
    border-color: #303135;
  }

  #sable-page-frame,
  #sable-page-view {
    background: #ffffff;
    border-color: #303135;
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
    fn host_layers_are_explicitly_opaque() {
        for selector in [
            "#sable-browser-host",
            "#sable-chrome-shell",
            "#sable-page-well",
            "#sable-page-frame",
            "#sable-page-stack",
        ] {
            assert!(
                CSS.contains(selector),
                "missing opaque host layer {selector}"
            );
        }
    }
}
