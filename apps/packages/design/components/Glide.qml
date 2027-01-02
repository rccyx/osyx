import QtQuick
import design

WheelHandler {
    id: root

    required property Flickable view
    property bool everywhere: false

    property real goal: 0
    property real thrown: 0
    property real touched: 0
    property real before: 0
    property real beat: 0
    property bool finger: false
    readonly property real slowest: 0.02
    property bool moving: false
    property int settle: Motion.notch

    readonly property Connections frames: Connections {
        target: root.view.Window.window
        enabled: root.moving

        function onAfterAnimating() {
            root.advance();
        }
    }

    readonly property WheelHandler outside: WheelHandler {
        parent: root.view.Window.contentItem
        enabled: root.everywhere
        acceptedDevices: root.acceptedDevices
        onWheel: event => root.turn(event.pixelDelta, event.angleDelta)
        onActiveChanged: {
            if (!active)
                root.release();
        }
    }

    function inside(y: real): real {
        return Math.max(view.originY, Math.min(y, view.originY + view.contentHeight - view.height));
    }

    function start() {
        if (!moving) {
            before = Date.now();
            beat = 0;
        }
        moving = true;
        view.Window.window.update();
    }

    function stop() {
        moving = false;
        finger = false;
        thrown = 0;
    }

    function turn(pixels: point, angle: point) {
        if (Math.abs(angle.x) > 2 * Math.abs(angle.y))
            return;
        if (pixels.y !== 0)
            follow(pixels.y);
        else if (angle.y !== 0)
            step(angle.y / 120);
    }

    function follow(moved: real) {
        const now = Date.now();
        const from = finger && moving ? goal : view.contentY;
        const pace = -moved * Metrics.reach / Math.max(1, Math.min(now - touched, 40));
        thrown = finger ? 0.6 * thrown + 0.4 * pace : pace;
        touched = now;
        finger = true;
        settle = Motion.follow;
        goal = inside(from - moved * Metrics.reach);
        start();
    }

    function step(notches: real) {
        const from = moving && !finger ? goal : view.contentY;
        finger = false;
        settle = Motion.notch;
        goal = inside(from - notches * Metrics.notch);
        start();
    }

    function release() {
        if (!finger)
            return;
        finger = false;
        if (Date.now() - touched > Motion.hold || Math.abs(thrown) < Metrics.dropSpeed)
            return;
        settle = Motion.glide;
        goal = view.contentY + thrown * Motion.glide;
        start();
    }

    function advance() {
        const now = Date.now();
        const passed = Math.max(1, Math.min(now - before, 40));
        before = now;
        beat = beat > 0 ? 0.8 * beat + 0.2 * passed : passed;
        const from = view.contentY;
        const end = inside(goal);
        const left = (end - from) * Math.exp(-beat / settle);
        const there = Math.abs(left) < 0.5;
        view.contentY = there ? end : end - left;
        if (there || settle === Motion.glide && Math.abs(view.contentY - from) < slowest * beat)
            moving = false;
        else
            view.Window.window.update();
    }

    acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
    onWheel: event => turn(event.pixelDelta, event.angleDelta)
    onActiveChanged: {
        if (!active)
            release();
    }
}
