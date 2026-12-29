import QtQuick

Item {
    id: root

    required property var editor

    function taken(x: real): bool {
        return false;
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }

    PointHandler {
        property bool holding: false
        acceptedButtons: Qt.LeftButton
        target: null
        onActiveChanged: {
            holding = active && !root.taken(point.position.x);
            if (holding)
                root.editor.drag_cursor(point.position.x / root.width);
            else
                root.editor.drop_cursor();
        }
        onPointChanged: if (holding)
            root.editor.drag_cursor(point.position.x / root.width)
    }
}
