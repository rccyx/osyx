import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property string text
    property string detail
    property bool selected: false
    readonly property bool current: ListView.isCurrentItem && ListView.view.activeFocus
    signal clicked

    width: ListView.view ? ListView.view.width : implicitWidth
    height: Spacing.rowHeight

    Tile {
        id: tile
        anchors.fill: parent
        anchors.margins: 2
        activeFocusOnTab: false
        cornerRadius: Spacing.rowRadius
        selected: root.selected
        opacity: root.selected || root.current || hovered ? 1 : 0
        onClicked: root.clicked()

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.transition
            }
        }
    }

    Rectangle {
        visible: root.selected
        width: Spacing.marker
        height: parent.height * 0.5
        radius: width / 2
        anchors.left: parent.left
        anchors.leftMargin: 2
        anchors.verticalCenter: parent.verticalCenter
        color: Colors.accent
    }

    Text {
        anchors.left: parent.left
        anchors.leftMargin: Spacing.inset
        anchors.right: detailText.left
        anchors.rightMargin: Spacing.gap
        anchors.verticalCenter: parent.verticalCenter
        text: root.text
        elide: Text.ElideRight
        color: root.selected ? Colors.foreground : Colors.alpha(Colors.foreground, 0.82)
        font.family: Typography.text
        font.pixelSize: Typography.row
        font.weight: Typography.rowWeight
    }

    Text {
        id: detailText
        anchors.right: parent.right
        anchors.rightMargin: Spacing.inset
        anchors.verticalCenter: parent.verticalCenter
        text: root.detail
        color: Colors.alpha(Colors.muted, 0.7)
        font.family: Typography.text
        font.pixelSize: Typography.detail
    }
}
