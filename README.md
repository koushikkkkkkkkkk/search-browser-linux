# Sable Browser for Linux

Sable is a native, Wayland-first Linux browser rebuilt from the public [Search](https://github.com/driceroland/Search) design and behavior specification. It is **not** a Firefox theme, Firefox fork, Electron shell, or browser-profile hack.

- **Rust** application and state model
- **GTK4** custom browser chrome for CachyOS, Omarchy, and Hyprland
- **WebKitGTK 6** for isolated web-page rendering
- local session, bookmarks, history, and preferences under the XDG data directory
- Search-derived side tabs, top tabs, carded page frame, omnibox, light/dark palette, and keyboard-first controls
- lazy WebKit restoration: only the selected saved tab initializes a WebKit view at launch
- ephemeral private tabs, WebKit-backed downloads, reader view, split panes, permission defaults, content hiding, credential-storage control, local CSS/JavaScript content extensions, and Netscape/Chrome/Firefox bookmark import

> Status: native browser implementation in active development. Sable now compiles in CI and includes live tabs, navigation, persistent normal-session data, private WebKit sessions, side/top layouts, downloads, settings, reader view, split panes, import, and local content extensions. A full network rule-list blocker and a dedicated password-management UI remain future work; they are not represented as complete.

## Install and run on Omarchy / CachyOS

This no longer needs Firefox, Python, Mach, `uv`, or a source checkout of Gecko.

From a terminal on CachyOS, Omarchy, or another Arch-based system, this single
command clones, installs required native packages (with a normal `sudo` prompt),
builds the optimized release binary, installs it under `~/.local`, and launches it:

```bash
git clone --branch arena/4e282143-search-browser-linux --single-branch https://github.com/koushikkkkkkkkkk/search-browser-linux.git && cd search-browser-linux && ./scripts/install-arch.sh --run
```

Subsequent source-checkout launches use the optimized release profile:

```bash
./scripts/run.sh
```

`SABLE_PREFIX=/some/prefix ./scripts/install-arch.sh` installs the binary and desktop
entry under a different user-writable prefix. The first Cargo build downloads Rust
crates and can take several minutes; later release builds are incremental.

## What opens

Sable starts as its own application with a blank page. Press `Ctrl+L` (or open a new tab) to raise the central command field, then type an address or words to search DuckDuckGo. Search URL, JavaScript, lightweight element hiding, permissions, WebKit credential storage, and download location are configurable through Settings (`Ctrl+,`). The first normal tab is persisted automatically; session, bookmarks, history, and preferences live only in:

```text
$XDG_DATA_HOME/sable/
# normally: ~/.local/share/sable/
```

No normal Firefox profile, Firefox data, or Firefox executable is used. Private tabs use an ephemeral `WebKitNetworkSession`; their tabs are excluded from session restore and history, cannot create persistent bookmarks, and do not use persistent credential storage. Downloads are saved to the configured directory and surfaced in the Library for the current process.

### Local content extensions

Sable loads local `.css` and `.js` files from:

```text
$XDG_DATA_HOME/sable/extensions/
# normally: ~/.local/share/sable/extensions/
```

CSS files are installed as WebKit user styles and JavaScript files run at document start in all frames. Enable or disable them in **Settings**; reload an existing page after changing the files or preference. These extensions are intentionally simple, local, and unrestricted: only place code you trust in this directory.

## Controls available now

| Control | Action |
|---|---|
| `+` or `Ctrl+T` | New normal tab and raise the command field |
| `◒` or `Ctrl+Shift+T` | New tab in an ephemeral private WebKit session and raise the command field |
| `Ctrl+W` | Close the current tab |
| `Ctrl+L` / `Escape` | Raise / dismiss the centred over-page omnibox |
| `Ctrl+Shift+R` | Toggle reader styling on the current page |
| `Ctrl+Shift+Enter` | Open or close a side-by-side live WebKit pane for the current tab |
| `⇆` | Move the native tab rail between the side and top |
| `Alt+Left` / `Alt+Right` / `Ctrl+R` | Back / forward / reload |
| `Ctrl+D` | Add or remove the current normal page from bookmarks |
| `Ctrl+Shift+J` | Open the in-session download list |
| `Ctrl+Y` or `Ctrl+Shift+H` | Open history, bookmarks, downloads, and bookmark import |
| `Ctrl+,` | Configure search, privacy defaults, credentials, extensions, and download location |
| Command field + Enter | Navigate or search |

## Dependencies

`install-arch-deps.sh` installs these Arch packages:

- `base-devel`, `pkgconf`, `rust`, `cargo`
- `gtk4`, `webkitgtk-6.0`
- `glib2`, `libsoup3`, `desktop-file-utils`

If Pacman reports a mirror 404, repair the Omarchy mirror first; that is a system-package mirror issue, not a Sable build issue.

## Development commands

```bash
# Format and run Rust unit tests.
./scripts/check.sh

# Run without the helper script.
cargo run

# Remove all local Sable browsing data.
rm -rf "${XDG_DATA_HOME:-$HOME/.local/share}/sable"
```

## Architecture

```text
src/main.rs       GTK application lifecycle
src/window.rs     browser chrome, tabs, WebKit views, navigation, panels
src/model.rs      tab/session/bookmark/history/download/preference domain state
src/storage.rs    XDG-local JSON persistence with atomic replacement
src/theme.rs      Search-derived geometry and light/dark visual tokens
```

The original Search project is an important design and behavior reference. Sable does not reuse the `Search` name or icon; those are reserved by Office Commun in the upstream project.

## Verification protocols

- `docs/visual-reference.md` specifies the fixed Search-comparison screenshot state.
- `docs/performance-reference.md` specifies CachyOS + Hyprland launch, memory, and
  idle-CPU measurements. It documents the required proof rather than claiming
  benchmark results that have not been measured on target hardware.

## License

Sable source is MIT licensed. See [LICENSE](LICENSE). Search remains separately licensed by its authors; see [ATTRIBUTION.md](ATTRIBUTION.md).
