# Visual-parity contract

The target is the upstream Search browser aesthetic, translated from its open source `Design.swift` into Firefox chrome CSS. “Exact” must be measured, not asserted: Firefox's XUL/HTML chrome, GTK metrics, font rendering, and Wayland decorations differ from SwiftUI/AppKit.

This file defines the measurable contract and the screenshot process required before claiming parity.

## Fixed visual tokens

| Element | Target |
|---|---:|
| Default tab rail width | 232 px |
| Rail minimum / maximum | 176 px / 440 px |
| Standard strip height | 52 px |
| Compact strip height | 36 px |
| Page-card outside gap | 8 px |
| Page-card radius | 10 px |
| Standard tab row | 30 px |
| Top tab gap | 2 px |
| Omnibox maximum width | 560 px |
| Chrome control width | 26 px |

The full neutral palette is declared at the beginning of [`overlay/browser/themes/shared/sable.css`](../overlay/browser/themes/shared/sable.css). Its values are copied from Search’s public design source, including the exact light/dark greys and safe/unsafe colors.

## Required reference states

Capture each state at 100%, 125%, and 200% scale on a real Hyprland Wayland session, in both light and dark mode:

1. First window, side tabs, one blank page.
2. Side tabs with normal, pinned, loading, muted, and selected tabs.
3. Top tabs with normal, pinned, loading, muted, and selected tabs.
4. Hover, pressed, keyboard-focus, and disabled states for navigation and tab controls.
5. Omnibox resting, focused, URL text, search text, and suggestion menu.
6. App/menu panel, context menu, downloads panel, bookmarks, history, and extension panel.
7. Private browsing window and security/permission notification.
8. Split browser/sidebar state, full screen, responsive minimum-size state, and compact density.
9. Reduced-motion setting and high-contrast/forced-colors fallback.

## Comparison method

1. Keep a reference screenshot from Search and the Sable screenshot at the same outer-window size and scale.
2. Compare card edge, tab rail, baseline, icon-centering, focus ring, and hover-state alignment before comparing page content.
3. Record deviations in a visual issue list with the affected Firefox revision.
4. Make CSS changes only after confirming they do not regress the other states.
5. Update the screenshots whenever Firefox changes its chrome DOM or GTK changes the client-side decoration metrics.

## Important non-goals

- Copying macOS traffic lights or AppKit shadows into Linux is not parity; the Linux version preserves the visual hierarchy while allowing Hyprland/GTK window controls to behave correctly.
- Hiding controls purely for a cleaner screenshot is not parity if it makes keyboard, screen-reader, private-window, or security behavior worse.
- Page content is rendered by Gecko, not Search's WebKit. Browser chrome is the visual contract; individual websites are not expected to match pixel-for-pixel between engines.
