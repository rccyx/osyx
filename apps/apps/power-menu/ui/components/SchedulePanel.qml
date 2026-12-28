pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import ".."
import "../primitives"

GlassPanel {
    id: root

    required property var deferred

    objectName: "schedulePanel"
    implicitWidth: Style.spacing.scheduleWidth
    implicitHeight: Style.spacing.scheduleHeight
    height: implicitHeight

    function focusMinutes() {
        if (deferred.mode === "schedule" && !deferred.hasPlan)
            minutes.forceActiveFocus();
    }

    Item {
        anchors.top: parent.top
        anchors.topMargin: 11
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: Style.spacing.panelPadding
        anchors.rightMargin: Style.spacing.panelPadding
        height: Style.spacing.wheelHeight + Style.spacing.wheelLabelHeight

        RowLayout {
            anchors.fill: parent
            spacing: 0

            TimeWheel {
                id: hours
                KeyNavigation.right: minutes
                Layout.fillWidth: true
                label: "Hours"
                count: 24
                value: root.deferred.hours
                onValueSelected: value => root.deferred.setUnit(0, value)
            }

            TimeWheel {
                id: minutes
                KeyNavigation.left: hours
                KeyNavigation.right: seconds
                Layout.fillWidth: true
                label: "Minutes"
                count: 60
                value: root.deferred.minutes
                onValueSelected: value => root.deferred.setUnit(1, value)
            }

            TimeWheel {
                id: seconds
                KeyNavigation.left: minutes
                Layout.fillWidth: true
                label: "Seconds"
                count: 60
                value: root.deferred.seconds
                onValueSelected: value => root.deferred.setUnit(2, value)
            }
        }

        TextLabel {
            x: parent.width / 3 - width / 2
            y: Style.spacing.wheelLabelHeight + (Style.spacing.wheelHeight - height) / 2
            text: ":"
            color: Style.colors.textFaint
            font.pixelSize: Style.typography.wheelSeparator
        }

        TextLabel {
            x: parent.width * 2 / 3 - width / 2
            y: Style.spacing.wheelLabelHeight + (Style.spacing.wheelHeight - height) / 2
            text: ":"
            color: Style.colors.textFaint
            font.pixelSize: Style.typography.wheelSeparator
        }
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 9
        spacing: 7

        Repeater {
            model: [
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

            SurfaceButton {
                required property var modelData
                label: modelData.label
                compact: true
                selected: root.deferred.duration === modelData.duration
                onActivated: root.deferred.setDuration(modelData.duration)
            }
        }
    }
}
