import QtQuick
import design

Press {
    id: root

    required property string icon
    property real size: 16
    property color hot: Colors.accent
    property bool ringed: false
    readonly property color tint: Colors.mix(Colors.muted, hot, warmth)

    width: ringed ? 52 : 32
    height: width

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: root.hot
        opacity: 0.13 * root.warmth
        visible: !root.ringed
    }

    Ring {
        anchors.fill: parent
        visible: root.ringed
        line: 0.8
        warmth: root.warmth
        color: root.tint
    }

    Icon {
        x: (parent.width - width) / 2
        y: (parent.height - height) / 2
        width: root.size
        height: root.size
        scale: 1 + 0.08 * root.warmth
        opacity: 0.62 + 0.38 * root.warmth
        name: root.icon
        color: root.tint
    }
}
