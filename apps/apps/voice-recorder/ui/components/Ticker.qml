import QtQuick

FrameAnimation {
    id: root

    property bool moving: false
    property real rate: 1
    property real value: 0

    running: moving
    onMovingChanged: sync()

    function read(): real {
        return 0;
    }

    function sync(): void {
        value = root.read();
    }

    onTriggered: {
        const real = root.read();
        const guess = value + Math.min(0.05, frameTime) * rate;
        value = Math.abs(real - guess) > 0.35 ? real : guess + (real - guess) * 0.08;
    }
}
