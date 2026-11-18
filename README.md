# Sable Browser — Firefox UI fork for Linux

Sable is a **Wayland-first Firefox fork overlay** for CachyOS and Hyprland. It keeps Firefox/Gecko as the browser engine and replaces its browser chrome with a deliberately quiet, side-tab-first interface modeled on the layout, spacing, and visual system of [Search](https://github.com/driceroland/Search).

It is not a theme extension and it does not use Electron. The overlay is applied to a pinned Firefox source checkout at build time, so the final browser has the chrome stylesheet and defaults compiled into the application.

> **Status: foundation / visual-chrome implementation.** The Firefox engine is not vendored in this repository. `scripts/bootstrap_firefox.sh` obtains the pinned upstream source and `scripts/apply_overlay.py` applies the maintained, small patch surface. The current implementation establishes the exact Search-derived design tokens, side/top-tab layouts, page-card treatment, omnibox, panels, menus, private state, focus states, and reduced-motion rules. Pixel parity still requires screenshot comparison on a real Hyprland desktop for every state and screen scale; see [`docs/VISUAL_PARITY.md`](docs/VISUAL_PARITY.md).

## Why a Firefox fork

Firefox gives Sable a maintained browser engine, site isolation, private browsing, downloads, PDF handling, DevTools, WebAuthn, add-ons, native Wayland support, and a large security-update stream. Rebuilding those as a small WebKit or Electron application would either cut important features or recreate a browser engine project.

The project changes Firefox's **browser chrome**, not Gecko's security or networking internals. That makes regular rebases and security updates achievable.

## Design goals

- Search-inspired UI with a 232 px tab rail by default, a 52 px top strip option, 8 px page card gap, and 10 px page radius.
- No telemetry or recommendation clutter enabled by default.
- Firefox's native vertical tabs and process model rather than a fragile extension-based tab implementation.
- First-class Wayland/Hyprland behavior, system dark mode, fractional scaling, keyboard navigation, and accessible focus indicators.
- Native Arch/CachyOS package distribution. Security updates come from rebuilt Firefox source packages, not an in-app updater.

## Repository layout

```text
assets/                 Sable application artwork (not Search or Firefox artwork)
config/                 pinned Gecko source and distribution identity
overlay/                files copied into Gecko by the overlay tool
  browser/themes/...    compiled browser-chrome stylesheet
  browser/app/...       default privacy and layout preferences
  browser/branding/...  provisional Sable branding
scripts/                reproducible checkout, apply, validate, and build tools
packaging/arch/         Arch/CachyOS package definition
docs/                   architecture and visual-parity contract
tests/                  overlay integrity tests; no Firefox build required
```

## Try the visual design now — no build, no venv

The fastest way to evaluate the browser chrome on Omarchy is an isolated **stock Firefox preview**. It copies Sable's chrome stylesheet into a throw-away Firefox profile under `~/.local/share/sable-preview/`; it never reads or changes a normal Firefox profile.

```bash
./scripts/try_sable.sh
```

Close that Firefox window when done. Repeat the command after any CSS change. Remove the preview and all of its browsing data with:

```bash
./scripts/try_sable.sh reset
```

This is a visual preview, not a Sable-branded Firefox build: Firefox continues to supply its own binary and feature implementation. It is the recommended first step for checking the side rail, page card, omnibox, light/dark palette, menus, and Hyprland scaling.

## Build the Firefox fork on CachyOS

A Firefox build is large. Expect tens of gigabytes of free storage, a current Rust/clang toolchain, and the dependencies from Arch's `firefox` package recipe. Build in a native Linux environment rather than in a constrained container.

```bash
# 1. Fetch exactly the revision in config/gecko.lock and apply this overlay.
./scripts/bootstrap_firefox.sh

# 2. Create the isolated Python 3.12 interpreter Mach needs. This uses an
#    already-installed python3.12 if available; uv is only a fallback.
./scripts/setup_mach_python.sh

# 3. Install Firefox's native build dependencies. Do this only after Pacman's
#    mirrors are healthy; the explicit choice avoids Mach's interactive picker.
.venv-mach/bin/python .work/gecko/mach bootstrap --application-choice browser

# 4. Verify the patch anchors before spending time on a build.
python3 scripts/apply_overlay.py --gecko .work/gecko --check

# 5. Build and package a local developer artifact.
./scripts/build_firefox.sh .work/gecko
```

`bootstrap_firefox.sh` intentionally does **not** invoke Firefox's interactive dependency bootstrapper and does not install packages. `setup_mach_python.sh` creates a Python 3.12 venv solely for Mach; it does not replace or downgrade Omarchy's system Python. If Pacman reports a mirror 404, repair or refresh the mirror configuration before running Mach's package bootstrap.

For an Arch package, review and run from `packaging/arch/`:

```bash
makepkg -si
```

The package recipe is intentionally a maintainer starting point, not a claim that a local Firefox build is reproducible across every CachyOS snapshot without reviewing current Firefox build dependencies.

## Update policy

`config/gecko.lock` pins the Firefox revision whose files the overlay was verified against. To update:

1. Change the revision deliberately.
2. Bootstrap a fresh source tree.
3. Run `python3 scripts/apply_overlay.py --gecko … --check`.
4. Reconcile any failed patch anchor with the new Firefox chrome structure.
5. Run `python3 tests/test_overlay.py`, build, and execute the visual regression checklist.
6. Publish only after browser security and visual tests pass.

Do not leave a fork on an old Firefox revision merely to preserve styling. Browser security updates are part of the product.

## Branding and licenses

- Firefox source is subject to the Mozilla Public License 2.0. Files that the overlay injects into Firefox chrome are licensed under MPL-2.0; see [`LICENSE`](LICENSE).
- Sable is a **provisional development name**. Perform trademark clearance and replace it before public distribution if necessary.
- The Search repository is MIT licensed, but its README reserves the `Search` name and icon for Office Commun. This project does not ship either of those marks or icons.
- A Firefox derivative must not use Firefox/Mozilla trademarks or official Firefox branding. The overlay creates separate development branding and an application identifier.

## What is intentionally not changed

This is not a Gecko rewrite. Firefox continues to own the web engine, sandboxing, extension API implementation, password storage implementation, and security updates. Sable focuses on the browser surface, defaults, performance policy, and Linux desktop integration.
