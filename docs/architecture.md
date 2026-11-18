# Sable Option B architecture

Sable’s browser chrome and its web-page renderer are deliberately separate concerns.

```text
+-------------------- GTK4 application window ----------------------+
|  trusted local WebKitGTK chrome  |  native direct page host       |
|  ui/chrome.html                  |  one attached view at a time   |
|  CSS tab rail + address field    |  untrusted website documents   |
+----------------------+-----------+-------------------------------+
                       | typed JSON bridge
                       v
                Rust browser controller
                session / tab lifetime / navigation
```

## The ownership boundary

### Trusted local chrome

`ui/chrome.html` is embedded into the executable at compile time. It does not fetch frameworks, fonts, icon packs, or other remote assets. It renders Sable’s own controls with DOM/CSS and uses only `textContent` for page-derived tab labels.

Its `WebKitUserContentManager` registers one script-message handler named `sable`. Chrome posts a narrow JSON command such as:

```json
{ "type": "navigate", "value": "example.com" }
```

Rust parses this command into `ChromeAction`, performs navigation or tab management, serializes `ChromeState`, and evaluates one state-delivery call in the local chrome document. The state contains display data only: tab IDs/titles/privacy markers, selected tab, URL, loading state, and back/forward availability.

### Untrusted page views

Every browser tab is a separate `WebKitWebView` built and hosted directly in GTK. These views do **not** use the chrome `UserContentManager`, so a site cannot reach `window.webkit.messageHandlers.sable` and cannot invoke browser actions through the bridge.

Normal views share WebKitGTK’s normal network session. Private views use an ephemeral `NetworkSession` and are omitted from saved session metadata. Restored regular tabs begin as lightweight state records and construct a page `WebKitWebView` only on first selection.

## Why this is Wayland-safe

There is no attempt to embed a foreign child surface into a generic window. GTK owns the top-level window and every WebKitGTK view lives in GTK’s widget hierarchy. That is the normal Linux/Wayland WebKitGTK route.

This differs from an X11-only direct child-webview design, and also from off-screen rendering. Sable does not copy page frames to an intermediate CPU buffer, upload them as textures, forward synthetic pointer events, or operate a second toolkit loop. Page input, IME, selection, context menus, accessibility, and rendering remain in normal WebKitGTK/GTK ownership.

## Visual-control boundary

HTML/CSS controls the Sable interface: spacing, rail width, selected tabs, icon state, typography, shadows, and dark palette. GTK controls only opaque host surfaces; the active WebKit page is attached directly to the entire remaining pane without an intermediate GTK card or stack. A website is never painted into the chrome DOM, so this does not make pages visually identical across WebKit ports; it gives the app’s own UI a predictable and inspectable CSS system.

## Explicit non-goals for this reset

- Running the original macOS SwiftUI/AppKit/WKWebView source on Linux.
- Embedding `WKWebView` on Linux.
- Firefox/Gecko, userChrome CSS, or a Firefox profile as the application.
- Electron or a bundled Chromium runtime.
- Off-screen WebKitGTK-to-texture composition.
- Claiming pixel identity with macOS without target-system screenshot proof.

## Rebuild sequence

The new bridge is intentionally small before higher-level browser features return:

1. Verify the opacity and input behavior on CachyOS + Hyprland.
2. Capture a fixed reference state for CSS geometry and typography.
3. Reintroduce downloads, bookmarks, history, permissions, and settings as explicit bridge/API additions.
4. Add production-quality persistence/privacy behavior feature by feature, with tests and target-system validation.

This order keeps the architecture reviewable: every new browser capability must declare whether it belongs in native state, trusted chrome state, or a WebKit page callback.
