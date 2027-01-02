pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property int count
    required property int value
    required property bool chosen
    property string typed: ""

    signal touched
    signal turned(int value)

    width: Sizes.column
    height: Sizes.wheel

    Accessible.role: Accessible.SpinBox
    Accessible.name: objectName
    Accessible.description: String(value)

    function wrap(number: int): int {
        return (number % count + count) % count;
    }

    function roll(goal: int, pace: real, bounce: real): void {
        touched();
        spring.bounce = bounce;
        spring.goal = goal;
        spring.letGo(spring.value, pace);
        turned(wrap(goal));
    }

    function turn(steps: int): void {
        roll(Math.round(spring.goal) + steps, spring.speed, 0);
    }

    function type(digit: int): void {
        const number = Number(typed + digit);
        typed = typed === "" ? String(digit) : "";
        pause.restart();
        if (number < count)
            turned(number);
    }

    function show(): void {
        if (hand.pressed)
            return;
        if (!visible) {
            spring.jumpTo(value);
            return;
        }
        const goal = Math.round(spring.goal);
        const ahead = wrap(value - goal);
        const away = ahead > count / 2 ? ahead - count : ahead;
        if (away === 0)
            return;
        spring.bounce = 0;
        spring.pullTo(goal + away);
    }

    onValueChanged: show()
    onChosenChanged: typed = ""
    Component.onCompleted: spring.jumpTo(value)

    Timer {
        id: pause
        interval: Motion.pause
        onTriggered: root.typed = ""
    }

    Spring {
        id: spring
        fine: 0.004
        size: Qt.size(root.width, root.height)
    }

    Repeater {
        model: 5

        Display {
            required property int index
            readonly property int number: Math.round(spring.value) + index - 2
            readonly property real away: number - spring.value
            readonly property real far: Math.abs(away)

            width: root.width
            height: Sizes.number
            y: (root.height - height) / 2 + Math.sign(away) * (far < 1 ? far * Sizes.neighbor : Sizes.neighbor + (far - 1) * Sizes.beyond)
            scale: 1 - Math.min(1, far) * (1 - Sizes.neighborScale)
            opacity: far < 1 ? 1 - (1 - Sizes.neighborOpacity) * far : Math.max(0, Sizes.neighborOpacity * (2 - far))
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            text: String(root.wrap(number)).padStart(2, "0")
            color: root.chosen ? Colors.accent : Colors.foreground
            font.pixelSize: Sizes.number
            font.letterSpacing: Sizes.numberTracking
            font.weight: Sizes.light
            font.features: ({
                    "tnum": 1
                })
        }
    }

    MouseArea {
        id: hand
        property real from: 0
        property real seen: 0
        property real pace: 0
        property real travelled: 0
        property real notches: 0

        anchors.fill: parent
        preventStealing: true
        cursorShape: pressed ? Qt.ClosedHandCursor : Qt.OpenHandCursor

        function release(place: real): void {
            if (travelled < 0.1) {
                const third = place / height;
                root.roll(Math.round(spring.value) + (third < 0.28 ? -1 : third > 0.72 ? 1 : 0), 0, 0);
                return;
            }
            const thrown = Date.now() - seen > Motion.hold ? 0 : pace;
            root.roll(Math.round(spring.value + thrown * Physics.roll), thrown, Math.abs(thrown) > Physics.hard ? Physics.thrown : 0);
        }

        onPressed: mouse => {
            spring.stop();
            from = mouse.y;
            seen = Date.now();
            pace = 0;
            travelled = 0;
            root.touched();
        }
        onPositionChanged: mouse => {
            const now = Date.now();
            const steps = (from - mouse.y) / Sizes.pull;
            const fresh = 0.6 * pace + 0.4 * steps / Math.max(0.004, (now - seen) / 1000);
            pace = Math.max(-Sizes.fastest, Math.min(Sizes.fastest, fresh));
            travelled += Math.abs(steps);
            from = mouse.y;
            seen = now;
            spring.value += steps;
            const number = root.wrap(Math.round(spring.value));
            if (number !== root.value)
                root.turned(number);
        }
        onReleased: mouse => release(mouse.y)
        onCanceled: root.roll(Math.round(spring.value), 0, 0)
        onWheel: event => {
            notches -= event.pixelDelta.y !== 0 ? event.pixelDelta.y / Sizes.notch : event.angleDelta.y / 120;
            const steps = Math.trunc(notches);
            notches -= steps;
            if (steps !== 0)
                root.turn(steps);
        }
    }
}
