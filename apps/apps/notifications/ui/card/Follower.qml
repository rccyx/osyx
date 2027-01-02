import QtQuick
import design

Item {
    id: root

    property string mark
    property int wait: Motion.close
    property bool still: false
    property int pace: Motion.transition
    property bool springy: false
    readonly property alias spring: spring
    default property alias content: inner.data

    property string placed
    property real last
    property real seen
    property real reach: Infinity
    signal landed

    function settle() {
        placed = mark;
        last = y;
    }

    function chase() {
        spring.pullFrom(Math.max(-reach, Math.min(seen - y, reach)), wait);
    }

    function pull() {
        if (still || placed !== mark)
            seen = y;
        if (!still && placed !== mark)
            landed();
        if (seen !== y || spring.running)
            chase();
        Qt.callLater(settle);
    }

    function slide() {
        if (!still && mark !== "" && placed === mark) {
            inner.y += last - y;
            follow.restart();
        }
        settle();
    }

    Component.onCompleted: Qt.callLater(settle)
    onYChanged: springy ? pull() : slide()

    Item {
        id: inner
        width: parent.width
        height: parent.height
    }

    Spring {
        id: spring
        onValueChanged: inner.y = value
        onMoved: root.seen = root.y + value
    }

    SequentialAnimation {
        id: follow

        PauseAnimation {
            duration: root.wait
        }
        NumberAnimation {
            target: inner
            property: "y"
            to: 0
            duration: root.pace
            easing.type: Curve.out
        }
    }
}
