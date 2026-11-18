#!/usr/bin/env python3
"""Apply the Sable browser-chrome overlay to a pinned Gecko checkout.

The overlay deliberately touches only packaging/branding, one final chrome
stylesheet, one browser document link, and Firefox's default preferences.
Keeping the patch surface this small makes Firefox security rebases reviewable.

This tool is idempotent. `--check` makes no changes and proves the expected
Firefox anchors and the installed overlay are present.
"""

from __future__ import annotations

import argparse
import binascii
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OVERLAY = ROOT / "overlay"
LOCK_FILE = ROOT / "config" / "gecko.lock"
MARKER_START = "<!-- SABLE_OVERLAY:BEGIN -->"
MARKER_END = "<!-- SABLE_OVERLAY:END -->"
PREF_MARKER_START = "// SABLE_OVERLAY:BEGIN"
PREF_MARKER_END = "// SABLE_OVERLAY:END"


class OverlayError(RuntimeError):
    """The checked Firefox revision does not have the expected source shape."""


def parse_lock() -> dict[str, str]:
    values: dict[str, str] = {}
    for raw in LOCK_FILE.read_text(encoding="utf-8").splitlines():
        raw = raw.strip()
        if not raw or raw.startswith("#"):
            continue
        key, value = raw.split("=", 1)
        values[key] = value
    required = {"repository", "revision", "app_display_name", "app_remoting_name", "app_id"}
    missing = required - values.keys()
    if missing:
        raise OverlayError(f"{LOCK_FILE} is missing: {', '.join(sorted(missing))}")
    return values


def read(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8")
    except FileNotFoundError as error:
        raise OverlayError(f"Expected Firefox file does not exist: {path}") from error


def write(path: Path, contents: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(contents, encoding="utf-8")


def require_gecko_root(gecko: Path) -> None:
    expected = [
        gecko / "browser" / "base" / "content" / "browser.xhtml",
        gecko / "browser" / "base" / "jar.mn",
        gecko / "browser" / "themes" / "shared" / "jar.inc.mn",
        gecko / "browser" / "app" / "profile" / "firefox.js",
        gecko / "browser" / "branding" / "unofficial",
    ]
    absent = [str(path) for path in expected if not path.exists()]
    if absent:
        raise OverlayError("Not a compatible Firefox source checkout:\n  " + "\n  ".join(absent))


def git_revision(gecko: Path) -> str | None:
    try:
        return subprocess.check_output(
            ["git", "-C", str(gecko), "rev-parse", "HEAD"],
            text=True,
            stderr=subprocess.DEVNULL,
        ).strip()
    except (OSError, subprocess.CalledProcessError):
        return None


def replace_once(contents: str, anchor: str, addition: str, label: str) -> str:
    if addition in contents:
        return contents
    count = contents.count(anchor)
    if count != 1:
        raise OverlayError(f"Expected exactly one {label} anchor, found {count}")
    return contents.replace(anchor, anchor + addition, 1)


def insert_before_once(contents: str, anchor: str, addition: str, label: str) -> str:
    if addition in contents:
        return contents
    count = contents.count(anchor)
    if count != 1:
        raise OverlayError(f"Expected exactly one {label} anchor, found {count}")
    return contents.replace(anchor, addition + anchor, 1)


def upsert_block(contents: str, start: str, end: str, body: str) -> str:
    block = f"\n{start}\n{body.rstrip()}\n{end}\n"
    if start in contents or end in contents:
        if start not in contents or end not in contents:
            raise OverlayError("A Sable marker is incomplete; resolve it before applying again")
        before, remainder = contents.split(start, 1)
        _, after = remainder.split(end, 1)
        return before.rstrip() + "\n" + block + after.lstrip("\n")
    return contents.rstrip() + "\n" + block


def png_dimensions(path: Path) -> tuple[int, int]:
    signature = b"\x89PNG\r\n\x1a\n"
    raw = path.read_bytes()
    if raw[:8] != signature or raw[12:16] != b"IHDR":
        raise OverlayError(f"Expected PNG asset while branding: {path}")
    return struct.unpack(">II", raw[16:24])


def png_chunk(kind: bytes, body: bytes) -> bytes:
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", binascii.crc32(kind + body) & 0xFFFFFFFF)


def write_sable_png(path: Path, width: int, height: int) -> None:
    """Generate a compact original monochrome icon without image dependencies."""
    pixels = bytearray()
    radius = max(2, round(min(width, height) * 0.235))
    inset = max(1, round(min(width, height) * 0.17))
    stroke = max(1, round(min(width, height) * 0.10))
    for y in range(height):
        pixels.append(0)  # PNG filter: none
        for x in range(width):
            # Rounded dark field.
            dx = max(inset - x, 0, x - (width - inset - 1))
            dy = max(inset - y, 0, y - (height - inset - 1))
            inside = dx * dx + dy * dy <= radius * radius
            r, g, b, a = (0x17, 0x17, 0x17, 255) if inside else (0, 0, 0, 0)

            # A simple pale S-shaped stroke; intentionally not Firefox or Search artwork.
            cx, cy = width / 2, height / 2
            scale = max(1.0, min(width, height) / 64)
            upper = ((x - (cx + 2 * scale)) / (18 * scale)) ** 2 + ((y - (cy - 11 * scale)) / (8 * scale)) ** 2
            lower = ((x - (cx - 2 * scale)) / (18 * scale)) ** 2 + ((y - (cy + 11 * scale)) / (8 * scale)) ** 2
            bridge = abs(y - cy) <= stroke and abs(x - cx) <= 13 * scale
            if inside and (0.62 <= upper <= 1.05 or 0.62 <= lower <= 1.05 or bridge):
                r, g, b, a = (0xf6, 0xf6, 0xf6, 255)
            pixels.extend((r, g, b, a))
    raw = b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
    raw += png_chunk(b"IDAT", zlib.compress(bytes(pixels), 9)) + png_chunk(b"IEND", b"")
    path.write_bytes(raw)


def install_branding(gecko: Path, values: dict[str, str], check: bool) -> None:
    source = gecko / "browser" / "branding" / "unofficial"
    destination = gecko / "browser" / "branding" / "sable"
    configure = destination / "configure.sh"
    brand_ftl = destination / "locales" / "en-US" / "brand.ftl"
    overlay_configure = OVERLAY / "browser" / "branding" / "sable" / "configure.sh"
    overlay_ftl = OVERLAY / "browser" / "branding" / "sable" / "locales" / "en-US" / "brand.ftl"

    if check:
        problems: list[str] = []
        if not destination.exists():
            problems.append("Sable branding directory is absent")
        if not configure.exists() or configure.read_text(encoding="utf-8") != overlay_configure.read_text(encoding="utf-8"):
            problems.append("Sable configure.sh does not match the overlay")
        if not brand_ftl.exists() or brand_ftl.read_text(encoding="utf-8") != overlay_ftl.read_text(encoding="utf-8"):
            problems.append("Sable brand.ftl does not match the overlay")
        if problems:
            raise OverlayError("; ".join(problems))
        return

    shutil.copytree(source, destination, dirs_exist_ok=True)
    shutil.copy2(overlay_configure, configure)
    shutil.copy2(overlay_ftl, brand_ftl)
    configure.chmod(0o755)

    # Linux builds use the default*.png application assets. Replace every PNG
    # copied from the unofficial branding directory so packaged Linux artwork is
    # original and does not carry Firefox/Nightly visual marks.
    for image in destination.rglob("*.png"):
        width, height = png_dimensions(image)
        write_sable_png(image, width, height)


def expected_files(gecko: Path) -> dict[Path, str]:
    return {
        gecko / "browser" / "themes" / "shared" / "sable.css": (OVERLAY / "browser" / "themes" / "shared" / "sable.css").read_text(encoding="utf-8"),
    }


def check_overlay(gecko: Path, values: dict[str, str]) -> None:
    for path, wanted in expected_files(gecko).items():
        if not path.exists() or path.read_text(encoding="utf-8") != wanted:
            raise OverlayError(f"Overlay file is missing or stale: {path}")

    jar = read(gecko / "browser" / "themes" / "shared" / "jar.inc.mn")
    if "skin/classic/browser/sable.css" not in jar:
        raise OverlayError("Sable skin is not registered in browser/themes/shared/jar.inc.mn")

    document = read(gecko / "browser" / "base" / "content" / "browser.xhtml")
    if MARKER_START not in document or "chrome://browser/skin/sable.css" not in document:
        raise OverlayError("browser.xhtml does not load the final Sable chrome stylesheet")

    prefs = read(gecko / "browser" / "app" / "profile" / "firefox.js")
    if PREF_MARKER_START not in prefs or 'pref("sidebar.verticalTabs", true);' not in prefs:
        raise OverlayError("Firefox defaults do not include Sable preferences")

    install_branding(gecko, values, check=True)


def apply_overlay(gecko: Path, values: dict[str, str]) -> None:
    css_source = OVERLAY / "browser" / "themes" / "shared" / "sable.css"
    css_destination = gecko / "browser" / "themes" / "shared" / "sable.css"
    shutil.copy2(css_source, css_destination)

    jar_path = gecko / "browser" / "themes" / "shared" / "jar.inc.mn"
    jar = read(jar_path)
    anchor = next((line + "\n" for line in jar.splitlines() if "skin/classic/browser/browser-shared.css" in line), None)
    if anchor is None:
        raise OverlayError("Could not find browser-shared.css in shared jar manifest")
    addition = "  skin/classic/browser/sable.css                               (../shared/sable.css)\n"
    write(jar_path, replace_once(jar, anchor, addition, "shared jar manifest"))

    browser_document = gecko / "browser" / "base" / "content" / "browser.xhtml"
    document = read(browser_document)
    link = (
        f"  {MARKER_START}\n"
        "  <link rel=\"stylesheet\" href=\"chrome://browser/skin/sable.css\" />\n"
        f"  {MARKER_END}\n"
    )
    document = insert_before_once(
        document,
        '  <link rel="localization" href="branding/brand.ftl"/>\n',
        link,
        "browser document",
    )
    write(browser_document, document)

    prefs_path = gecko / "browser" / "app" / "profile" / "firefox.js"
    prefs = read(prefs_path)
    overlay_prefs = (OVERLAY / "browser" / "app" / "profile" / "sable.js").read_text(encoding="utf-8")
    write(prefs_path, upsert_block(prefs, PREF_MARKER_START, PREF_MARKER_END, overlay_prefs))

    install_branding(gecko, values, check=False)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gecko", type=Path, required=True, help="Firefox source checkout")
    parser.add_argument("--check", action="store_true", help="validate instead of changing files")
    parser.add_argument("--allow-unpinned", action="store_true", help="allow a source revision other than config/gecko.lock")
    args = parser.parse_args()

    gecko = args.gecko.resolve()
    values = parse_lock()
    try:
        require_gecko_root(gecko)
        revision = git_revision(gecko)
        if revision and revision != values["revision"] and not args.allow_unpinned:
            raise OverlayError(
                f"Gecko is at {revision}, but config/gecko.lock pins {values['revision']}. "
                "Update the lock and revalidate, or pass --allow-unpinned for an exploratory port."
            )
        if args.check:
            check_overlay(gecko, values)
            print(f"Sable overlay is complete and current in {gecko}")
        else:
            apply_overlay(gecko, values)
            check_overlay(gecko, values)
            print(f"Applied Sable overlay to {gecko}")
    except OverlayError as error:
        print(f"overlay error: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
