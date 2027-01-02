import QtQuick
import design

Item {
    id: root

    default property alias content: moved.data
    property real speed: 0
    property real touched: 0
    property bool sideways: false
    signal away

    function push(by: real) {
        const now = Date.now();
        back.stop();
        speed = 0.6 * speed + 0.4 * by / Math.max(1, Math.min(now - touched, 40));
        touched = now;
        moved.x += by;
    }

    function leaveAt(pace: real) {
        const left = width - Math.abs(moved.x);
        leave.duration = Math.max(Motion.pointer, Math.min(3 * left / Math.max(pace, 0.01), Motion.entrance));
        leave.start();
    }

    function release() {
        const held = Date.now() - touched > Motion.hold;
        const thrown = !held && speed * moved.x > 0 && Math.abs(speed) > Metrics.throwSpeed;
        const far = Math.abs(moved.x) > Metrics.swipe * width;
        if (thrown || far)
            leaveAt(Math.abs(speed));
        else
            back.letGo(moved.x, held ? 0 : 1000 * speed);
        speed = 0;
    }

    Item {
        id: moved
        width: root.width
        height: root.height
        opacity: 1 - Math.min(1, Math.abs(x) / root.width)
    }

    Spring {
        id: back
        bounce: Physics.thrown
        onValueChanged: moved.x = value
    }

    NumberAnimation {
        id: leave
        target: moved
        property: "x"
        to: moved.x < 0 ? -root.width : root.width
        easing.type: Curve.out
        onFinished: root.away()
    }

    DragHandler {
        id: drag
        property real reached: 0

        target: null
        enabled: !leave.running
        yAxis.enabled: false
        onActiveTranslationChanged: {
            if (!active)
                return;
            root.push(activeTranslation.x - reached);
            reached = activeTranslation.x;
        }
        onActiveChanged: {
            reached = 0;
            if (!active)
                root.release();
        }
    }

    WheelHandler {
        orientation: Qt.Horizontal
        blocking: false
        enabled: !leave.running
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => {
            const across = event.pixelDelta.x;
            if (!root.sideways && Math.abs(across) <= 2 * Math.abs(event.pixelDelta.y))
                return;
            root.sideways = true;
            root.push(across * Metrics.reach);
        }
        onActiveChanged: {
            if (active || !root.sideways)
                return;
            root.sideways = false;
            root.release();
        }
    }
}
