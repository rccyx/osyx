import os
import shutil
import subprocess
import sys
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1]
SHIPPED = SOURCE / "themes"
EXAMPLES = SOURCE.parent / ".config/osyx/theming/flavors"
HOOKS = SOURCE.parent / ".config/osyx/theming/hooks"
TOOLS = ("env", "mkdir", "sed", "sh", "sleep")


class Desktop:
    def __init__(self, home: Path) -> None:
        self.home = home
        self.shipped = self.home / "flavors/themes"
        self.personal = self.home / ".config/osyx/theming/flavors"
        self.hooks = self.home / ".config/osyx/theming/hooks"
        self._bin = self.home / "bin"
        self._log = self.home / "calls.log"
        for folder in (self.shipped, self.personal, self.hooks, self._bin):
            folder.mkdir(parents=True)
        shutil.copy(SOURCE / "generate.py", self.home / "flavors")
        for name in ("generator", "templates"):
            shutil.copytree(SOURCE / name, self.home / "flavors" / name)
        for tool in TOOLS:
            (self._bin / tool).symlink_to(shutil.which(tool) or tool)

    def flavor(self, folder: Path, **colors: str) -> Path:
        folder.mkdir()
        section = ""
        lines: list[str] = []
        for line in (SHIPPED / "cinnabar/desktop.toml").read_text().splitlines():
            if line.startswith("["):
                section = line.strip("[]")
            name = f"{section}__{line.partition(' = ')[0]}"
            if name in colors:
                line = f'{line.partition(" = ")[0]} = "{colors[name]}"'
            lines.append(line)
        (folder / "desktop.toml").write_text("\n".join(lines) + "\n")
        return folder

    def command(self, name: str, body: str = "") -> None:
        script(self._bin / name, f'echo "{name} $*" >> "{self._log}"\n{body}')

    def calls(self) -> list[str]:
        return self._log.read_text().splitlines() if self._log.exists() else []

    def run(self, *arguments: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "-B", str(self.home / "flavors/generate.py"), *arguments],
            env={
                "HOME": str(self.home),
                "PATH": str(self._bin),
                "LANG": os.environ.get("LANG", "C.UTF-8"),
            },
            capture_output=True,
            text=True,
            check=False,
        )

    def read(self, path: str) -> str:
        return (self.home / path).read_text()

    def active(self) -> str:
        return self.read("flavors/theme-names.toml").strip()


def script(path: Path, body: str) -> None:
    path.write_text(f"#!/bin/sh\n{body}\n")
    path.chmod(0o755)
