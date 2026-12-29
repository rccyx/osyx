import QtQuick
import design
import "../components"
import "../tokens"

Press {
    id: root

    required property string text
    property bool confirming: false

    width: 210
    height: 56

    Rectangle {
        anchors.fill: parent
        radius: 16
        color: Colors.accent
        opacity: 0.08 + 0.12 * Math.max(root.warmth, root.confirming ? 1 : 0)
    }
    Sweep {
        anchors.fill: parent
        visible: root.confirming
        color: Colors.accent
        radius: 16
    }
    Label {
        anchors.centerIn: parent
        text: root.confirming ? "Confirm?" : root.text
        color: Colors.mix(Colors.foreground, Colors.accent, root.confirming ? 1 : root.warmth)
        font.pixelSize: Sizes.button
        font.weight: Font.DemiBold
    }
}
