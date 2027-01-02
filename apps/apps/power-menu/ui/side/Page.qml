import QtQuick
import design

Item {
    id: root

    required property bool shown
    required property bool fading

    anchors.fill: parent
    enabled: shown
    opacity: shown ? 1 : 0
    visible: opacity > 0

    Behavior on opacity {
        enabled: root.fading
        NumberAnimation {
            duration: root.shown ? Motion.entrance : Motion.color
            easing.type: Curve.out
        }
    }
}
