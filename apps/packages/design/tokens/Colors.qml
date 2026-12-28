pragma Singleton
import QtQuick

QtObject {
    property var palette: ({})
    readonly property color background: palette.background ?? "transparent"
    readonly property color surface: palette.surface ?? "transparent"
    readonly property color foreground: palette.foreground ?? "transparent"
    readonly property color muted: palette.muted ?? "transparent"
    readonly property color accent: palette.accent ?? "transparent"
    readonly property color border: palette.border ?? "transparent"
    readonly property color danger: palette.danger ?? accent
    readonly property color ink: palette.ink ?? background

    function mix(a: color, b: color, t: real): color {
        return Qt.rgba(a.r * (1 - t) + b.r * t, a.g * (1 - t) + b.g * t, a.b * (1 - t) + b.b * t, 1);
    }

    function alpha(c: color, opacity: real): color {
        return Qt.rgba(c.r, c.g, c.b, opacity);
    }
}
