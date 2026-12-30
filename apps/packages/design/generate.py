import re
import tomllib
from pathlib import Path

type Token = str | int | float
type Section = dict[str, Token]

HERE = Path(__file__).resolve().parent
OUTPUT = HERE / "generated"
UNITS = {"typography": "px", "metrics": "px", "motion": "ms"}
CURVES = {
    "OutCubic": "cubic-bezier(0.215, 0.61, 0.355, 1)",
    "OutQuart": "cubic-bezier(0.25, 1, 0.5, 1)",
    "OutBack": "cubic-bezier(0.34, 1.56, 0.64, 1)",
    "InCubic": "cubic-bezier(0.55, 0.055, 0.675, 0.19)",
    "InOutSine": "cubic-bezier(0.445, 0.05, 0.55, 0.95)",
}


def main() -> None:
    sections: dict[str, Section] = tomllib.loads((HERE / "tokens.toml").read_text())
    OUTPUT.mkdir(exist_ok=True)
    for section, tokens in sections.items():
        _write(f"{section.capitalize()}.qml", _qml(section, tokens))
    _write("tokens.css", _css(sections))
    _write("effects.glsl", _glsl(sections["effects"]))


def _qml(section: str, tokens: Section) -> str:
    lines = [
        f"    readonly property {_qml_value(section, name, value)}\n"
        for name, value in tokens.items()
    ]
    return f"pragma Singleton\nimport QtQuick\n\nQtObject {{\n{''.join(lines)}}}\n"


def _qml_value(section: str, name: str, value: Token) -> str:
    if section == "curve":
        return f"int {name}: Easing.{value}"
    if isinstance(value, str):
        return f'string {name}: "{value}"'
    kind = "int" if section in ("motion", "weight") else "real"
    return f"{kind} {name}: {value}"


def _css(sections: dict[str, Section]) -> str:
    lines = [
        f"  --{section}-{_dashed(name)}: {_css_value(section, value)};\n"
        for section, tokens in sections.items()
        for name, value in tokens.items()
    ]
    return f":root {{\n{''.join(lines)}}}\n"


def _css_value(section: str, value: Token) -> str:
    if section == "curve":
        return CURVES[str(value)]
    if isinstance(value, str):
        return f'"{value}"'
    return f"{value}{UNITS.get(section, '')}"


def _glsl(tokens: Section) -> str:
    return "".join(
        f"const float {_dashed(name).replace('-', '_').upper()} = {float(value)};\n"
        for name, value in tokens.items()
    )


def _dashed(name: str) -> str:
    return re.sub(r"(?=[A-Z])", "-", name).lower()


def _write(name: str, content: str) -> None:
    path = OUTPUT / name
    if not path.exists() or path.read_text() != content:
        path.write_text(content)


if __name__ == "__main__":
    main()
