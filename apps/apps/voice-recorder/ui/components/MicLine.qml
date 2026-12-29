import QtQuick
import design
import "../tokens"

Row {
    id: root

    required property var recorder
    property real size: Sizes.body

    anchors.horizontalCenter: parent.horizontalCenter
    spacing: 8

    Ease {
        id: warning
        to: root.recorder.hears ? 0 : 1
        speed: 10
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: 6.4
        height: width
        radius: width / 2
        color: Colors.mix(Colors.accent, Red.color, warning.value)
    }
    Label {
        text: root.recorder.mic
        textFormat: Text.PlainText
        color: Colors.mix(Colors.muted, Red.color, warning.value)
        font.pixelSize: root.size
        font.weight: Font.Medium
    }
}
