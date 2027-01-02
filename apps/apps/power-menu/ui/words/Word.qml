import QtQuick
import design
import "../tokens"

Display {
    id: root

    required property string action
    required property bool chosen
    required property bool asking
    required property bool locked
    required property bool gliding
    required property int confirmTime

    signal pressed

    width: Sizes.wordWidth
    height: Sizes.wordHeight
    verticalAlignment: Text.AlignVCenter
    color: tap.pressed ? Colors.accent : chosen ? Colors.foreground : Colors.alpha(Colors.foreground, Opacity.faint)
    opacity: locked && !chosen ? Sizes.otherWords : 1
    enabled: !locked
    font.pixelSize: Sizes.word
    font.letterSpacing: Sizes.wordTracking
    font.weight: Weight.row

    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: pressed()

    onAskingChanged: {
        if (asking)
            drain.restart();
        else
            drain.stop();
    }

    Behavior on color {
        enabled: root.gliding
        ColorAnimation {
            duration: Motion.color
        }
    }
    Behavior on opacity {
        NumberAnimation {
            duration: Motion.transition
        }
    }

    Rectangle {
        id: line
        property real rest: 1

        objectName: "drain"
        x: Sizes.drainInset
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Sizes.drain
        width: (parent.width - 2 * Sizes.drainInset) * rest
        height: Sizes.drain
        radius: height / 2
        visible: root.asking
        color: Colors.accent

        NumberAnimation {
            id: drain
            target: line
            property: "rest"
            from: 1
            to: 0
            duration: root.confirmTime
        }
    }

    Label {
        anchors.left: parent.right
        anchors.leftMargin: Sizes.againGap
        y: Sizes.againTop
        height: Sizes.wordHeight
        verticalAlignment: Text.AlignVCenter
        text: "Press again"
        color: Colors.accent
        opacity: root.asking ? 1 : 0
        font.pixelSize: Sizes.again
        font.weight: Weight.row

        Behavior on opacity {
            NumberAnimation {
                duration: Motion.color
            }
        }
    }

    HoverHandler {
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        id: tap
        gesturePolicy: TapHandler.ReleaseWithinBounds
        onTapped: root.pressed()
    }
}
