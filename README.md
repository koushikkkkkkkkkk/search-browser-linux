# Sable Browser for Linux

Sable is a native, Wayland-first Linux browser rebuilt from the public [Search](https://github.com/driceroland/Search) design and behavior specification. It is **not** a Firefox theme, Firefox fork, Electron shell, or browser-profile hack.

- **Rust** application and state model
- **GTK4** custom browser chrome for CachyOS, Omarchy, and Hyprland
- **WebKitGTK 6** for isolated web-page rendering
- local session, bookmarks, and history under the XDG data directory
- Search-derived side tabs, top tabs, carded page frame, omnibox, light/dark palette, and keyboard-first controls

> Status: native browser foundation. The first runnable milestone is a real GTK/WebKit browser window with live tabs, navigation, persistent session/history/bookmarks, side/top layouts, and an isolated visual identity. Features such as private data stores, downloads UI, reader mode, content blocking, element hiding, password storage, split view, import, and extension support are intentionally not claimed until they are implemented and tested.

## Install and run on Omarchy / CachyOS

This no longer needs Firefox, Python, Mach, `uv`, or a source checkout of Gecko.

```bash
git clone --branch arena/4e282143-search-browser-linux --single-branch \
  https://github.com/koushikkkkkkkkkk/search-browser-linux.git
cd search-browser-linux

# Installs the native compiler and WebKit/GTK development libraries.
./scripts/install-arch-deps.sh

# Builds and launches the native browser.
./scripts/run.sh
```

The first Cargo build downloads Rust crates and can take several minutes. Later runs are incremental. For an optimized binary:

```bash
cargo run --release
```

## What opens

Sable starts as its own application with a blank page. Type an address in the central field, or type words to search DuckDuckGo. The first normal tab is persisted automatically; session, bookmarks, and history live only in:

```text
$XDG_DATA_HOME/sable/
# normally: ~/.local/share/sable/
```

No normal Firefox profile, Firefox data, or Firefox executable is used.

## Controls available now

| Control | Action |
|---|---|
| `+` | New tab |
| `⇆` | Move the native tab rail between the side and top |
| `←` / `→` / `↻` | Back / forward / reload |
| `☆` | Add or remove the current page from bookmarks |
| `☷` | Open history and bookmarks |
| Address field + Enter | Navigate or search |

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
src/model.rs      tab/session/bookmark/history domain state
src/storage.rs    XDG-local JSON persistence with atomic replacement
src/theme.rs      Search-derived geometry and light/dark visual tokens
```

The original Search project is an important design and behavior reference. Sable does not reuse the `Search` name or icon; those are reserved by Office Commun in the upstream project.

## License

Sable source is MIT licensed. See [LICENSE](LICENSE). Search remains separately licensed by its authors; see [ATTRIBUTION.md](ATTRIBUTION.md).
