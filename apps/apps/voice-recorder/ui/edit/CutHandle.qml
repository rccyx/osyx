import QtQuick
import design
import voice
import "../components"
import "../tokens"

Item {
    id: root

    required property real seconds
    property real shift: 0
    property bool picked: false
    readonly property bool dragging: drag.active
    signal grabbed
    signal dragged(real x)

    width: 28
    visible: x > -20 && x < parent.width - 8

    Ease {
        id: warm
        to: drag.active || hover.hovered || root.picked ? 1 : 0
        speed: 18
    }

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        width: 3
        height: parent.height
        radius: 1.5
        color: Colors.foreground
    }
    Rectangle {
        x: (root.width - width) / 2
        y: (root.height - height) / 2
        width: 12 + 2 * warm.value
        height: 44 + 8 * warm.value
        radius: width / 2
        color: Colors.foreground

        Rectangle {
            anchors.centerIn: parent
            width: 2
            height: 16
            radius: 1
            color: Colors.alpha(Colors.background, 0.7)
        }
    }
    Label {
        x: parent.width / 2 - width / 2 + root.shift
        anchors.top: parent.bottom
        anchors.topMargin: 10
        text: Time.tenths(root.seconds)
        color: Colors.muted
        opacity: 0.8
        font.pixelSize: Sizes.note
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.SizeHorCursor
    }
    DragHandler {
        id: drag
        target: null
        dragThreshold: 0
        yAxis.enabled: false
        onActiveChanged: if (active)
            root.grabbed()
        onCentroidChanged: if (active)
            root.dragged(root.mapToItem(root.parent, centroid.position).x)
    }
}
