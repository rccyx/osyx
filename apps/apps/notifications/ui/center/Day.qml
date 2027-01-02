import QtQuick
import design
import "../card"
import "../tokens"

Follower {
    id: root

    required property string section
    required property real unit

    mark: section
    springy: true

    height: Sizes.dayHeight * unit

    Label {
        id: label
        x: (Sizes.inset + 0.4) * root.unit
        y: Sizes.dayTop * root.unit
        text: root.section
        color: Colors.muted
        font.pixelSize: Sizes.day * root.unit
        font.weight: Weight.title
    }
}
