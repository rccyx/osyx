import subprocess
import sys
import unittest
from pathlib import Path


class CliTests(unittest.TestCase):
    def test_missing_workstation_account_reports_the_cause(self) -> None:
        main = Path(__file__).resolve().parents[1] / "src/main.py"
        completed = subprocess.run(
            [sys.executable, main, "plan", "--user", "osyx-missing-smoke-account"],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 2)
        self.assertIn("create the workstation user first", completed.stderr)
        self.assertIn("caused by:", completed.stderr)
