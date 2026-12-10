pragma ComponentBehavior: Bound

import QtQuick
import ".."
import "../primitives"

Column {
    id: panel

    required property var backend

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
                model: [
                    {
                        label: "Now",
                        mode: "now",
                        icon: "../../icons/shutdown.svg"
                    },
                    {
                        label: "Schedule",
                        mode: "schedule",
                        icon: "../../icons/clock.svg"
                    },
                    {
                        label: "After task",
                        mode: "task",
                        icon: "../../icons/tasks.svg"
                    }
                ]
                SurfaceButton {
                    required property var modelData
                    label: modelData.label
                    iconSource: Qt.resolvedUrl(modelData.icon)
                    selected: panel.backend.mode === modelData.mode
                    locked: panel.backend.hasPlan
                    onActivated: panel.backend.setMode(modelData.mode)
                }
            }
        }
    }

    DropDown {
        objectName: "scheduleDropDown"
        width: parent.width
        expanded: panel.backend.mode === "schedule" && !panel.backend.hasPlan
        onExpandedChanged: if (expanded)
            Qt.callLater(schedule.focusMinutes)
        contentHeight: schedule.implicitHeight

        SchedulePanel {
            id: schedule
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            backend: panel.backend
        }
    }

    DropDown {
        objectName: "taskDropDown"
        width: parent.width
        expanded: panel.backend.mode === "task"
        contentHeight: tasks.implicitHeight

        TaskPanel {
            id: tasks
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            backend: panel.backend
        }
    }

    DropDown {
        objectName: "pendingDropDown"
        width: parent.width
        expanded: panel.backend.hasPlan && panel.backend.mode === "schedule"
        contentHeight: pending.implicitHeight

        PendingPanel {
            id: pending
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, panel.width)
            backend: panel.backend
        }
    }

    TextLabel {
        width: parent.width
        visible: panel.backend.deferredMessage !== ""
        topPadding: Style.spacing.s
        text: panel.backend.deferredMessage
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        font.pixelSize: Style.typography.body
        color: panel.backend.confirmColor
    }
}
