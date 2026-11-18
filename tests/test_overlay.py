#!/usr/bin/env python3
"""No-network integrity tests for the Firefox overlay materializer."""

from __future__ import annotations

import importlib.util
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("apply_overlay", ROOT / "scripts" / "apply_overlay.py")
assert SPEC and SPEC.loader
apply_overlay = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(apply_overlay)


class OverlayTests(unittest.TestCase):
    def make_gecko_fixture(self, root: Path) -> Path:
        gecko = root / "gecko"
        (gecko / "browser/base/content").mkdir(parents=True)
        (gecko / "browser/themes/shared").mkdir(parents=True)
        (gecko / "browser/app/profile").mkdir(parents=True)
        (gecko / "browser/branding/unofficial/locales/en-US").mkdir(parents=True)

        (gecko / "browser/base/content/browser.xhtml").write_text(
            '<html>\n  <link rel="localization" href="branding/brand.ftl"/>\n</html>\n', encoding="utf-8"
        )
        (gecko / "browser/base/jar.mn").write_text("browser.jar:\n", encoding="utf-8")
        (gecko / "browser/themes/shared/jar.inc.mn").write_text(
            '  skin/classic/browser/browser-shared.css                      (../shared/browser-shared.css)\n',
            encoding="utf-8",
        )
        (gecko / "browser/app/profile/firefox.js").write_text("pref(\"fixture\", true);\n", encoding="utf-8")
        return gecko

    def test_apply_is_idempotent_and_checkable(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            gecko = self.make_gecko_fixture(Path(temporary))
            values = apply_overlay.parse_lock()
            apply_overlay.apply_overlay(gecko, values)
            apply_overlay.check_overlay(gecko, values)
            apply_overlay.apply_overlay(gecko, values)
            apply_overlay.check_overlay(gecko, values)

            document = (gecko / "browser/base/content/browser.xhtml").read_text(encoding="utf-8")
            self.assertEqual(document.count(apply_overlay.MARKER_START), 1)
            self.assertIn("chrome://browser/skin/sable.css", document)

            jar = (gecko / "browser/themes/shared/jar.inc.mn").read_text(encoding="utf-8")
            self.assertEqual(jar.count("skin/classic/browser/sable.css"), 1)

            prefs = (gecko / "browser/app/profile/firefox.js").read_text(encoding="utf-8")
            self.assertEqual(prefs.count(apply_overlay.PREF_MARKER_START), 1)
            self.assertIn('pref("sidebar.verticalTabs", true);', prefs)

    def test_visual_contract_tokens_are_present(self) -> None:
        css = (ROOT / "overlay/browser/themes/shared/sable.css").read_text(encoding="utf-8")
        for token in [
            "--sable-sidebar: 232px",
            "--sable-card-gap: 8px",
            "--sable-card-radius: 10px",
            "--sable-field: 560px",
            "@media -moz-pref(\"sidebar.verticalTabs\")",
            "prefers-reduced-motion",
        ]:
            with self.subTest(token=token):
                self.assertIn(token, css)

    def test_no_search_or_firefox_artwork_is_packaged(self) -> None:
        asset = (ROOT / "assets/sable.svg").read_text(encoding="utf-8").lower()
        self.assertNotIn("firefox", asset)
        self.assertNotIn("office commun", asset)

    def test_build_uses_an_isolated_python_312_for_mach(self) -> None:
        build = (ROOT / "scripts/build_firefox.sh").read_text(encoding="utf-8")
        setup = (ROOT / "scripts/setup_mach_python.sh").read_text(encoding="utf-8")
        self.assertIn('mach_python="${MACH_PYTHON:-$root/.venv-mach/bin/python}"', build)
        self.assertIn('"$mach_python" ./mach build', build)
        self.assertIn("command -v python3.12", setup)
        self.assertIn("python3.12 -m venv", setup)
        self.assertIn("uv python install 3.12", setup)
        self.assertIn("uv venv --python 3.12", setup)

    def test_preview_uses_only_an_isolated_firefox_profile(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            profile = Path(temporary) / "preview-profile"
            environment = os.environ | {
                "SABLE_PREVIEW_PROFILE": str(profile),
                "FIREFOX_BIN": "/bin/true",
            }
            launcher = ROOT / "scripts" / "try_sable.sh"

            installed = subprocess.run(
                [launcher, "install"], env=environment, text=True, capture_output=True, check=False
            )
            self.assertEqual(installed.returncode, 0, installed.stderr)
            self.assertTrue((profile / ".sable-preview-profile").is_file())
            self.assertTrue((profile / "chrome" / "sable.css").is_file())
            self.assertIn("@import url(\"sable.css\")", (profile / "chrome" / "userChrome.css").read_text())
            self.assertIn(
                'user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);',
                (profile / "user.js").read_text(),
            )

            launched = subprocess.run(
                [launcher, "run", "https://example.com"], env=environment, text=True, capture_output=True, check=False
            )
            self.assertEqual(launched.returncode, 0, launched.stderr)
            self.assertIn("isolated Sable preview profile", launched.stdout)

            removed = subprocess.run(
                [launcher, "reset"], env=environment, text=True, capture_output=True, check=False
            )
            self.assertEqual(removed.returncode, 0, removed.stderr)
            self.assertFalse(profile.exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
