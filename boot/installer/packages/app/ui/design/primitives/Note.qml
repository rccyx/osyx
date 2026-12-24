import QtQuick
import "../tokens"

Text {
    property bool warning: false

    width: parent ? parent.width : implicitWidth
    wrapMode: Text.WordWrap
    color: warning ? Colors.danger : Colors.alpha(Colors.muted, 0.85)
    font.family: Typography.text
    font.pixelSize: Typography.note
    lineHeight: 1.35
}
