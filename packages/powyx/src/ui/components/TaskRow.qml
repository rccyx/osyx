import QtQuick
import QtQuick.Layouts
import ".."
import "../primitives"

Item {
    id: root

    required property string command
    required property string elapsed
    required property bool selected
    property bool last: false

    signal activated

    height: Style.spacing.taskRow
    Accessible.role: Accessible.CheckBox
    Accessible.name: command
    Accessible.checked: selected
    Accessible.onPressAction: if (enabled)
        activated()

    Rectangle {
        anchors.fill: parent
        anchors.topMargin: 3
        anchors.bottomMargin: 3
        radius: 9
        color: pointer.containsMouse && root.enabled ? Style.colors.surfaceHover : Style.colors.transparent
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        spacing: 10

        Rectangle {
            Layout.preferredWidth: 18
            Layout.preferredHeight: 18
            radius: 5
            color: root.selected ? Style.colors.taskCheck : Style.colors.transparent
            border.color: root.selected ? Style.colors.taskCheck : Style.colors.taskCheckBorder
            Image {
                anchors.centerIn: parent
                visible: root.selected
                source: "../../icons/check.svg"
                width: 12
                height: 12
                sourceSize.width: 24
                sourceSize.height: 24
                smooth: true
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 4
            TextLabel {
                Layout.fillWidth: true
                text: root.command
                elide: Text.ElideRight
                font.pixelSize: Style.typography.body
                color: root.selected ? Style.colors.accent : Style.colors.taskText
            }

            TextLabel {
                text: root.elapsed
                font.pixelSize: Style.typography.caption
                color: Style.colors.taskElapsed
            }
        }

        Row {
            spacing: 5
            Rectangle {
                width: 5
                height: 5
                radius: width / 2
                anchors.verticalCenter: parent.verticalCenter
                color: Style.colors.taskGreen

                Rectangle {
                    anchors.centerIn: parent
                    width: 11
                    height: 11
                    radius: width / 2
                    color: Style.colors.taskGreen
                    opacity: 0.12
                    z: -1
                }
            }
            TextLabel {
                text: "Running"
                font.pixelSize: 9
                color: Style.colors.taskGreen
            }
        }
    }

    Rectangle {
        anchors.bottom: parent.bottom
        width: parent.width
        height: 1
        visible: !root.last
        color: Style.colors.taskDivider
    }

    MouseArea {
        id: pointer
        anchors.fill: parent
        hoverEnabled: true
        cursorShape: Qt.PointingHandCursor
        onClicked: root.activated()
    }

    activeFocusOnTab: enabled
    Keys.onSpacePressed: root.activated()
    Keys.onReturnPressed: root.activated()
}
