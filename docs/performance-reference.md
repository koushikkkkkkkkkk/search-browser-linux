# Sable Option B performance protocol

Sable uses the system WebKitGTK runtime and direct GTK hosting. It does not bundle Chromium/Electron and does not copy WebKit frames through an off-screen GPU bridge. These choices establish a measurement plan; they are not performance claims without target-system data.

## Architecture choices under test

- The local browser chrome is a small compile-time HTML/CSS document, not a JavaScript framework bundle or remote page.
- Page content has one direct `WebKitWebView` per loaded tab.
- Restored regular tabs begin as session metadata only; WebKit views are created when selected.
- Private tabs use an ephemeral WebKit network session and are excluded from session restore.
- GTK host/page layers and the WebKit page background use explicit opaque colors to avoid compositor blending during first paint.
- There is no CPU readback/upload loop, texture compositor, synthetic input bridge, or second event loop.

## Required environment record

For each result, record:

- CachyOS version and kernel
- GTK4 and WebKitGTK package versions
- Hyprland version, scale, output refresh rate, and renderer/driver
- GPU/driver, CPU, RAM, storage, power profile
- Sable commit SHA, release/debug build, and fresh or pre-populated XDG data directory

## Scenarios

Run each case at least five times after a quiet login/reboot and report all samples plus median.

| Scenario | Measure | Expected direction |
| --- | --- | --- |
| Fresh start, one new tab | first usable chrome, first opaque page frame, peak RSS | lower is better |
| Warm start, saved active page | first usable chrome, active-page interactive time | lower is better |
| Restore 20 regular tabs | first active page interactive time, initial RSS | should stay close to one loaded view |
| Select ten restored tabs one by one | per-tab initialization time, RSS growth | cost should appear on selection, not at launch |
| Twenty loaded inactive tabs | 60-second idle CPU and RSS | no continuous CPU activity from chrome |
| Long page scroll at output refresh rate | frame pacing / input latency | direct rendering should avoid bridge-copy latency |
| New-tab first paint | compositor screenshot | no transparency/desktop bleed-through |

## Commands

```bash
cargo build --release
XDG_DATA_HOME="$(mktemp -d)" ./target/release/sable-browser
```

Use `ps`, `top`, `btop`, or the system monitor to include the Sable process and its WebKit content/network processes in memory/CPU records. Use a screen capture or compositor screenshot for opacity validation—headless CI cannot prove Hyprland rendering behavior.

## What not to claim from this document

Do not describe the system WebKitGTK binary size as Sable’s own binary size, do not present CI compilation as a GPU benchmark, and do not extrapolate WebKitGTK results to WKWebView/Safari. Measurements must come from the stated target system.
