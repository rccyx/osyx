import QtQuick
import design
import "../tokens"

Column {
    id: root

    required property string title
    required property string body
    required property bool urgent
    required property bool measured
    required property int progress
    required property real unit

    Label {
        width: parent.width
        height: Sizes.titleLine * root.unit
        verticalAlignment: Text.AlignVCenter
        text: root.title
        textFormat: Text.PlainText
        elide: Text.ElideRight
        maximumLineCount: 1
        color: root.urgent ? Colors.danger : Colors.foreground
        font.pixelSize: Sizes.title * root.unit
        font.weight: Weight.title
        font.letterSpacing: -0.02 * root.unit
    }

    Item {
        width: parent.width
        height: Sizes.bodyTop * root.unit
        visible: words.visible
    }

    Label {
        id: words
        width: parent.width
        visible: root.body !== ""
        text: root.body
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        elide: Text.ElideRight
        maximumLineCount: 2
        lineHeight: Sizes.bodyLine * root.unit
        lineHeightMode: Text.FixedHeight
        color: Colors.mix(Colors.muted, Colors.foreground, 0.18)
        font.pixelSize: Sizes.body * root.unit
    }

    Item {
        width: parent.width
        height: (Sizes.barTop + Sizes.bar) * root.unit
        visible: root.measured

        Rectangle {
            id: track
            anchors.bottom: parent.bottom
            width: parent.width
            height: Sizes.bar * root.unit
            radius: height / 2
            color: Colors.alpha(Colors.foreground, 0.16)
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: track.width * root.progress / 100
            height: track.height
            radius: height / 2
            color: root.urgent ? Colors.danger : Colors.accent

            Behavior on width {
                NumberAnimation {
                    duration: Motion.transition
                    easing.type: Curve.out
                }
            }
        }
    }
}
