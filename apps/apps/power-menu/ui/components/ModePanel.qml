pragma ComponentBehavior: Bound

import QtQuick
import design
import ".."
import "../primitives"

Column {
    id: panel

    required property var deferred
    required property color messageColor
    required property bool opened
    required property int firstOrder
    readonly property string mode: deferred.mode
    readonly property var modes: [
        {
            label: "Now",
            mode: "now",
            icon: "qrc:/icons/shutdown.svg"
        },
        {
            label: "Schedule",
            mode: "schedule",
            icon: "qrc:/icons/schedule.svg"
        },
        {
            label: "After task",
            mode: "task",
            icon: "qrc:/icons/tasks.svg"
        }
    ]

    signal upPressed

    function focusMode(index: int): void {
        const count = modes.length;
        chips.itemAt((index + count) % count).chip.forceActiveFocus();
    }

    function focusCurrent(): void {
        focusMode(modes.findIndex(entry => entry.mode === mode));
    }

    function focusBelow(): void {
        const below = chips.itemAt(modes.length - 1).chip.nextItemInFocusChain();
        if (below.mapToItem(panel, 0, 0).y > 0)
            below.forceActiveFocus();
    }

    function stepMode(event: var, index: int): void {
        event.accepted = !deferred.hasPlan;
        if (event.accepted)
            focusMode(index);
    }

    onModeChanged: if (opened)
        focusCurrent()

    spacing: 0

    Divider {
        width: parent.width
    }

    Item {
        width: parent.width
        height: Style.spacing.dropdownGap + Style.spacing.chipHeight

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            spacing: Style.spacing.s

            Repeater {
                id: chips
                model: panel.modes
                Entrance {
                    id: entry
                    property alias chip: chip
                    required property var modelData
                    required property int index

                    opened: panel.opened
                    order: panel.firstOrder + index
                    width: chip.width
                    height: chip.height

                    SurfaceButton {
                        id: chip
                        label: entry.modelData.label
                        iconSource: entry.modelData.icon
                        selected: panel.deferred.mode === entry.modelData.mode
                        locked: panel.deferred.hasPlan
                        onActivated: panel.deferred.setMode(entry.modelData.mode)
                        Keys.onLeftPressed: panel.focusMode(entry.index - 1)
                        Keys.onRightPressed: panel.focusMode(entry.index + 1)
                        Keys.onTabPressed: event => panel.stepMode(event, entry.index + 1)
                        Keys.onBacktabPressed: event => panel.stepMode(event, entry.index - 1)
                        Keys.onUpPressed: panel.upPressed()
                        Keys.onDownPressed: panel.focusBelow()
                    }
                }
            }
        }
    }

    DropDown {
        objectName: "scheduleDropDown"
        width: parent.width
        expanded: panel.deferred.mode === "schedule" && !panel.deferred.hasPlan
        onExpandedChanged: if (expanded)
            Qt.callLater(schedule.focusMinutes)
        contentHeight: schedule.implicitHeight
        Keys.onUpPressed: panel.focusCurrent()

        SchedulePanel {
            id: schedule
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            deferred: panel.deferred
        }
    }

    DropDown {
        objectName: "taskDropDown"
        width: parent.width
        expanded: panel.deferred.mode === "task"
        contentHeight: tasks.implicitHeight
        Keys.onUpPressed: panel.focusCurrent()

        TaskPanel {
            id: tasks
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            deferred: panel.deferred
        }
    }

    DropDown {
        objectName: "pendingDropDown"
        width: parent.width
        expanded: panel.deferred.hasPlan && panel.deferred.mode === "schedule"
        contentHeight: pending.implicitHeight
        Keys.onUpPressed: panel.focusCurrent()

        PendingPanel {
            id: pending
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            deferred: panel.deferred
        }
    }

    TextLabel {
        width: parent.width
        visible: panel.deferred.message !== ""
        topPadding: Style.spacing.s
        text: panel.deferred.message
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        font.pixelSize: Style.typography.body
        color: panel.messageColor
    }
}
