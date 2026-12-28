import QtQuick
import ".."

Rectangle {
    radius: Style.spacing.panelRadius
    color: Style.colors.panelGlass
    border.width: 1
    border.color: Style.colors.dropdownBorder

    MouseArea {
        anchors.fill: parent
    }
}
