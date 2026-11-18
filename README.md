# Sable for Linux

Sable is a standalone, Wayland-first Linux browser with a **local HTML/CSS browser chrome** and native WebKitGTK page views. It is a clean architectural reset—not a Firefox theme, Firefox fork, Electron shell, profile hack, or attempt to run AppKit/SwiftUI on Linux.

The design direction is informed by the restraint and information hierarchy of [Search](https://github.com/driceroland/Search), while using distinct Sable branding and a Linux-native runtime.

> **Architecture reset — Option B.** The previous all-GTK custom chrome has been removed. Sable now uses a trusted local HTML/CSS document for the tab rail and address controls, plus separate native WebKitGTK views for websites. This provides CSS-level control over the browser UI without embedding one toolkit into another or using an off-screen texture bridge.

## What works now

- local HTML/CSS Sable chrome: tab list, tab close controls, address/search field, page status, back/forward/reload, and private/new tab controls
- normal and ephemeral private WebKitGTK tabs
- direct native GTK/WebKitGTK page hosting for Wayland (no X11-only child-window embedding)
- URL navigation and DuckDuckGo search fallback
- native shortcuts: `Ctrl+L`, `Ctrl+T`, `Ctrl+Shift+T`, `Ctrl+W`, `Ctrl+R`, `Alt+Left`, and `Alt+Right`
- session restoration of regular tabs, with lazy WebKit view construction for inactive restored tabs
- explicit opaque host/page surfaces intended to avoid compositor/desktop bleed-through while pages initialize
- a small, typed JSON bridge between the local chrome and the native controller

Downloads, bookmark/history UI, reader mode, split panes, extension APIs, and a permission UI are intentionally **not carried over** from the retired architecture. They must be rebuilt against the new bridge rather than silently bolted onto it.

## Install and run on CachyOS / Arch / Hyprland

From a terminal on an Arch-based system, this command clones the current branch, installs native dependencies when needed, builds the optimized binary, installs it under `~/.local`, and starts it:

```bash
git clone --branch arena/4e282143-search-browser-linux --single-branch https://github.com/koushikkkkkkkkkk/search-browser-linux.git && cd search-browser-linux && ./scripts/install-arch.sh --run
```

For a source checkout after dependencies are installed:

```bash
./scripts/run.sh
```

Sable uses the system `webkitgtk-6.0` package rather than bundling Chromium or Electron. The installer also ensures `gst-plugins-good` is present so WebKit's normal HTML5 video sink is available. The first Rust build downloads crates and can take several minutes; subsequent release builds are incremental.

## Controls

| Control | Action |
| --- | --- |
| `Ctrl+L` | Focus and select the address field |
| `Ctrl+T` | New regular tab |
| `Ctrl+Shift+T` | New ephemeral private tab |
| `Ctrl+W` | Close active tab |
| `Ctrl+R` | Reload active page |
| `Alt+Left` / `Alt+Right` | Back / forward |
| Address field + Enter | Load an address or search DuckDuckGo |

## Architecture

```text
Trusted local chrome document                 Untrusted web content
ui/chrome.html                                one WebKitWebView per browser tab
       │                                                 │
       │ JSON action: new/select/close/navigate          │ normal WebKitGTK navigation
       ▼                                                 ▼
src/window.rs native controller ─────── GTK4 layout / direct native hosting
       │
       ├── serializes display-only ChromeState back into the local document
       ├── owns normal and ephemeral WebKit NetworkSessions
       └── persists regular-tab session metadata
```

The chrome is compiled into the application with `include_str!`; it has no remote assets or framework runtime. Its `UserContentManager` exposes one `sable` message endpoint. Website views are built separately and do not get that endpoint, so page JavaScript cannot issue tab or navigation commands to the controller.

The GTK side deliberately stays small: it lays out the opaque chrome host and page host, owns the Wayland-native WebKitGTK views, and does not try to place a GTK surface inside a foreign window or copy browser frames through a custom GPU compositor. See [`docs/architecture.md`](docs/architecture.md) for the boundary and trade-offs.

## Data

Sable keeps its session metadata under:

```text
$XDG_DATA_HOME/sable/session.json
# normally: ~/.local/share/sable/session.json
```

Private tabs are excluded from the saved session. Version 0.2 uses a new session format; the retired native-chrome session shape is intentionally not migrated.

## Development

```bash
# Format, tests, and Clippy.
./scripts/check.sh

# Build an optimized binary.
cargo build --release

# Test without existing Sable session state.
XDG_DATA_HOME="$(mktemp -d)" ./target/release/sable-browser
```

## License and attribution

Sable is MIT licensed; see [LICENSE](LICENSE). Search remains a separate project by its authors. Sable does not include or reuse Search’s name, icon, or source files; see [ATTRIBUTION.md](ATTRIBUTION.md).
