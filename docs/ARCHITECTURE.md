# Sable architecture

## Product boundary

Sable is a Firefox distribution, not a browser engine rewrite and not a privileged add-on. Gecko continues to provide networking, multiprocess site isolation, sandboxing, WebExtensions, DevTools, password management, downloads, media, WebAuthn, and PDF viewing.

Sable owns the browser chrome, default experience, branding, update/rebase process, and Linux distribution integration.

## Maintained patch surface

The overlay tool changes only the following Firefox source locations:

| Firefox location | Purpose |
|---|---|
| `browser/themes/shared/sable.css` | Final, compiled Search-derived chrome stylesheet |
| `browser/themes/shared/jar.inc.mn` | Registers that stylesheet as `chrome://browser/skin/sable.css` |
| `browser/base/content/browser.xhtml` | Loads the final stylesheet after Firefox's browser skin |
| `browser/app/profile/firefox.js` | Adds scoped default layout/privacy preferences |
| `browser/branding/sable/` | Creates separate provisional development branding |

The tool verifies the source anchors before it changes them. A Firefox update that moves an anchor fails loudly rather than silently producing a partial browser build.

## Native vertical tabs

Sable relies on Firefox's built-in vertical-tab implementation, enabled by the `sidebar.verticalTabs` default preference. Firefox remains responsible for:

- tab accessibility roles and keyboard movement;
- drag/drop, pinned-tab behavior, tab groups, context menus, and tab process state;
- restoring sessions and private windows;
- user-controlled switch between side and top tabs.

The stylesheet changes only the geometry and rendering: a 232 px rail, 176–440 px safe width range, compact rows, subdued active state, and the Search palette.

## Hyprland and Wayland policy

The build deliberately does not embed compositor-specific scripts or force GPU command-line flags. Firefox's Wayland support should run with the desktop's normal portal, PipeWire, Mesa/VA-API, input, and scaling stack.

Sable-specific distribution work should provide:

- a stable Linux desktop ID and icon;
- a normal XDG/Pacman package, not an in-app binary updater;
- portal-friendly file chooser, notification, and screen-share behavior inherited from Firefox;
- performance measurements on a real Hyprland session before changing defaults.

A browser must not attempt to control Hyprland workspaces or global bindings. Those remain compositor and user configuration concerns.

## Performance policy

The browser should be profiled before being “optimized.” The baseline measurements are cold start, warm start, first page paint, background-tab memory, scrolling frame time at the target refresh rate, video playback, and tab restore time.

Do not ship these anti-patterns:

- forced GPU blocklist bypasses;
- a release-wide `-march=native` binary that excludes other CachyOS users;
- background polling solely to animate UI;
- invasive Gecko modifications that complicate security updates.

Firefox's existing inactive-tab and process policies should be benchmarked first. Any additional discarding/suspension policy must preserve form state, downloads, audio, WebRTC, pinned tabs, and accessibility expectations.
