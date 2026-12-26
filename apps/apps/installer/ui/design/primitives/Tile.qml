import QtQuick
import "../tokens"

Glass {
    id: root

    signal clicked
    readonly property bool hovered: hover.hovered
    property bool enabledTile: true

    activeFocusOnTab: true
    interaction: (hovered || activeFocus) && enabledTile ? 1 : 0
    opacity: enabledTile ? 1 : 0.45

    Keys.onReturnPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }
    Keys.onEnterPressed: event => {
        if (!event.isAutoRepeat)
            root.clicked();
    }

    Behavior on interaction {
        NumberAnimation {
            duration: Motion.transition
            easing.type: Easing.OutCubic
        }
    }

    HoverHandler {
        id: hover
        cursorShape: root.enabledTile ? Qt.PointingHandCursor : Qt.ArrowCursor
        onPointChanged: {
            root.lightX = point.position.x / Math.max(1, root.width);
            root.lightY = point.position.y / Math.max(1, root.height);
        }
    }

    TapHandler {
        gesturePolicy: TapHandler.DragThreshold
        onTapped: {
            if (root.enabledTile)
                root.clicked();
        }
    }
}
