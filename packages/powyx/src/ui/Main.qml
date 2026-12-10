import QtQuick
import QtQuick.Window

import "components"
import "effects"

Window {
    id: root

    required property var backend

    title: "powyx"
    visibility: Window.FullScreen
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
    color: "transparent"

    readonly property int animDuration: Style.animations.normal
    readonly property color confirmColor: root.backend.confirmColor

    Shortcut {
        sequence: "Escape"
        onActivated: root.backend.cancel()
    }

    Connections {
        target: root.backend

        function onCloseRequested() {
            backdrop.fadeOut();
            actionPanel.startExit();
        }
    }

    Backdrop {
        id: backdrop
        anchors.fill: parent
        animDuration: root.animDuration
    }

    Item {
        id: content
        anchors.centerIn: parent
        scale: Math.max(0.1, Math.min(1, root.width / 760, root.height / 1080))
        width: root.width / scale
        height: root.height / scale

        ActionPanel {
            id: actionPanel
            anchors.centerIn: parent
            animDuration: root.animDuration
            confirmColor: root.confirmColor
            pendingAction: root.backend.pendingAction
            armedAction: root.backend.armedAction
            blocked: root.backend.hasPlan
            onActionSelected: action => root.backend.activate(action)
            onExitFinished: root.backend.finish()
        }

        ModePanel {
            anchors.top: actionPanel.bottom
            anchors.topMargin: Style.spacing.modeGap
            anchors.horizontalCenter: actionPanel.horizontalCenter
            width: actionPanel.width
            opacity: actionPanel.opacity
            backend: root.backend
        }
    }

    Component.onCompleted: actionPanel.startEntry()
}
