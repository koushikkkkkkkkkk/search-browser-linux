# Sable visual-reference protocol

Sable is a distinct Linux browser. Its interface takes measured inspiration from the
upstream Search layout, but it deliberately uses the Sable name and mark rather than
Search trademarks or iconography.

## Reference state

The comparison source is the upstream Search repository's published README
screenshot. It shows the intended quiet sidebar composition: a 232-point
left rail, small toolbar tiles, 28-point tab rows, a muted selected-tab pill, and a
single rounded page card on a pale frame.

The source image is intentionally not committed to this repository. To refresh it
for a local review checkout, clone `driceroland/Search` outside the project and copy
`.github/screenshot.png` into a local, ignored `.work/reference/` directory.

Use this test state when reviewing Sable:

1. Wayland/Hyprland session, compositor scale 1.0, system light mode.
2. Sable window at 1600 × 900 CSS pixels (including GTK's normal system title bar).
3. Sidebar layout selected; four ordinary tabs plus one new-tab row; one active tab.
4. Address command field dismissed, no library panel, no settings dialog, and a
   white page loaded in the content card. Capture a second state with `Ctrl+L`
   to check the centred over-page command field.
5. Repeat in dark mode to check palette inversion and contrast.

## Measured targets

These values are copied from upstream `Sources/Search/Design.swift` and adjacent
layout code. They are implementation targets for GTK CSS and widget construction,
not a claim that GTK and AppKit rasterize identically. `src/theme.rs` also contains
unit tests that retain the core geometry, card, omnibox, and light/dark palette
tokens in CI; use those tests together with the screenshot protocol below.

| Element | Target |
| --- | ---: |
| Sidebar width | 232 px |
| Normal top strip | 52 px |
| Compact / command strip | 36 px |
| Sidebar tab row | 28 px |
| Roomy sidebar tab row | 36 px |
| Card gap around page | 8 px |
| Page-card radius | 10 px |
| Tab and pin-pill radius | 9 px |
| Tab gap | 2 px |
| Standard top tab width | 186 px |
| Omnibox max width | 560 px |
| Over-page omnibox height / radius | 50 px / 14 px |
| Pinned/new-tab tile width | 30 px |
| Card border opacity | 0.08 black |
| Card shadow | 0.07 black, radius 6 px, y 1 px |

## Review checklist

- The sidebar has no competing visual furniture: selected state is a soft grey pill;
  hover is quieter; inactive labels are muted.
- The page is visually primary and sits on an 8 px pale frame with a 10 px card.
- Command navigation is transient and centred over the page. `Ctrl+L` exposes and
  focuses it, `Enter` loads and hides it, and `Escape` or a click on the scrim dismisses it.
- Light and dark variants preserve hierarchy without hard-coded page colours.
- Capture before/after screenshots at the fixed state above and compare geometry,
  palette, and state styling, allowing only platform text rasterization differences.

## Limits

Search is a native macOS SwiftUI/AppKit application; Sable is a native GTK4/WebKitGTK
application on Linux. Pixel identity must therefore be demonstrated on a target
CachyOS + Hyprland system through side-by-side screenshots, rather than inferred
from source values alone.
