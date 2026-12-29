import QtQuick
import QtQuick.Window
import design
import "."
import "components"
import "effects"

Window {
    id: root

    required property var backend
    property bool opened: false

    title: "power-menu"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
    color: "transparent"
    visible: false
    width: 1280
    height: 1080

    onOpenedChanged: {
        entrance.start();
        if (root.backend.deferred.hasPlan)
            modePanel.focusCurrent();
        else
            actionPanel.focusAction(0);
    }

    Connections {
        target: root
        enabled: !root.opened

        function onFrameSwapped() {
            root.opened = true;
        }
    }

    Shortcut {
        sequence: "Escape"
        onActivated: root.backend.cancel()
    }

    Connections {
        target: root.backend

        function onCloseRequested() {
            entrance.stop();
            exitAnimation.start();
        }
    }

    Backdrop {
        id: backdrop
        anchors.fill: parent
        opacity: 0
    }

    Item {
        id: content
        anchors.centerIn: parent
        opacity: 0
        scale: Math.max(0.1, Math.min(1, root.width / 760, root.height / 1080))
        width: root.width / scale
        height: root.height / scale

        ActionPanel {
            id: actionPanel
            objectName: "actionPanel"
            anchors.centerIn: parent
            opened: root.opened
            canHibernate: root.backend.canHibernate
            confirmColor: root.backend.confirmColor
            pendingAction: root.backend.pendingAction
            armedAction: root.backend.deferred.armedAction
            blocked: root.backend.deferred.hasPlan
            onActionSelected: action => root.backend.activate(action)
            onDownPressed: modePanel.focusCurrent()
        }

        ModePanel {
            id: modePanel
            anchors.top: actionPanel.bottom
            anchors.topMargin: Style.spacing.modeGap
            anchors.horizontalCenter: actionPanel.horizontalCenter
            width: actionPanel.width
            deferred: root.backend.deferred
            messageColor: root.backend.confirmColor
            opened: root.opened
            firstOrder: actionPanel.actions.length
            onUpPressed: actionPanel.focusAction(actionPanel.current)
        }
    }

    ParallelAnimation {
        id: entrance
        objectName: "entrance"

        NumberAnimation {
            target: backdrop
            property: "opacity"
            to: 1
            duration: Motion.backdrop
            easing.type: Easing.OutQuart
        }
        NumberAnimation {
            target: content
            property: "opacity"
            to: 1
            duration: Motion.entrance
            easing.type: Easing.OutCubic
        }
        NumberAnimation {
            target: actionPanel
            property: "scale"
            from: 0.94
            to: 1
            duration: Motion.transition * 1.5
            easing.type: Easing.OutBack
        }
    }

    ParallelAnimation {
        id: exitAnimation
        onFinished: root.close()

        NumberAnimation {
            targets: [backdrop, content]
            property: "opacity"
            to: 0
            duration: Motion.exit
            easing.type: Easing.InCubic
        }
        NumberAnimation {
            target: actionPanel
            property: "scale"
            to: 0.94
            duration: Motion.exit
            easing.type: Easing.InCubic
        }
    }
}
