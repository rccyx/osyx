import QtQuick
import design

Rectangle {
    id: root

    required property string text
    signal clicked

    width: label.implicitWidth + 2 * Metrics.inset
    height: Metrics.low
    radius: Metrics.control
    color: Colors.alpha(Colors.accent, activeFocus ? Opacity.tint : 0)
    border.width: 1
    border.color: activeFocus ? Colors.accent : Colors.alpha(Colors.foreground, Opacity.line)

    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        textFormat: Text.PlainText
        color: root.activeFocus ? Colors.foreground : Colors.muted
        font.pixelSize: Typography.body
        font.weight: Weight.title
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        onTapped: root.clicked()
    }
}
