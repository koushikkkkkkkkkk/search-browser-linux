# Sable visual-reference protocol — HTML/CSS chrome reset

Sable is a distinct Linux browser with a local HTML/CSS browser chrome. The target is a quiet, carded, sidebar-oriented visual hierarchy inspired by the public Search design, not a claim that AppKit/Safari pixels can be transported to Linux.

## Fixed review state

Use this state for all comparisons:

1. CachyOS + Hyprland, scale `1.0`, at `1600 × 900` application pixels.
2. Sable sidebar is visible at its fixed `252 px` host width.
3. Four regular tabs and one private tab exist; a regular tab is active.
4. No page has a visual site error; use a white, simple document for the active page.
5. Capture light and dark system modes.
6. Capture a second state with the address field focused via `Ctrl+L`.

The reference may be the upstream Search public screenshot, but it is not committed or redistributed in this repository. Keep any local reference copy under ignored `.work/reference/`.

## Measured CSS targets

| Element | Target |
| --- | ---: |
| Native chrome host width | 252 px |
| Chrome rail horizontal padding | 10 px |
| Brand/control tile | 30 px |
| Address field height / radius | 39 px / 11 px |
| Tab row minimum height / radius | 34 px / 9 px |
| Native page host | Fills all remaining window width and height |
| Intermediate GTK card/stack | None — removed to prevent partial allocation |
| Page-view background | Opaque white before first page paint |

## Review checklist

- Chrome and the entire page host are fully painted: no desktop, wallpaper, or unrelated window content is visible through either pane during load.
- Tab titles truncate rather than expanding the rail.
- Selected tab is a muted, low-contrast pill; hover is quieter than selected state.
- The address field remains the primary browser command surface.
- Private state is visible but not alarmist.
- Back and forward controls are visibly disabled when their history operations are unavailable.
- Page content is directly hosted by WebKitGTK; no screenshot/texture copy artifacts or input-delay layer should exist.
- Compare geometry and visual hierarchy, allowing platform-specific font rasterization and WebKit page-rendering differences.

## Limits

The chrome can be made CSS-precise because it is local HTML. The page content is still WebKitGTK on Linux, not macOS WKWebView, and its rendering, media support, GPU path, accessibility integration, and browser engine behavior are not evidence of Safari parity. Record actual target-system captures before claiming visual fidelity.
