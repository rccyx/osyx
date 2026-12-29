pragma ComponentBehavior: Bound
import QtQuick
import design

Press {
    id: root

    required property string face
    property color color: Colors.foreground
    readonly property var faces: ["record", "pause", "play"]

    width: 72
    height: 72

    function presence(name: string): real {
        return Math.max(0, 1 - Math.abs(turn.value - faces.indexOf(name)));
    }

    Ease {
        id: turn
        to: root.faces.indexOf(root.face)
    }

    Ring {
        anchors.fill: parent
        warmth: root.warmth
    }

    Rectangle {
        readonly property real presence: root.presence("record")
        x: (root.width - width) / 2
        y: (root.height - height) / 2
        width: 56
        height: 56
        radius: width / 2
        antialiasing: true
        color: root.color
        opacity: presence
        scale: 0.32 + (0.64 + 0.04 * root.warmth) * presence
    }

    Repeater {
        model: ["pause", "play"]

        Icon {
            required property string modelData
            x: (root.width - width) / 2
            y: (root.height - height) / 2
            width: 30
            height: 30
            name: modelData
            color: root.color
            opacity: root.presence(modelData)
            scale: 0.5 + 0.5 * opacity
        }
    }
}
