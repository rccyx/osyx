import QtQuick
import design

FrameAnimation {
    id: root

    property real value: 0
    property real goal: 0
    property real speed: 0
    property real held: 0
    property real bounce: 0
    property real fine: 0.3
    property size size: Qt.size(0, 0)
    readonly property real response: weigh(Math.sqrt(size.width * size.height))
    readonly property real pull: 2 * Math.PI / response
    readonly property real drag: (1 - bounce) * pull
    readonly property real swing: Math.sqrt(Math.max(0, pull * pull - drag * drag))

    signal moved

    function weigh(side: real): real {
        if (side === 0)
            return Physics.response;
        if (side < Physics.smallFrom)
            return Physics.tiny;
        if (side < Physics.largeFrom)
            return Physics.small;
        if (side < Physics.pageFrom)
            return Physics.large;
        return Physics.page;
    }

    function pullFrom(place: real, wait: int) {
        if (!running)
            held = wait / 1000;
        value = place;
        start();
    }

    function letGo(from: real, pace: real) {
        held = 0;
        value = from;
        speed = pace;
        start();
    }

    function pullTo(place: real) {
        held = 0;
        goal = place;
        start();
    }

    function flickTo(place: real) {
        const push = (place - value) * Physics.flick;
        if (speed * push <= 0 || Math.abs(speed) < Math.abs(push))
            speed = push;
        pullTo(place);
    }

    function jumpTo(place: real) {
        stop();
        held = 0;
        speed = 0;
        goal = place;
        value = place;
        moved();
    }

    onTriggered: {
        if (held > 0) {
            held -= frameTime;
            return;
        }
        const passed = Math.min(frameTime, 0.04);
        const left = value - goal;
        const rest = Math.exp(-drag * passed);
        const cos = Math.cos(swing * passed);
        const sin = swing > 0 ? Math.sin(swing * passed) / swing : passed;
        const next = rest * (left * cos + (speed + drag * left) * sin);
        speed = rest * (speed * cos - (drag * speed + pull * pull * left) * sin);
        value = goal + next;
        if (Math.abs(next) < fine && Math.abs(speed) < 27 * fine) {
            value = goal;
            speed = 0;
            stop();
        }
        moved();
    }
}
