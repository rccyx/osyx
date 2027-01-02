pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var actions
    required property string pending
    required property string armed
    required property int confirmTime
    property int current: 0
    property int under: -1
    property bool gliding: false
    readonly property string selection: actions[current].action

    signal picked
    signal pressed

    width: Sizes.wordWidth
    height: 5 * Sizes.wordHeight

    function pick(index: int, byHand: bool): void {
        if (index === current)
            return;
        gliding = byHand;
        current = index;
        picked();
    }

    function step(steps: int): void {
        pick((current + steps + actions.length) % actions.length, false);
    }

    function point(at: point): void {
        const here = list.mapFromItem(null, at);
        const inside = here.x >= 0 && here.x < width && here.y >= 0 && here.y < list.height;
        const index = inside ? Math.floor(here.y / Sizes.wordHeight) : -1;
        if (index === under)
            return;
        under = index;
        if (index >= 0 && pending === "" && armed === "")
            pick(index, true);
    }

    function follow(): void {
        const index = actions.findIndex(entry => entry.action === armed);
        if (index >= 0)
            current = index;
    }

    onArmedChanged: follow()
    onCurrentChanged: {
        if (gliding)
            place.flickTo(current * Sizes.wordHeight);
        else
            place.jumpTo(current * Sizes.wordHeight);
    }
    Component.onCompleted: follow()

    Spring {
        id: place
        size: Qt.size(Sizes.dot, Sizes.dot)
    }

    Column {
        id: list
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width

        Repeater {
            model: root.actions

            Word {
                required property var modelData
                required property int index

                action: modelData.action
                text: modelData.label
                chosen: index === root.current
                asking: root.pending === action
                locked: root.armed !== ""
                gliding: root.gliding
                confirmTime: root.confirmTime
                onPressed: {
                    root.pick(index, true);
                    root.pressed();
                }
            }
        }
    }

    Rectangle {
        objectName: "dot"
        x: -Sizes.dotGap
        y: list.y + place.value + Sizes.dotTop
        width: Sizes.dot
        height: Sizes.dot
        radius: width / 2
        color: Colors.accent
    }
}
