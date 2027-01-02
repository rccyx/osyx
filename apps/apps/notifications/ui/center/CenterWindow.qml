import QtQuick
import QtQuick.Window
import design
import "../tokens"

Window {
    id: root

    required property var history
    required property url picture

    property bool ready: false
    property bool settled: false
    readonly property real unit: Sizes.unit(Qt.size(Screen.width, Screen.height))

    title: "notifications-center"
    flags: Qt.FramelessWindowHint
    color: "transparent"
    visible: false
    width: Screen.width
    height: Screen.height

    onVisibleChanged: if (!visible)
        history.close()

    Connections {
        target: root.history

        function onOpenChanged() {
            root.ready = false;
            root.settled = false;
            entrance.stop();
            if (root.history.open)
                leaving.stop();
            else
                leaving.start();
        }

        function onFilledChanged() {
            if (!root.history.filled)
                return;
            panel.opacity = 0;
            veil.opacity = 0;
            panel.x = root.width - panel.width + Sizes.headerTravel * root.unit;
            root.ready = true;
            root.visible = true;
            saved.forceActiveFocus();
            root.requestUpdate();
        }
    }

    Connections {
        target: root
        enabled: root.ready

        function onFrameSwapped() {
            root.ready = false;
            entrance.start();
        }
    }

    Rectangle {
        id: veil
        anchors.right: parent.right
        width: Sizes.veil * root.unit
        height: parent.height
        rotation: 180
        gradient: Veil {
            orientation: Gradient.Horizontal
        }
    }

    MouseArea {
        anchors.fill: parent
        onClicked: root.history.close()
    }

    ParallelAnimation {
        id: entrance
        onFinished: root.settled = true

        NumberAnimation {
            target: panel
            property: "x"
            to: root.width - panel.width
            duration: Motion.open
            easing.type: Curve.enter
        }
        NumberAnimation {
            targets: [panel, veil]
            property: "opacity"
            to: 1
            duration: Motion.open
            easing.type: Curve.enter
        }
    }

    ParallelAnimation {
        id: leaving
        onFinished: {
            root.visible = false;
            root.history.forget();
        }

        NumberAnimation {
            target: panel
            property: "x"
            to: root.width - panel.width + Sizes.centerTravel * root.unit
            duration: Motion.close
            easing.type: Curve.leave
        }
        NumberAnimation {
            targets: [panel, veil]
            property: "opacity"
            to: 0
            duration: Motion.close
            easing.type: Curve.leave
        }
    }

    Item {
        id: panel
        objectName: "panel"
        width: Sizes.centerWidth * root.unit
        height: parent.height

        MouseArea {
            anchors.fill: parent
        }

        Header {
            id: header
            x: Sizes.inset * root.unit
            y: Sizes.centerTop * root.unit
            width: parent.width - 2 * x
            unit: root.unit
        }

        History {
            id: saved
            objectName: "history"
            anchors.top: header.bottom
            anchors.bottom: parent.bottom
            width: parent.width
            focus: true
            history: root.history
            picture: root.picture
            unit: root.unit
            still: !root.settled
            section.delegate: Day {
                width: saved.width
                unit: root.unit
                wait: saved.wait
                reach: saved.height
                onLanded: seen += saved.rise(y)
                still: saved.still
            }
            Keys.onEscapePressed: root.history.close()

            layer.enabled: GraphicsInfo.api !== GraphicsInfo.Software
            layer.effect: Fade {
                start: Sizes.fadeTop * root.unit
                end: Sizes.fadeBottom * root.unit
                rest: Sizes.fadeRest * root.unit
            }
        }

        Label {
            objectName: "empty"
            x: (parent.width - width) / 2
            y: 0.44 * parent.height
            text: "Nothing new"
            color: Colors.muted
            opacity: root.history.filled && saved.count === 0 ? 1 : 0
            font.pixelSize: Sizes.empty * root.unit

            Behavior on opacity {
                enabled: root.settled
                SequentialAnimation {
                    PauseAnimation {
                        duration: Motion.long
                    }
                    NumberAnimation {
                        duration: Motion.long
                    }
                }
            }
        }
    }
}
