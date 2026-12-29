import QtQuick
import design

Item {
    id: root

    property real warmth: 0
    property real line: 1.6
    property color color: Colors.muted

    Rectangle {
        x: 2
        y: 2
        width: root.width - 4
        height: root.height - 4
        radius: width / 2
        antialiasing: true
        color: "transparent"
        border.width: root.line
        border.color: Colors.alpha(root.color, 0.35 + 0.3 * root.warmth)
        scale: 1 + 0.045 * root.warmth
    }
}
