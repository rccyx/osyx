import QtQuick

Item {
    id: root

    signal zoomed(real factor, real x)
    signal moved(real pixels)

    PinchHandler {
        target: null
        rotationAxis.enabled: false
        onScaleChanged: delta => root.zoomed(1 / delta, centroid.position.x)
    }

    function roll(event: var): void {
        const fine = event.pixelDelta.x !== 0 || event.pixelDelta.y !== 0;
        const x = fine ? event.pixelDelta.x : event.angleDelta.x / 2;
        const y = fine ? event.pixelDelta.y : event.angleDelta.y / 2;
        if (Math.abs(x) > Math.abs(y)) {
            moved(-x);
        } else {
            zoomed(Math.exp(-Math.max(-60, Math.min(60, y)) * 0.007), event.x);
        }
        event.accepted = true;
    }

    WheelHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => root.roll(event)
    }
    WheelHandler {
        target: null
        orientation: Qt.Horizontal
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        onWheel: event => {
            if (event.angleDelta.y === 0)
                root.roll(event);
        }
    }
}
