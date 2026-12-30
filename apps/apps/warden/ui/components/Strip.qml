import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var backend
    readonly property bool choosing: backend.choices.length > 0
    readonly property real answers: choosing ? choices.width : Sizes.fieldWidth

    function listen(): void {
        if (choosing)
            choices.start();
        else
            field.forceActiveFocus();
    }

    width: field.x + (backend.typing || choosing ? answers : -Sizes.fieldGap)
    height: Sizes.height
    transform: Translate {
        id: sway
    }

    onChoosingChanged: listen()

    Behavior on width {
        NumberAnimation {
            duration: Motion.long
            easing.type: Curve.enter
        }
    }

    SequentialAnimation {
        id: shake
        objectName: "shake"

        NumberAnimation {
            target: sway
            property: "x"
            to: -9
            duration: Timing.shakeStep
        }
        NumberAnimation {
            target: sway
            property: "x"
            to: 9
            duration: Timing.shakeStep
        }
        NumberAnimation {
            target: sway
            property: "x"
            to: -5
            duration: Timing.shakeStep
        }
        NumberAnimation {
            target: sway
            property: "x"
            to: 0
            duration: Timing.shakeStep
        }
    }

    Connections {
        target: root.backend

        function onRefused() {
            shake.restart();
        }
    }

    Mark {
        id: mark
        anchors.verticalCenter: parent.verticalCenter
        backend: root.backend
    }

    Column {
        id: words
        x: mark.width + Metrics.inset
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(Sizes.textWidth, Math.ceil(Math.max(title.implicitWidth, reason.wanted)))
        spacing: Metrics.hair

        Label {
            id: title
            objectName: "title"
            width: parent.width
            text: root.backend.title
            textFormat: Text.PlainText
            elide: Text.ElideMiddle
            color: Colors.foreground
            font.pixelSize: Typography.title
            font.weight: Font.DemiBold
            font.letterSpacing: Typography.titleTracking
        }

        Reason {
            id: reason
            objectName: "reason"
            width: parent.width
            full: root.backend.reason
            color: root.backend.missed ? Colors.danger : Colors.muted
        }
    }

    PasswordField {
        id: field
        objectName: "password"
        x: words.x + words.width + Sizes.fieldGap
        anchors.verticalCenter: parent.verticalCenter
        width: Sizes.fieldWidth
        height: Metrics.tall
        backend: root.backend
    }

    Choices {
        id: choices
        x: field.x
        anchors.verticalCenter: parent.verticalCenter
        backend: root.backend
    }
}
