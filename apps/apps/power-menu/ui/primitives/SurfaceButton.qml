import QtQuick
import design
import ".."

Rectangle {
    id: root

    required property string label
    property string icon: ""
    property bool selected: false
    property bool compact: false
    property bool locked: false
    property color baseColor: Style.colors.transparent

    signal activated

    implicitWidth: contents.implicitWidth + (compact ? 20 : 30)
    implicitHeight: compact ? Style.spacing.presetHeight : Style.spacing.chipHeight
    width: implicitWidth
    height: implicitHeight
    radius: compact ? 6 : Style.spacing.chipRadius
    opacity: !locked || selected ? 1 : 0.48
    color: selected || pointer.containsMouse || activeFocus ? Style.colors.selectedGlass : baseColor
    border.width: 1
    border.color: activeFocus && !selected ? Style.colors.accent : selected ? Style.colors.selectedBorder : Style.colors.panelBorder

    Accessible.role: Accessible.Button
    Accessible.name: label
    Accessible.onPressAction: if (enabled && !locked)
        activated()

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

    Row {
        id: contents
        anchors.centerIn: parent
        spacing: Style.spacing.xs

        Icon {
            visible: root.icon !== ""
            anchors.verticalCenter: parent.verticalCenter
            width: Style.spacing.miniIcon
            height: width
            name: root.icon
            color: root.selected || pointer.containsMouse || root.activeFocus ? Style.colors.accent : Style.colors.textSoft

            Behavior on color {
                ColorAnimation {
                    duration: Motion.pointer
                }
            }
        }

        TextLabel {
            anchors.verticalCenter: parent.verticalCenter
            text: root.label
            font.pixelSize: root.compact ? Style.typography.small : Style.typography.chip
            font.weight: Style.typography.weightMedium
            color: root.selected || pointer.containsMouse || root.activeFocus ? Style.colors.accent : Style.colors.textSoft
        }
    }

    MouseArea {
        id: pointer
        anchors.fill: parent
        hoverEnabled: !root.locked
        cursorShape: root.locked ? Qt.ArrowCursor : Qt.PointingHandCursor
        onClicked: if (!root.locked)
            root.activated()
    }

    Keys.onReturnPressed: if (!root.locked)
        root.activated()
    Keys.onEnterPressed: if (!root.locked)
        root.activated()
    Keys.onSpacePressed: if (!root.locked)
        root.activated()
    activeFocusOnTab: enabled && !locked
}
