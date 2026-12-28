pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import ".."
import "../primitives"

Item {
    id: root

    required property var deferred

    implicitWidth: Style.spacing.taskWidth
    implicitHeight: Math.max(listPanel.height, outcomes.visible ? outcomes.height : 0)
    height: implicitHeight

    GlassPanel {
        id: listPanel
        objectName: "taskPanel"
        width: parent.width
        height: taskList.count === 0 ? 58 : taskList.height + 8

        ListView {
            id: taskList
            objectName: "taskList"
            anchors.top: parent.top
            anchors.topMargin: 4
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.leftMargin: 9
            anchors.rightMargin: 9
            height: Math.min(3, count) * Style.spacing.taskRow
            clip: true
            model: root.deferred.tasks
            currentIndex: root.deferred.taskIndex
            onCurrentIndexChanged: if (currentIndex >= 0)
                positionViewAtIndex(currentIndex, ListView.Contain)
            Component.onCompleted: if (currentIndex >= 0)
                positionViewAtIndex(currentIndex, ListView.Contain)
            boundsBehavior: Flickable.StopAtBounds
            keyNavigationEnabled: false

            ScrollBar.vertical: ScrollBar {
                policy: ScrollBar.AsNeeded
                width: 5
            }

            delegate: TaskRow {
                required property var modelData
                required property int index
                objectName: modelData.id
                width: taskList.width - 6
                command: modelData.label
                elapsed: root.deferred.elapsed(modelData.started, root.deferred.nowSeconds)
                selected: root.deferred.task === modelData.id
                last: index === taskList.count - 1
                enabled: !root.deferred.hasPlan
                onActivated: root.deferred.selectTask(modelData.id)
            }
        }

        TextLabel {
            anchors.centerIn: parent
            visible: taskList.count === 0
            text: "No running tasks"
            font.pixelSize: Style.typography.body
            color: Style.colors.textSoft
        }
    }

    Column {
        id: outcomes
        anchors.left: listPanel.right
        anchors.leftMargin: Style.spacing.s
        anchors.top: listPanel.top
        spacing: Style.spacing.xs
        visible: taskList.count > 0

        SurfaceButton {
            objectName: "successOutcome"
            label: "Succeeds"
            compact: true
            width: Style.spacing.sideWidth
            height: Style.spacing.sideHeight
            radius: 8
            baseColor: Style.colors.panelGlass
            selected: root.deferred.outcome === "success"
            locked: root.deferred.hasPlan
            onActivated: root.deferred.setOutcome("success")
        }

        SurfaceButton {
            objectName: "failureOutcome"
            label: "Fails"
            compact: true
            width: Style.spacing.sideWidth
            height: Style.spacing.sideHeight
            radius: 8
            baseColor: Style.colors.panelGlass
            selected: root.deferred.outcome === "failure"
            locked: root.deferred.hasPlan
            onActivated: root.deferred.setOutcome("failure")
        }

        SurfaceButton {
            objectName: "cancelTask"
            label: "Cancel"
            visible: root.deferred.hasPlan
            compact: true
            width: Style.spacing.sideWidth
            height: Style.spacing.sideHeight
            radius: 8
            baseColor: Style.colors.panelGlass
            onActivated: root.deferred.cancelPlan()
        }
    }
}
