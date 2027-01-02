pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property string mode
    required property bool locked
    required property bool opened
    readonly property var modes: [
        {
            mode: "now",
            label: "Now"
        },
        {
            mode: "schedule",
            label: "Timer"
        },
        {
            mode: "task",
            label: "After a task"
        }
    ]
    readonly property int current: modes.findIndex(entry => entry.mode === mode)
    readonly property Item tab: tabs.count > current ? tabs.itemAt(current) : null
    readonly property real place: tab?.x ?? 0
    readonly property real reach: tab?.width ?? 0

    signal picked(string mode)

    implicitWidth: row.width
    implicitHeight: row.height
    enabled: !locked
    opacity: locked ? Sizes.otherTabs : 1

    function slide(spring: Spring, goal: real): void {
        if (opened)
            spring.flickTo(goal);
        else
            spring.jumpTo(goal);
    }

    onPlaceChanged: slide(across, place)
    onReachChanged: slide(span, reach)

    Behavior on opacity {
        NumberAnimation {
            duration: Motion.transition
        }
    }

    Spring {
        id: across
        size: Qt.size(root.reach, Sizes.line)
    }
    Spring {
        id: span
        size: across.size
    }

    Row {
        id: row
        spacing: Sizes.tabGap

        Repeater {
            id: tabs
            model: root.modes

            Tab {
                required property var modelData

                text: modelData.label
                chosen: modelData.mode === root.mode
                onPressed: root.picked(modelData.mode)
            }
        }
    }

    Rectangle {
        objectName: "line"
        x: across.value
        width: span.value
        height: Sizes.line
        radius: height / 2
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Sizes.lineBottom
        color: Colors.accent
    }
}
