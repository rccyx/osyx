import QtQuick
import design
import Qt5Compat.GraphicalEffects
import ".."

Item {
    id: root

    required property url source
    property color tint: Style.colors.accent

    implicitWidth: Style.spacing.miniIcon
    implicitHeight: implicitWidth

    Image {
        id: image
        anchors.fill: parent
        source: root.source
        sourceSize.width: Math.ceil(width * 2)
        sourceSize.height: Math.ceil(height * 2)
        fillMode: Image.PreserveAspectFit
        smooth: true
        antialiasing: true
        visible: false
    }

    ColorOverlay {
        anchors.fill: image
        source: image
        color: root.tint

        Behavior on color {
            ColorAnimation {
                duration: Motion.pointer
            }
        }
    }
}
