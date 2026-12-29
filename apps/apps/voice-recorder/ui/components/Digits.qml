pragma ComponentBehavior: Bound

import QtQuick
import design
import voice
import "../tokens"

Row {
    id: root

    required property real seconds
    readonly property string text: Time.digits(seconds)

    Repeater {
        model: root.text.length

        Label {
            required property int index
            readonly property string mark: root.text.charAt(index)
            readonly property bool narrow: mark === ":" || mark === "."
            width: Sizes.digits * (narrow ? 0.3 : 0.62)
            horizontalAlignment: Text.AlignHCenter
            text: mark
            color: Colors.foreground
            font.pixelSize: Sizes.digits
            font.weight: Font.Light
        }
    }
}
