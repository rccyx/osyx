import QtQuick
import design
import Qt5Compat.GraphicalEffects
import ".."

Entrance {
    id: actionBtn

    required property string action
    required property string label
    required property real size
    required property color confirmColor

    property bool hovered: !blocked && mouseArea.containsMouse && !mouseArea.pressed
    property bool pressed: !blocked && mouseArea.pressed
    required property bool confirming
    required property bool armed
    required property bool blocked
    readonly property bool emphasized: hovered || armed || activeFocus

    signal actionFired(string action)

    function press(event: var): void {
        if (!event.isAutoRepeat && !blocked)
            actionFired(action);
    }

    activeFocusOnTab: !blocked
    Accessible.role: Accessible.Button
    Accessible.name: label
    Accessible.onPressAction: if (!blocked)
        actionFired(action)
    Keys.onReturnPressed: event => press(event)
    Keys.onEnterPressed: event => press(event)
    Keys.onSpacePressed: event => press(event)

    readonly property real cornerRadius: size * 0.23

    width: size
    height: size + Style.spacing.xxl

    RectangularGlow {
        id: ambientGlow
        anchors.fill: btnRect
        glowRadius: actionBtn.cornerRadius
        spread: 0.2
        color: actionBtn.confirming ? actionBtn.confirmColor : Style.colors.accent
        opacity: actionBtn.emphasized ? 0.18 : 0
        cornerRadius: btnRect.radius + glowRadius

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Easing.OutQuart
            }
        }
    }

    Rectangle {
        id: btnRect
        anchors.fill: parent
        anchors.bottomMargin: actionBtn.height - actionBtn.size
        radius: actionBtn.cornerRadius

        color: actionBtn.pressed ? Style.colors.surfacePressed : actionBtn.emphasized ? Style.colors.surfaceHover : Style.colors.transparent
        border.width: actionBtn.emphasized ? 2 : 1
        border.color: actionBtn.confirming ? actionBtn.confirmColor : actionBtn.emphasized ? Style.colors.accent : Style.colors.borderGlass

        scale: actionBtn.pressed ? 0.96 : actionBtn.emphasized ? 1.04 : 1

        Behavior on color {
            ColorAnimation {
                duration: Motion.pointer
            }
        }
        Behavior on border.color {
            ColorAnimation {
                duration: Motion.pointer
            }
        }
        Behavior on border.width {
            NumberAnimation {
                duration: Motion.pointer
            }
        }
        Behavior on scale {
            NumberAnimation {
                duration: Motion.transition
                easing.type: Easing.OutBack
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: 1
            radius: parent.radius - 1
            color: Style.colors.transparent
            border.width: 1
            border.color: actionBtn.emphasized ? Style.colors.innerBorderHover : Style.colors.innerBorder
            opacity: actionBtn.emphasized ? 1 : 0.5
        }

        Item {
            id: iconContainer
            anchors.centerIn: parent
            width: parent.width * 0.42
            height: parent.height * 0.42

            Image {
                id: icon
                anchors.fill: parent
                source: "qrc:/icons/" + actionBtn.action + ".svg"
                sourceSize.width: Math.ceil(width * 2)
                sourceSize.height: Math.ceil(height * 2)
                fillMode: Image.PreserveAspectFit
                smooth: true
                antialiasing: true
                visible: false
            }

            ColorOverlay {
                anchors.fill: icon
                source: icon
                color: actionBtn.confirming ? actionBtn.confirmColor : actionBtn.emphasized ? Style.colors.accent : Style.colors.iconMuted
                Behavior on color {
                    ColorAnimation {
                        duration: Motion.pointer
                    }
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: -6
            radius: parent.radius + 6
            color: Style.colors.transparent
            border.width: actionBtn.confirming ? 2 : 0
            border.color: actionBtn.confirming ? actionBtn.confirmColor : Style.colors.transparent
            opacity: actionBtn.confirming ? 0.6 : 0

            RotationAnimation on rotation {
                from: 0
                to: 360
                duration: 2000
                loops: Animation.Infinite
                running: actionBtn.confirming
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: Motion.transition
                }
            }
        }

        MouseArea {
            id: mouseArea
            anchors.fill: parent
            hoverEnabled: !actionBtn.blocked
            cursorShape: actionBtn.blocked ? Qt.ArrowCursor : Qt.PointingHandCursor
            onClicked: if (!actionBtn.blocked)
                actionBtn.actionFired(actionBtn.action)
        }
    }

    Text {
        id: labelText
        anchors.top: btnRect.bottom
        anchors.topMargin: Style.spacing.m
        anchors.horizontalCenter: btnRect.horizontalCenter
        text: actionBtn.confirming ? "Confirm?" : actionBtn.label

        font {
            family: Typography.text
            pointSize: Style.typography.sizeM * 0.9
            weight: actionBtn.emphasized || actionBtn.confirming ? Style.typography.weightDemiBold : Style.typography.weightMedium
            letterSpacing: Style.typography.letterSpacing * 1.5
        }

        color: actionBtn.confirming ? actionBtn.confirmColor : actionBtn.emphasized ? Style.colors.accent : Style.colors.labelMuted
        opacity: actionBtn.emphasized || actionBtn.confirming ? 1 : 0.7

        Behavior on color {
            ColorAnimation {
                duration: Motion.pointer
            }
        }
        Behavior on opacity {
            NumberAnimation {
                duration: Motion.pointer
            }
        }
    }
}
