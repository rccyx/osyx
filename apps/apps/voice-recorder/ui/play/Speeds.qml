pragma ComponentBehavior: Bound
import QtQuick
import design
import "../components"
import "../tokens"

Row {
    id: root

    required property var player

    spacing: 2

    Repeater {
        model: root.player.speeds

        Press {
            id: speed
            required property real modelData
            readonly property bool chosen: root.player.speed === modelData
            width: 40
            height: 34
            onClicked: root.player.speed = modelData

            Label {
                anchors.centerIn: parent
                text: speed.modelData + "x"
                color: speed.chosen ? Colors.accent : Colors.muted
                opacity: speed.chosen ? 1 : 0.55 + 0.3 * speed.warmth
                font.pixelSize: Sizes.body
                font.weight: speed.chosen ? Font.DemiBold : Font.Normal
            }
        }
    }
}
