import QtQuick
import design
import "../tokens"

Rectangle {
    id: root

    required property string text
    required property string time
    required property bool chosen

    signal pressed

    height: Sizes.row
    radius: Sizes.rowRadius
    color: Colors.alpha(Colors.foreground, chosen ? Opacity.tint : 0)

    Accessible.role: Accessible.RadioButton
    Accessible.name: text
    Accessible.checked: chosen
    Accessible.onPressAction: pressed()

    Label {
        anchors.left: parent.left
        anchors.leftMargin: Sizes.rowSide
        anchors.right: clock.left
        anchors.rightMargin: Sizes.rowSide
        anchors.verticalCenter: parent.verticalCenter
        text: root.text
        elide: Text.ElideRight
        color: root.chosen || hover.hovered ? Colors.foreground : Colors.alpha(Colors.foreground, Opacity.soft)
        font.pixelSize: Sizes.rowText
        font.weight: Weight.row
    }

    Label {
        id: clock
        anchors.right: parent.right
        anchors.rightMargin: Sizes.rowSide
        anchors.verticalCenter: parent.verticalCenter
        text: root.time
        color: Colors.alpha(Colors.foreground, Opacity.faint)
        font.pixelSize: Sizes.rowTime
        font.weight: Weight.row
        font.features: ({
                "tnum": 1
            })
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.pressed()
    }
}
