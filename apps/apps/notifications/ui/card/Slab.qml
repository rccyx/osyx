import QtQuick
import design

Item {
    id: root

    required property Image stone
    required property real unit
    property bool popup: false
    property bool urgent: false
    property bool selected: false
    readonly property alias hovered: mouse.hovered
    readonly property bool awake: popup && (fresh.running || mouse.hovered)
    signal clicked

    Timer {
        id: fresh
        interval: Motion.shine
        running: root.popup
    }

    Marble {
        anchors.fill: parent
        stone: root.stone
        unit: root.unit
        lifted: root.popup
        running: root.awake
        alarming: root.awake && root.urgent
        interaction: mouse.hovered || root.selected ? 1 : 0
        light: mouse.hovered ? mouse.point.position : Qt.point(width * Effects.pointerX, height * Effects.pointerY)
        accent: root.urgent ? Colors.danger : Colors.accent
        border: root.urgent ? Colors.danger : Colors.border
        rim: root.urgent ? Colors.danger : Colors.foreground

        Behavior on interaction {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Curve.out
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
