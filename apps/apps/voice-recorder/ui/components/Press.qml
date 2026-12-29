import QtQuick

Item {
    id: root

    property bool focused: false
    signal clicked
    readonly property bool hovered: hover.hovered
    readonly property real warmth: ease.value

    Ease {
        id: ease
        to: root.hovered || root.focused ? 1 : 0
        speed: 18
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.clicked()
    }
}
