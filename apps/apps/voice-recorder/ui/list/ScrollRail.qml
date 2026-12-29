import QtQuick
import design
import "../components"

Rectangle {
    id: root

    required property ListView list
    readonly property real most: Math.max(1, list.contentHeight - list.height)
    readonly property real shown: list.height / Math.max(1, list.contentHeight)
    readonly property real room: height - thumb.height

    width: 3 + 2 * warm.value
    height: list.height
    radius: width / 2
    color: Colors.alpha(Colors.muted, 0.1)
    opacity: needed.value

    function clamp(value: real, most: real): real {
        return Math.max(0, Math.min(most, value));
    }

    Ease {
        id: needed
        to: root.shown < 1 ? 1 : 0
        speed: 10
    }
    Ease {
        id: warm
        to: drag.active || hover.hovered ? 1 : 0
    }

    Rectangle {
        id: thumb
        y: root.room * root.clamp((root.list.contentY - root.list.originY) / root.most, 1)
        width: parent.width
        height: Math.max(28, root.height * root.shown)
        radius: width / 2
        color: Colors.alpha(Colors.accent, 0.45 + 0.4 * warm.value)
    }

    HoverHandler {
        id: hover
        margin: 10
    }

    DragHandler {
        id: drag
        property real origin: 0
        target: null
        margin: 10
        enabled: root.shown < 1
        onActiveChanged: origin = root.list.contentY - root.list.originY
        onActiveTranslationChanged: {
            const moved = activeTranslation.y / Math.max(1, root.room) * root.most;
            root.list.contentY = root.list.originY + root.clamp(origin + moved, root.most);
        }
    }
}
