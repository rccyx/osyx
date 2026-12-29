import QtQuick

FrameAnimation {
    id: root

    property real to: 0
    property real speed: 16
    property real value: 0

    running: value !== to
    Component.onCompleted: value = to

    function jump(target: real): void {
        value = target;
    }

    onTriggered: {
        const left = to - value;
        value = Math.abs(left) < 0.0005 ? to : value + left * (1 - Math.exp(-speed * Math.min(0.05, frameTime)));
    }
}
