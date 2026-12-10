import subprocess
import sys
import unittest
from typing import cast

from builders.command import matches, query


class CommandTests(unittest.TestCase):
    def test_query_preserves_stderr_from_a_failed_command(self) -> None:
        command = (
            sys.executable,
            "-c",
            "import sys; sys.stderr.write('compiler input missing'); sys.exit(1)",
        )
        with self.assertRaises(subprocess.CalledProcessError) as caught:
            query(command)
        self.assertEqual(
            cast(object, caught.exception.stderr), "compiler input missing"
        )

    def test_probe_returns_false_for_a_negative_answer(self) -> None:
        self.assertFalse(matches((sys.executable, "-c", "raise SystemExit(1)")))

    def test_probe_propagates_an_invalid_invocation(self) -> None:
        with self.assertRaises(subprocess.CalledProcessError):
            matches((sys.executable, "-c", "raise SystemExit(2)"))
