import errno
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from generator.reload import reload_desktop


class ReloadTests(unittest.TestCase):
    def test_denied_kitty_signal_preserves_the_permission_error(self) -> None:
        denied = PermissionError(errno.EPERM, os.strerror(errno.EPERM))
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            pgrep = home / "pgrep"
            pgrep.write_text("#!/bin/sh\nprintf '7319\\n'\n")
            pgrep.chmod(0o700)
            environment = {"PATH": str(home), "_OSYX_THYX_DIR": str(home)}
            with (
                patch.dict(os.environ, environment),
                patch("os.kill", side_effect=denied),
                self.assertRaises(PermissionError) as caught,
            ):
                reload_desktop("cinnabar", home)

        self.assertIs(caught.exception.__cause__, denied)
