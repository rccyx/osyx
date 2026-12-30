import QtQuick
import QtQuick.Window
import design
import "components"
import "tokens"

Window {
    id: root

    required property var backend
    required property var theme
    property bool opened: false
    property bool closing: false
    readonly property rect touchable: Qt.rect(0, Sizes.top, width, Sizes.height)

    readonly property Window veil: Window {
        objectName: "veil"
        title: "warden-veil"
        transientParent: null
        flags: Qt.FramelessWindowHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
        color: Colors.alpha(Colors.background, 0.22)
        visible: false
        width: Screen.width
        height: Screen.height

        Shade {
            width: parent.width
        }
    }

    title: "warden"
    flags: Qt.FramelessWindowHint
    color: "transparent"
    visible: false
    width: Sizes.markSize + Sizes.markGap + Sizes.textWidth + Sizes.fieldGap + strip.answers + 2 * Sizes.shake
    height: Sizes.top + Sizes.height

    Binding {
        target: Colors
        property: "palette"
        value: root.theme.colors
    }

    onOpenedChanged: {
        if (!closing)
            entrance.start();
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
            if (root.closing)
                return;
            root.closing = true;
            root.veil.visible = false;
            entrance.stop();
            leaving.start();
        }
    }

    ParallelAnimation {
        id: entrance
        objectName: "entrance"

        NumberAnimation {
            target: strip
            property: "y"
            to: Sizes.top
            duration: Timing.move
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Timing.curve
        }
        NumberAnimation {
            target: strip
            property: "opacity"
            to: 1
            duration: Timing.fade
        }
    }

    ParallelAnimation {
        id: leaving
        objectName: "leaving"
        onFinished: root.close()

        NumberAnimation {
            target: strip
            property: "y"
            to: Sizes.top - Sizes.drop
            duration: Timing.fade
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Timing.leave
        }
        NumberAnimation {
            target: strip
            property: "opacity"
            to: 0
            duration: Timing.fade
        }
    }

    Strip {
        id: strip
        objectName: "strip"
        anchors.horizontalCenter: parent.horizontalCenter
        y: Sizes.top - Sizes.drop
        opacity: 0
        backend: root.backend
    }

    Component.onCompleted: strip.listen()
}
