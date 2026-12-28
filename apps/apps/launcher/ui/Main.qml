import QtQuick
import QtQuick.Window
import design
import "components"
import "tokens"

Window {
    id: root

    required property var backend
    title: "launcher"
    flags: Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
    color: "transparent"
    visible: false
    width: 1280
    height: 800

    readonly property real scaleFactor: Math.min(1, width * Spacing.widthFraction / Spacing.contentWidth, height * Spacing.heightFraction / Spacing.contentHeight)

    property bool opened: false
    property bool closing: false

    Binding {
        target: Colors
        property: "palette"
        value: root.backend.theme
    }

    function closePanel(): void {
        if (closing)
            return;
        closing = true;
        entrance.stop();
        exitAnimation.start();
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

    Item {
        id: backdrop
        objectName: "backdrop"
        anchors.fill: parent
        opacity: 0

        Rectangle {
            anchors.fill: parent
            color: Colors.alpha(root.backend.theme.background, Backdrop.opacity)
        }

        AmbientLight {
            anchors.fill: parent
        }

        TapHandler {
            onTapped: eventPoint => {
                const p = content.mapFromItem(backdrop, eventPoint.position);
                if (p.x < 0 || p.x > content.width || p.y < 0 || p.y > content.height)
                    root.backend.cancel();
            }
        }
    }

    ParallelAnimation {
        id: entrance
        objectName: "overlayEntrance"
        NumberAnimation {
            target: backdrop
            property: "opacity"
            from: 0
            to: 1
            duration: Motion.backdrop
            easing.type: Easing.OutQuart
        }
        NumberAnimation {
            target: content
            property: "opacity"
            from: 0
            to: 1
            duration: Motion.entrance
            easing.type: Easing.OutCubic
        }
        NumberAnimation {
            target: grid
            property: "scale"
            from: 0.94
            to: 1
            duration: Motion.transition * 1.5
            easing.type: Easing.OutBack
        }
    }

    ParallelAnimation {
        id: exitAnimation
        objectName: "overlayExit"
        NumberAnimation {
            target: backdrop
            property: "opacity"
            to: 0
            duration: Motion.exit
            easing.type: Easing.InCubic
        }
        NumberAnimation {
            target: content
            property: "opacity"
            to: 0
            duration: Motion.exit
            easing.type: Easing.InCubic
        }
        NumberAnimation {
            target: grid
            property: "scale"
            to: 0.94
            duration: Motion.exit
            easing.type: Easing.InCubic
        }
        onFinished: root.close()
    }

    Connections {
        target: root.backend
        function onCloseRequested() {
            root.closePanel();
        }
    }

    Item {
        id: content
        objectName: "launcherContent"
        anchors.centerIn: parent
        opacity: 0
        enabled: !root.closing
        width: Spacing.contentWidth * root.scaleFactor
        height: Spacing.contentHeight * root.scaleFactor

        Label {
            id: heading
            anchors.left: parent.left
            anchors.top: parent.top
            textFormat: Text.StyledText
            text: "Applications<font color='" + root.backend.theme.accent.toString() + "'>.</font>"
            color: root.backend.theme.foreground
            font.weight: Typography.headingWeight
            font.pixelSize: Sizes.heading * root.scaleFactor
            font.letterSpacing: Sizes.headingTracking * root.scaleFactor
        }

        Label {
            id: subtitle
            anchors.top: heading.bottom
            anchors.topMargin: Spacing.subtitleGap * root.scaleFactor
            anchors.left: parent.left
            text: "WORKSPACE LAUNCHER"
            color: root.backend.theme.muted
            font.pixelSize: Sizes.subtitle * root.scaleFactor
            font.letterSpacing: Sizes.subtitleTracking * root.scaleFactor
        }

        SearchField {
            id: search
            anchors.right: parent.right
            anchors.verticalCenter: heading.verticalCenter
            width: Spacing.searchWidth * root.scaleFactor
            height: Spacing.searchHeight * root.scaleFactor
            scaleFactor: root.scaleFactor
            backend: root.backend
        }

        AppGrid {
            id: grid
            objectName: "appGrid"
            anchors.top: subtitle.bottom
            anchors.topMargin: Spacing.gridTop * root.scaleFactor
            anchors.bottom: footer.top
            anchors.bottomMargin: Spacing.gridBottom * root.scaleFactor
            anchors.left: parent.left
            anchors.right: parent.right
            scaleFactor: root.scaleFactor
            backend: root.backend
            opened: root.opened
        }

        Item {
            id: footer
            anchors.bottom: parent.bottom
            width: parent.width
            height: Spacing.footerHeight * root.scaleFactor

            Label {
                anchors.left: parent.left
                anchors.verticalCenter: parent.verticalCenter
                text: (search.input.text.trim().length === 0 ? root.backend.total + (root.backend.total === 1 ? " APPLICATION" : " APPLICATIONS") : root.backend.count + (root.backend.count === 1 ? " RESULT" : " RESULTS"))
                font.pixelSize: Sizes.footer * root.scaleFactor
                font.letterSpacing: Sizes.footerTracking * root.scaleFactor
                color: root.backend.theme.muted
            }

            PageIndicator {
                anchors.centerIn: parent
                backend: root.backend
                scaleFactor: root.scaleFactor
            }
        }

        Rectangle {
            visible: root.backend.error.length > 0
            anchors.bottom: grid.bottom
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(errorText.implicitWidth + Spacing.errorPaddingX * root.scaleFactor, parent.width)
            height: errorText.implicitHeight + Spacing.errorPaddingY * root.scaleFactor
            radius: Spacing.errorRadius * root.scaleFactor
            color: root.backend.theme.background
            border.color: root.backend.theme.accent
            Label {
                id: errorText
                anchors.centerIn: parent
                width: Math.min(implicitWidth, parent.width - Spacing.errorTextInset * root.scaleFactor)
                wrapMode: Text.Wrap
                text: root.backend.error
                font.pixelSize: Sizes.error * root.scaleFactor
                color: root.backend.theme.foreground
            }
        }

        WheelHandler {
            id: wheel
            target: null
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            onWheel: event => {
                if (!wheelGate.running) {
                    const x = event.angleDelta.x !== 0 ? event.angleDelta.x : event.pixelDelta.x;
                    const y = event.angleDelta.y !== 0 ? event.angleDelta.y : event.pixelDelta.y;
                    const delta = Math.abs(x) > Math.abs(y) ? x : y;
                    if (delta !== 0) {
                        root.backend.step(delta < 0 ? 1 : -1);
                        wheelGate.restart();
                    }
                }
                event.accepted = true;
            }
        }

        Timer {
            id: wheelGate
            interval: Paging.wheelInterval
        }

        Component.onCompleted: search.input.forceActiveFocus()

        Shortcut {
            sequence: "Escape"
            onActivated: root.backend.cancel()
        }

        Connections {
            target: search.input
            function onAccepted() {
                root.backend.activate();
            }
        }
    }
}
