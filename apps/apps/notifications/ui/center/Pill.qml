import QtQuick
import design
import "../tokens"

Rectangle {
    id: root

    required property string text
    required property real unit
    signal clicked

    implicitWidth: label.implicitWidth + 2 * Sizes.foldSide * unit
    implicitHeight: label.implicitHeight + 2 * Sizes.foldTop * unit
    radius: height / 2
    color: Colors.alpha(Colors.foreground, 0.06)
    border.color: mouse.hovered ? Colors.accent : Colors.alpha(Colors.foreground, 0.20)

    Behavior on border.color {
        ColorAnimation {
            duration: Motion.transition
        }
    }

    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        color: mouse.hovered ? Colors.accent : Colors.foreground
        font.pixelSize: Sizes.fold * root.unit
        font.weight: Weight.title

        Behavior on color {
            ColorAnimation {
                duration: Motion.transition
            }
        }
    }

    HoverHandler {
        id: mouse
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.clicked()
    }
}
