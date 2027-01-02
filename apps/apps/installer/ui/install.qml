import QtQuick
import osyx.install 1.0
import design
import "design/primitives"
import "design/tokens"

Column {
    id: root

    property bool reading: false
    property real opened: reading ? 1 : 0

    Behavior on opened {
        NumberAnimation {
            duration: Motion.long
            easing.type: Curve.out
        }
    }

    Connections {
        target: Install
        function onChanged() {
            if (Install.failed && Install.countdown === 0)
                root.reading = true;
        }
    }

    width: 640
    spacing: Spacing.gap

    Rectangle {
        width: parent.width
        height: 4
        radius: 2
        color: Colors.alpha(Colors.foreground, 0.12)

        Rectangle {
            width: parent.width * Install.percent
            height: parent.height
            radius: 2
            color: Install.failed ? Colors.danger : Colors.accent

            Behavior on width {
                NumberAnimation {
                    duration: Motion.long
                    easing.type: Curve.out
                }
            }
        }
    }

    Item {
        width: parent.width
        height: percent.height

        Text {
            anchors.left: parent.left
            anchors.right: percent.left
            anchors.rightMargin: Spacing.gap
            text: Install.section.length > 0 ? Install.section : Install.step
            elide: Text.ElideRight
            color: Colors.foreground
            font.family: Typography.text
            font.pixelSize: Typography.body
        }
        Text {
            id: percent
            anchors.right: parent.right
            text: Math.round(Install.percent * 100) + "%"
            color: Colors.alpha(Colors.muted, 0.8)
            font.family: Typography.text
            font.pixelSize: Typography.body
        }
    }

    Text {
        width: parent.width
        visible: !Install.failed && (Install.offline || Install.countdown > 0)
        text: Install.offline ? qsTr("Waiting for the internet. It carries on by itself.") : qsTr("That didn't work. Trying again in %1 seconds.").arg(Install.countdown)
        color: Colors.danger
        font.family: Typography.text
        font.pixelSize: Sizes.log
    }

    Timer {
        interval: 500
        repeat: true
        triggeredOnStart: true
        running: root.reading
        onTriggered: {
            if (pane.list.count > 0 && !pane.list.atYEnd)
                return;
            pane.model = Install.log;
            pane.list.positionViewAtEnd();
        }
    }

    Column {
        width: parent.width

        Item {
            width: parent.width
            height: root.opened * (pane.height + Spacing.gap)
            visible: root.opened > 0
            clip: true

            Pane {
                id: pane
                width: parent.width
                height: 260
                opacity: root.opened
                delegate: Text {
                    required property string modelData
                    width: ListView.view.width
                    text: modelData
                    textFormat: Text.PlainText
                    wrapMode: Text.WrapAnywhere
                    color: Colors.alpha(Colors.foreground, 0.8)
                    font.family: Typography.mono
                    font.pixelSize: Sizes.log
                }
            }
        }

        Text {
            activeFocusOnTab: true
            text: root.reading ? qsTr("Hide log") : qsTr("Show log")
            color: Colors.alpha(Colors.foreground, link.hovered || activeFocus ? 1 : 0.6)
            font.family: Typography.text
            font.pixelSize: Typography.note
            Keys.onReturnPressed: root.reading = !root.reading
            Keys.onEnterPressed: root.reading = !root.reading

            HoverHandler {
                id: link
                cursorShape: Qt.PointingHandCursor
            }
            TapHandler {
                onTapped: root.reading = !root.reading
            }
        }
    }

    Note {
        visible: Install.failed
        warning: true
        text: Install.offline ? qsTr("Still no internet. Hit Try again when you're back online.") : Install.countdown > 0 ? qsTr("An app didn't install. Trying again in %1 seconds, or skip it and add it later.").arg(Install.countdown) : Install.skippable ? qsTr("An app didn't install. OSyx works without it, and you can add it later.") : qsTr("This step failed. Trying again picks up from here, what's done stays done.")
    }

    Row {
        visible: Install.failed
        spacing: Spacing.gap

        Action {
            text: qsTr("Try again")
            primary: true
            onClicked: Install.retry()
        }
        Action {
            text: qsTr("Skip")
            visible: Install.skippable
            onClicked: Install.skip()
        }
        Action {
            text: qsTr("Stop")
            visible: Install.countdown === 0
            onClicked: Install.stop()
        }
    }
}
