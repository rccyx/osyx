import QtQuick
import design
import "../tokens"

Item {
    id: root

    required property var deferred

    function pad(number: int): string {
        return String(number).padStart(2, "0");
    }

    Column {
        anchors.centerIn: parent
        spacing: Sizes.planGap

        Item {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: root.deferred.mode === "schedule"
            width: seconds.x + seconds.width
            height: Sizes.leftRoom

            Display {
                id: minutes
                objectName: "left"
                height: Sizes.left
                verticalAlignment: Text.AlignVCenter
                text: root.pad(root.deferred.hours) + ":" + root.pad(root.deferred.minutes)
                color: Colors.foreground
                font.pixelSize: Sizes.left
                font.letterSpacing: Sizes.numberTracking
                font.weight: Sizes.light
                font.features: ({
                        "tnum": 1
                    })
            }

            Display {
                id: seconds
                anchors.left: minutes.right
                anchors.leftMargin: Sizes.leftGap
                anchors.baseline: minutes.baseline
                text: root.pad(root.deferred.seconds)
                color: Colors.accent
                font.pixelSize: Sizes.leftSeconds
                font.letterSpacing: Sizes.leftSecondsTracking
                font.weight: Sizes.light
                font.features: ({
                        "tnum": 1
                    })
            }
        }

        Label {
            objectName: "waiting"
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, root.width)
            visible: root.deferred.mode === "task"
            horizontalAlignment: Text.AlignHCenter
            text: root.deferred.waiting
            wrapMode: Text.Wrap
            elide: Text.ElideRight
            maximumLineCount: 3
            color: Colors.foreground
            font.pixelSize: Sizes.waiting
            font.letterSpacing: Sizes.waitingTracking
            font.weight: Weight.row
        }

        Pill {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Cancel"
            side: Sizes.cancelSide
            rise: Sizes.cancelRise
            filled: true
            onClicked: root.deferred.cancelPlan()
        }
    }
}
