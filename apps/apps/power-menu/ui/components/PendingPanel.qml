pragma ComponentBehavior: Bound
import QtQuick
import ".."
import "../primitives"

GlassPanel {
    id: root

    required property var deferred

    objectName: "countdownPanel"
    implicitWidth: Style.spacing.scheduleWidth
    implicitHeight: 87
    height: implicitHeight

    Column {
        anchors.centerIn: parent
        spacing: 7

        TextLabel {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "In"
            font.pixelSize: Style.typography.caption
            color: Style.colors.textSoft
        }

        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: Style.spacing.s

            Repeater {
                model: ["h", "m", "s"]

                Row {
                    id: unit
                    required property string modelData
                    required property int index
                    readonly property int value: index === 0 ? root.deferred.hours : index === 1 ? root.deferred.minutes : root.deferred.seconds
                    spacing: 3

                    TextLabel {
                        text: String(unit.value).padStart(2, "0")
                        width: 39
                        horizontalAlignment: Text.AlignHCenter
                        font.pixelSize: 26
                        font.weight: Style.typography.weightMedium
                        color: Style.colors.accent
                    }

                    TextLabel {
                        anchors.bottom: parent.bottom
                        anchors.bottomMargin: 4
                        text: unit.modelData
                        font.pixelSize: Style.typography.caption
                        color: Style.colors.textFaint
                    }
                }
            }
        }
    }

    SurfaceButton {
        objectName: "cancelSchedule"
        anchors.left: parent.right
        anchors.leftMargin: Style.spacing.s
        anchors.top: parent.top
        label: "Cancel"
        compact: true
        width: 75
        height: Style.spacing.sideHeight
        radius: 8
        baseColor: Style.colors.panelGlass
        onActivated: root.deferred.cancelPlan()
    }
}
