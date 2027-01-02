import QtQuick
import design

Rectangle {
    id: root

    required property string text
    property bool chosen: false
    property bool filled: false
    property real side: Metrics.inset
    property real rise: Metrics.tight
    readonly property bool lit: chosen || filled

    signal clicked

    implicitWidth: label.implicitWidth + 2 * side
    implicitHeight: label.implicitHeight + 2 * rise
    radius: height / 2
    color: Colors.alpha(Colors.foreground, !lit ? 0 : filled && hover.hovered ? Opacity.tint * 1.4 : Opacity.tint)
    scale: tap.pressed ? Physics.pressed : 1

    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: clicked()

    Behavior on color {
        ColorAnimation {
            duration: Motion.color
        }
    }
    Behavior on scale {
        NumberAnimation {
            duration: Motion.pointer
        }
    }

    Label {
        id: label
        anchors.centerIn: parent
        text: root.text
        color: root.lit || hover.hovered ? Colors.foreground : Colors.alpha(Colors.foreground, Opacity.soft)
        font.pixelSize: Typography.pill
        font.weight: Weight.row

        Behavior on color {
            ColorAnimation {
                duration: Motion.color
            }
        }
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        id: tap
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.clicked()
    }
}
