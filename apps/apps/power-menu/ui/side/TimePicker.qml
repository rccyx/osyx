pragma ComponentBehavior: Bound

import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var deferred
    property int column: -1
    readonly property var columns: [
        {
            name: "hours",
            count: 24
        },
        {
            name: "minutes",
            count: 60
        },
        {
            name: "seconds",
            count: 60
        }
    ]
    readonly property var presets: [
        {
            label: "5m",
            duration: 300
        },
        {
            label: "15m",
            duration: 900
        },
        {
            label: "30m",
            duration: 1800
        },
        {
            label: "1h",
            duration: 3600
        }
    ]
    readonly property real stride: (width - Sizes.column) / 2

    function step(steps: int): void {
        column = Math.max(-1, Math.min(columns.length - 1, column + steps));
    }

    function turn(steps: int): bool {
        if (column < 0)
            return false;
        wheels.itemAt(column).turn(steps);
        return true;
    }

    function type(digit: int): bool {
        if (column < 0)
            column = 1;
        wheels.itemAt(column).type(digit);
        return true;
    }

    Repeater {
        id: wheels
        model: root.columns

        Wheel {
            required property var modelData
            required property int index

            objectName: modelData.name
            x: index * root.stride
            count: modelData.count
            value: root.deferred[modelData.name]
            chosen: index === root.column
            onTouched: root.column = index
            onTurned: value => root.deferred.setUnit(index, value)
        }
    }

    Repeater {
        model: root.columns.length - 1

        Label {
            required property int index

            x: (index + 0.5) * root.stride + (Sizes.column - width) / 2
            height: Sizes.colonHeight
            verticalAlignment: Text.AlignVCenter
            text: ":"
            color: Colors.alpha(Colors.foreground, Opacity.faint)
            font.pixelSize: Sizes.colon
            font.weight: Sizes.light
        }
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        y: Sizes.wheel + Sizes.under
        spacing: Sizes.pillGap

        Repeater {
            model: root.presets

            Pill {
                required property var modelData

                text: modelData.label
                side: Sizes.pillSide
                rise: Sizes.pillRise
                chosen: root.deferred.duration === modelData.duration
                onClicked: root.deferred.setDuration(modelData.duration)
            }
        }
    }
}
