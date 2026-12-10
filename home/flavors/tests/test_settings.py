import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class SettingsTests(unittest.TestCase):
    def test_invalid_theme_settings_leave_existing_output_intact(self) -> None:
        source = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            flavors = home / "flavors"
            for name in ("generator", "palettes", "templates"):
                shutil.copytree(source / name, flavors / name)
            shutil.copyfile(source / "generate.py", flavors / "generate.py")
            backgrounds = flavors / "backgrounds"
            backgrounds.mkdir()
            (backgrounds / "cinnabar.jpg").touch()
            (flavors / "theme-names.toml").write_text("[apps\n")
            mako = home / ".config/mako/config"
            mako.parent.mkdir(parents=True)
            mako.write_text("existing configuration\n")

            completed = subprocess.run(
                [sys.executable, flavors / "generate.py", "cinnabar"],
                check=False,
                capture_output=True,
                text=True,
            )

            self.assertIn("invalid theme settings", completed.stderr)
            self.assertEqual(mako.read_text(), "existing configuration\n")

    def test_dismissing_the_picker_exits_successfully(self) -> None:
        source = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as temporary:
            picker = Path(temporary) / "themes-pick"
            picker.write_text("#!/bin/sh\nexit 130\n")
            picker.chmod(0o700)

            completed = subprocess.run(
                [sys.executable, source / "generate.py", "apply"],
                env={"PATH": temporary},
                check=False,
                capture_output=True,
                text=True,
            )

        self.assertEqual(completed.returncode, 0)
