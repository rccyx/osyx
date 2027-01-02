import QtQuick
import design
import "../card"
import "../tokens"

Follower {
    id: root

    required property int count
    required property Image stone
    required property real unit
    signal clicked

    pace: Motion.open
    mark: count > 0 ? "more" : ""

    visible: count > 0
    height: visible ? Sizes.moreHeight * unit : 0

    Slab {
        anchors.fill: parent
        popup: true
        stone: root.stone
        unit: root.unit
        onClicked: root.clicked()

        Label {
            anchors.centerIn: parent
            text: root.count + " more"
            color: Colors.muted
            font.pixelSize: Sizes.body * root.unit
            font.weight: Weight.title
        }
    }
}
