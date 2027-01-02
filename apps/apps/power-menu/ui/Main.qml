import QtQuick
import QtQuick.Window
import design
import "menu"
import "tokens"

Window {
    id: root

    required property var backend
    required property var theme
    property bool opened: false
    property bool closing: false

    title: "power-menu"
    flags: Qt.FramelessWindowHint
    color: "transparent"
    visible: false
    width: Sizes.screenWidth
    height: Sizes.screenHeight

    onOpenedChanged: entrance.start()

    Binding {
        target: Colors
        property: "palette"
        value: root.theme.colors
    }

    Connections {
        target: root
        enabled: !root.opened

        function onFrameSwapped() {
            root.opened = true;
        }
    }

    Connections {
        target: root.backend

        function onCloseRequested() {
            root.closing = true;
            entrance.stop();
            leaving.start();
        }
    }

    Rectangle {
        id: dim
        anchors.fill: parent
        opacity: 0
        color: Colors.alpha(Colors.background, Sizes.dim)
    }

    Menu {
        id: menu
        readonly property real fit: Math.min(1, root.width / Sizes.screenWidth, root.height / Sizes.screenHeight)
        property real near: Sizes.near

        objectName: "menu"
        anchors.centerIn: parent
        backend: root.backend
        opened: root.opened
        enabled: !root.closing
        focus: true
        opacity: 0
        scale: fit * near
    }

    ParallelAnimation {
        id: entrance
        objectName: "entrance"

        NumberAnimation {
            target: dim
            property: "opacity"
            to: 1
            duration: Motion.open
            easing.type: Curve.enter
        }
        NumberAnimation {
            target: menu
            property: "opacity"
            to: 1
            duration: Motion.open
            easing.type: Curve.out
        }
        NumberAnimation {
            target: menu
            property: "near"
            to: 1
            duration: Motion.open
            easing.type: Curve.back
        }
    }

    ParallelAnimation {
        id: leaving
        onFinished: root.close()

        NumberAnimation {
            targets: [dim, menu]
            property: "opacity"
            to: 0
            duration: Motion.close
            easing.type: Curve.leave
        }
        NumberAnimation {
            target: menu
            property: "near"
            to: Sizes.near
            duration: Motion.close
            easing.type: Curve.leave
        }
    }
}
