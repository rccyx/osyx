import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property real unit

    implicitHeight: heading.implicitHeight + Sizes.headingGap * unit

    Row {
        id: heading
        anchors.left: parent.left
        anchors.leftMargin: 0.4 * root.unit

        Label {
            text: "Notifications"
            color: Colors.foreground
            font.pixelSize: Sizes.heading * root.unit
            font.weight: Weight.heading
            font.letterSpacing: -0.05 * root.unit
        }
        Label {
            text: "."
            color: Colors.accent
            font.pixelSize: Sizes.heading * root.unit
            font.weight: Weight.heading
        }
    }
}
