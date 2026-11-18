# Sable performance-reference protocol

Sable is intended to stay small and responsive on CachyOS + Hyprland by using the
system WebKitGTK runtime rather than bundling Chromium, Electron, Firefox, or Gecko.
This document defines the measurements required before making a performance claim.

## Implementation choices currently in place

- Native Rust + GTK4 + WebKitGTK 6 only; no bundled browser engine.
- Release builds use Thin LTO, a single codegen unit, and stripped symbols.
- The normal checkout launcher uses `cargo run --release`; the Arch installer copies
  the optimized binary into `~/.local/bin`.
- Saved sessions restore tab metadata first. A WebKit view is created only when its
  tab becomes active, avoiding WebKit view initialization for every restored tab at launch.
- Private tabs use their own ephemeral WebKit network session.

## Target test environment

Record these values with every result:

- CachyOS version and kernel, WebKitGTK package version, GTK version, and GPU driver.
- Hyprland version, output resolution, compositor scale, and power profile.
- CPU model, RAM capacity, storage type, and whether the build is release mode.
- Sable commit SHA and whether the XDG data directory is fresh or pre-populated.

## Required measurements

Run each test at least five times after a reboot or a quiet login session. Report the
median and the full sample set; do not report only the best result.

| Scenario | Measure | Acceptance direction |
| --- | --- | --- |
| Fresh launch, one blank tab | first usable window latency, peak RSS | lower is better |
| Warm launch, one previously visited page | first usable window latency, idle CPU | lower is better |
| Restore 20 saved tabs | latency until active tab is interactive, peak RSS | should remain close to one-tab launch until inactive tabs are selected |
| Restore 100 saved tabs | same as above | validates lazy restoration and session bookkeeping |
| 20 inactive loaded tabs | idle CPU and RSS after 60 seconds | no continuous CPU use; bounded growth |
| Split view | RSS and CPU while two pages are visible | extra page cost is explicit and limited to the active split |

For a manual session fixture, write `session.json` under a throwaway
`XDG_DATA_HOME` with the required normal tabs, launch Sable, and verify that only
the chosen tab has an initialized WebKit view initially.

## Commands

Build exactly the code being measured:

```bash
cargo build --release
```

Launch from an isolated data directory so existing history and tabs do not affect the
result:

```bash
XDG_DATA_HOME="$(mktemp -d)" ./target/release/sable-browser
```

Use the system monitor or `ps` to record RSS and CPU of the Sable process and its
WebKit content processes. Keep the temporary XDG directory only when it is a session
fixture; otherwise remove it after the run.

## Limits

This protocol is intentionally not a claim that the measurements have already been
performed. GTK/WebKitGTK performance depends on the target compositor, WebKit build,
GPU stack, pages, and hardware. Results from a headless CI compile runner are not a
substitute for a CachyOS + Hyprland measurement.
