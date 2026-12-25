import QtQuick
import "../tokens"

GlassSurface {
    id: root

    signal activated
    property real pointerX: Effects.pointerX
    property real pointerY: Effects.pointerY

    lightX: pointerX
    lightY: pointerY
    interaction: tap.pressed ? 1 : hover.hovered ? Effects.hoverStrength : 0

    function updateLight(): void {
        if (!hover.hovered)
            return;
        pointerX = Math.max(0, Math.min(1, hover.point.position.x / Math.max(1, width)));
        pointerY = Math.max(0, Math.min(1, hover.point.position.y / Math.max(1, height)));
    }

    Behavior on lightX {
        NumberAnimation {
            duration: Motion.pointer
            easing.type: Easing.OutCubic
        }
    }
    Behavior on lightY {
        NumberAnimation {
            duration: Motion.pointer
            easing.type: Easing.OutCubic
        }
    }
    Behavior on interaction {
        NumberAnimation {
            duration: Motion.transition
            easing.type: Easing.OutCubic
        }
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
        onPointChanged: root.updateLight()
        onHoveredChanged: root.updateLight()
    }

    TapHandler {
        id: tap
        gesturePolicy: TapHandler.DragThreshold
        onTapped: root.activated()
    }
}
