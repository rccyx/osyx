import QtQuick
import design
import "../tokens"

Rectangle {
    id: root

    required property string text
    signal clicked

    width: label.implicitWidth + 2 * Sizes.choiceInset
    height: Sizes.choiceHeight
    radius: Metrics.control
    color: Colors.alpha(Colors.accent, activeFocus ? 0.14 : 0)
    border.width: 1
    border.color: activeFocus ? Colors.accent : Colors.alpha(Colors.foreground, 0.22)

    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        textFormat: Text.PlainText
        color: root.activeFocus ? Colors.foreground : Colors.muted
        font.pixelSize: Sizes.choiceText
        font.weight: Font.DemiBold
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        onTapped: root.clicked()
    }
}
