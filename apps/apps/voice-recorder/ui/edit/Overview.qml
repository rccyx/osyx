import QtQuick
import design
import "../components"

Item {
    id: root

    required property var editor
    required property real from
    required property real to
    readonly property real length: editor.view.length

    height: 22
    opacity: shown.value
    visible: opacity > 0.01

    Ease {
        id: shown
        to: root.to - root.from < root.length - 0.01 ? 1 : 0
        speed: 12
    }
    Ease {
        id: warm
        to: drag.active || hover.hovered ? 1 : 0
    }

    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width
        height: 3
        radius: 1.5
        color: Colors.alpha(Colors.muted, 0.13)
    }
    Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        x: root.editor.selection.start / root.length * root.width
        width: (root.editor.selection.end - root.editor.selection.start) / root.length * root.width
        height: 3
        radius: 1.5
        color: Colors.alpha(Colors.accent, 0.35)
    }
    Rectangle {
        y: (root.height - height) / 2
        x: Math.min(root.width - width, root.from / root.length * root.width)
        width: Math.max(18, (root.to - root.from) / root.length * root.width)
        height: 5 + 2 * warm.value
        radius: height / 2
        color: Colors.alpha(Colors.accent, 0.7 + 0.3 * warm.value)
    }

    HoverHandler {
        id: hover
        cursorShape: drag.active ? Qt.ClosedHandCursor : Qt.OpenHandCursor
    }
    TapHandler {
        onTapped: point => root.editor.pan(point.position.x / root.width * root.length - (root.from + root.to) / 2)
    }
    DragHandler {
        id: drag
        property real before: 0
        target: null
        yAxis.enabled: false
        onActiveChanged: before = 0
        onActiveTranslationChanged: {
            root.editor.pan((activeTranslation.x - before) / root.width * root.length);
            before = activeTranslation.x;
        }
    }
}
