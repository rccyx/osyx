import QtQuick

FrameAnimation {
    id: root

    required property var read
    property bool moving: false
    property real rate: 1
    property real value: 0

    running: moving
    onMovingChanged: sync()

    function sync(): void {
        value = read();
    }

    onTriggered: {
        const real = read();
        const guess = value + Math.min(0.05, frameTime) * rate;
        value = Math.abs(real - guess) > 0.35 ? real : guess + (real - guess) * 0.08;
    }
}
