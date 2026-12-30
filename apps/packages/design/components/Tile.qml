import QtQuick
import design

Glass {
    id: root

    signal clicked
    readonly property bool hovered: hover.hovered
    property bool enabledTile: true
    property real hoverStrength: Effects.hover
    property int followDuration: 0

    activeFocusOnTab: true
    interaction: !enabledTile ? 0 : tap.pressed || activeFocus ? 1 : hovered ? hoverStrength : 0
    opacity: enabledTile ? 1 : Opacity.off

    function follow(): void {
        if (!hover.hovered)
            return;
        lightX = Math.max(0, Math.min(1, hover.point.position.x / Math.max(1, width)));
        lightY = Math.max(0, Math.min(1, hover.point.position.y / Math.max(1, height)));
    }

    Keys.onReturnPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }
    Keys.onEnterPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }

    Behavior on lightX {
        enabled: root.followDuration > 0
        NumberAnimation {
            duration: root.followDuration
            easing.type: Curve.out
        }
    }
    Behavior on lightY {
        enabled: root.followDuration > 0
        NumberAnimation {
            duration: root.followDuration
            easing.type: Curve.out
        }
    }
    Behavior on interaction {
        NumberAnimation {
            duration: Motion.transition
            easing.type: Curve.out
        }
    }

    HoverHandler {
        id: hover
        cursorShape: root.enabledTile ? Qt.PointingHandCursor : Qt.ArrowCursor
        onPointChanged: root.follow()
        onHoveredChanged: root.follow()
    }

    TapHandler {
        id: tap
        gesturePolicy: TapHandler.DragThreshold
        onTapped: {
            if (root.enabledTile)
                root.clicked();
        }
    }
}
