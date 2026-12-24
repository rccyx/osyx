pragma Singleton
import QtQuick
import "themes.js" as Themes
import "../../theme/name.js" as Picked

QtObject {
    readonly property var picked: Themes.themes[Picked.name]
    readonly property color background: picked.background
    readonly property color surface: picked.surface
    readonly property color foreground: picked.foreground
    readonly property color muted: picked.muted
    readonly property color accent: picked.accent
    readonly property color border: picked.border
    readonly property color confirm: picked.confirm
    readonly property color danger: picked.danger
    readonly property color ink: picked.ink

    function mix(a: color, b: color, t: real): color {
        return Qt.rgba(a.r * (1 - t) + b.r * t, a.g * (1 - t) + b.g * t, a.b * (1 - t) + b.b * t, 1);
    }

    function alpha(c: color, opacity: real): color {
        return Qt.rgba(c.r, c.g, c.b, opacity);
    }
}
